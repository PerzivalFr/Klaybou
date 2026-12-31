use crate::dates::moment;
use crate::programs::Programs;
use crate::sessions::{clean, now, read_shared, text, Session, State};
use crate::usage::{contains, everything, found, Found};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub const HEAD: usize = 400;
const FIRST_LOOK: u64 = 2 << 20;
const LONGEST_LOOK: u64 = 512 << 20;
const IDLE_VISIBLE: f64 = 30.0 * 86400.0;

pub fn home() -> PathBuf { std::env::var("CODEX_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join(".codex")) }

pub fn present() -> bool { home().join("sessions").is_dir() }

pub fn files(archived: bool) -> Vec<Found> {
    let mut all = everything(&home().join("sessions"));
    if archived { all.extend(everything(&home().join("archived_sessions"))); }
    let mut all: Vec<Found> = all.into_iter().filter_map(found).collect();
    all.sort_by(|a, b| a.path.file_name().cmp(&b.path.file_name()));
    all
}

pub fn thread_of(path: &Path) -> String {
    let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    name.get(name.len().saturating_sub(36)..).filter(|t| t.len() == 36 && t.chars().all(|c| c.is_ascii_hexdigit() || c == '-')).unwrap_or("").into()
}

pub fn names() -> HashMap<String, String> {
    read_shared(&home().join("session_index.jsonl"), 0).unwrap_or_default().lines().filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| !text(e, "thread_name").is_empty()).map(|e| (text(&e, "id").to_string(), text(&e, "thread_name").to_string())).collect()
}

pub fn folder_name(path: &str) -> String { path.split(['/', '\\']).rfind(|p| !p.is_empty()).unwrap_or("Codex").into() }

struct Rollout { path: PathBuf, id: String, position: Option<u64>, found: bool, call: String, folder: String, detail: String, helper: bool, state: State, since: f64, written: f64 }

fn matters(line: &[u8]) -> bool {
    let head = &line[..line.len().min(HEAD)];
    ["\"task_started\"", "\"task_complete\"", "\"turn_aborted\"", "\"request_user_input\"", "\"function_call_output\""].iter().any(|k| contains(head, k.as_bytes()))
}

impl Rollout {
    fn new(path: PathBuf) -> Rollout {
        Rollout { id: thread_of(&path), path, position: None, found: false, call: String::new(), folder: String::new(), detail: String::new(), helper: false, state: State::Idle, since: 0.0, written: 0.0 }
    }

    fn poll(&mut self) -> std::io::Result<()> {
        if self.helper { return Ok(()); }
        let mut file = File::open(&self.path)?;
        let length = file.metadata()?.len();
        if Some(length) == self.position { return Ok(()); }
        self.written = found(self.path.clone()).map(|f| f.changed).unwrap_or(0.0);
        match self.position {
            Some(at) if at <= length => self.follow(&mut file, at, false),
            _ => {
                let mut line = String::new();
                BufReader::with_capacity(1 << 16, &mut file).read_line(&mut line)?;
                let entry: Value = serde_json::from_str(&line)?;
                let about = entry.get("payload").cloned().unwrap_or(Value::Null);
                self.folder = text(&about, "cwd").into();
                self.helper = about.get("source").is_some_and(|s| !s.is_string() && !s.is_null());
                if self.helper { return Ok(()); }
                self.since = self.written;
                self.found = false;
                let mut look = FIRST_LOOK;
                loop {
                    let from = length.saturating_sub(look);
                    self.follow(&mut file, from, from > 0)?;
                    if self.found || look >= length || look >= LONGEST_LOOK { return Ok(()); }
                    look *= 8;
                }
            }
        }
    }

    fn follow(&mut self, file: &mut File, from: u64, mut skip: bool) -> std::io::Result<()> {
        file.seek(SeekFrom::Start(from))?;
        let mut buffer = vec![0u8; 1 << 18];
        let mut line: Vec<u8> = Vec::new();
        let (mut wanted, mut length, mut position) = (true, 0u64, from);
        loop {
            let read = file.read(&mut buffer)?;
            if read == 0 { break; }
            let mut at = 0;
            while at < read {
                let end = memchr::memchr(b'\n', &buffer[at..read]).map(|e| at + e);
                let stop = end.unwrap_or(read);
                if wanted && !skip { line.extend_from_slice(&buffer[at..stop]); }
                length += (stop - at) as u64;
                if wanted && line.len() >= HEAD { wanted = matters(&line); }
                if end.is_some() {
                    if wanted && !skip && !line.is_empty() { self.note(&line); }
                    position += length + 1;
                    length = 0;
                    line.clear();
                    wanted = true;
                    skip = false;
                }
                at = stop + 1;
            }
        }
        self.position = Some(position);
        Ok(())
    }

    fn note(&mut self, line: &[u8]) {
        if !matters(line) { return; }
        let Ok(entry) = serde_json::from_slice::<Value>(line) else { return };
        let part = entry.get("payload").cloned().unwrap_or(Value::Null);
        let at = moment(text(&entry, "timestamp")).unwrap_or(self.written);
        match text(&part, "type") {
            "task_started" => self.turn(State::Working, at, String::new()),
            "task_complete" => self.turn(State::Done, at, clean(text(&part, "last_agent_message"))),
            "turn_aborted" => self.turn(State::Idle, at, String::new()),
            "function_call" if text(&part, "name") == "request_user_input" => {
                let asked = serde_json::from_str::<Value>(text(&part, "arguments")).ok().and_then(|a| a.get("questions")?.get(0).map(|q| clean(text(q, "question")))).unwrap_or_else(|| "Il a une question pour toi.".into());
                self.turn(State::Waiting, at, asked);
                self.call = text(&part, "call_id").into();
            }
            "function_call_output" if !self.call.is_empty() && text(&part, "call_id") == self.call => self.turn(State::Working, at, String::new()),
            _ => {}
        }
    }

    fn turn(&mut self, state: State, at: f64, detail: String) {
        self.found = true;
        self.state = state;
        self.since = at;
        self.detail = detail;
        self.call.clear();
    }
}

#[derive(Default)]
pub struct CodexReader { rollouts: Vec<Rollout>, listed: f64 }

impl CodexReader {
    pub fn read(&mut self, programs: &Programs) -> Vec<Session> {
        if !present() || !programs.runs("codex") { return Vec::new(); }
        let now = now();
        if now - self.listed > 10.0 {
            self.listed = now;
            let kept: Vec<PathBuf> = files(false).into_iter().filter(|f| f.changed >= now - IDLE_VISIBLE).map(|f| f.path).collect();
            self.rollouts.retain(|r| kept.contains(&r.path));
            for path in kept { if !self.rollouts.iter().any(|r| r.path == path) { self.rollouts.push(Rollout::new(path)); } }
        }
        let names = names();
        let mut all = Vec::new();
        for r in &mut self.rollouts {
            if r.poll().is_err() || r.helper || now - r.since > IDLE_VISIBLE { continue; }
            let mut state = if r.state == State::Working && now - r.written > 6.0 * 3600.0 { State::Idle } else { r.state };
            if state == State::Done && now - r.since > 30.0 * 60.0 { state = State::Idle; }
            let mut session = Session::new(r.id.clone(), names.get(&r.id).cloned().unwrap_or_else(|| folder_name(&r.folder)), true);
            session.page = Some(format!("codex://threads/{}", r.id));
            session.state = state;
            session.since = r.since;
            if state != State::Idle { session.detail = r.detail.clone(); }
            if state == State::Waiting { session.ask_id = r.call.clone(); }
            all.push(session);
        }
        for asked in crate::gate::waiting() {
            let i = all.iter().position(|s: &Session| s.id == asked.thread).unwrap_or_else(|| {
                let mut session = Session::new(asked.thread.clone(), folder_name(&asked.folder), true);
                session.page = Some(format!("codex://threads/{}", asked.thread));
                all.push(session);
                all.len() - 1
            });
            let session = &mut all[i];
            if session.request.is_some() { continue; }
            session.state = State::Waiting;
            session.since = asked.since;
            session.detail = asked.request.title.clone();
            session.ask_id = asked.request.id.clone();
            session.request = Some(asked.request);
        }
        all
    }
}

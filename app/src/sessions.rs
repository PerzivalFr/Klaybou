use crate::ask::{Question, Request};
use crate::behind::Behind;
use crate::codex::CodexReader;
use crate::gemini::Watcher;
use crate::programs::Programs;
use crate::say::Say;
use crate::settings::Settings;
use crate::vibe::VibeReader;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum State { Waiting, Working, Done, Idle }

#[derive(Clone, PartialEq, Debug)]
pub struct Session {
    pub id: String,
    pub name: String,
    pub state: State,
    pub since: f64,
    pub detail: String,
    pub page: Option<String>,
    pub link: Option<String>,
    pub codex: bool,
    pub ask_id: String,
    pub questions: Vec<Question>,
    pub request: Option<Request>,
    pub behind: usize,
    pub other: u8,
}

impl Session {
    pub fn brand(&self) -> u8 { if self.other > 0 { self.other } else { self.codex as u8 } }

    pub fn shown(&self) -> State { if self.behind > 0 && matches!(self.state, State::Done | State::Idle) { State::Working } else { self.state } }

    pub fn new(id: String, name: String, codex: bool) -> Session { Session { id, name, state: State::Idle, since: 0.0, detail: String::new(), page: None, link: None, codex, ask_id: String::new(), questions: Vec::new(), request: None, behind: 0, other: 0 } }

    fn can_talk(&self) -> bool { !self.codex && self.other == 0 && self.link.is_some() }

    pub fn can_call(&self, s: &Settings) -> bool { crate::able::talks() && if self.codex { self.state != State::Waiting && s.yes("codex-calls") } else { self.can_talk() && s.yes("voice") } }

    pub fn can_write(&self, s: &Settings) -> bool { crate::able::talks() && if self.codex { s.yes("codex-writes") } else { self.can_talk() && s.yes("answers") } }

    pub fn can_answer(&self, s: &Settings) -> bool { crate::able::answers() && if self.codex { crate::able::talks() && s.yes("codex-answers") } else { self.can_talk() && s.yes("answers") } }

    #[cfg_attr(unix, allow(dead_code))]
    pub fn still_asks(&self, id: &str) -> bool {
        let mut fresh = Transcript { path: crate::tail::transcript(&self.id), ..Default::default() };
        fresh.refresh(&Say::new("fr"));
        fresh.pending().is_some_and(|r| r.id == id)
    }
}

pub fn home() -> PathBuf {
    if let Some(own) = crate::option("--home") { return PathBuf::from(own); }
    std::env::var("CLAUDE_CONFIG_DIR").map(PathBuf::from).unwrap_or_else(|_| crate::settings::user().join(".claude"))
}

const DONE_VISIBLE: f64 = 30.0 * 60.0;
const TAIL: u64 = 256 * 1024;
const MOST_ENTRIES: usize = 30;

pub fn now() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs_f64() }

pub fn text<'a>(value: &'a Value, key: &str) -> &'a str { value.get(key).and_then(Value::as_str).unwrap_or("") }

pub fn read_shared(path: &Path, tail: u64) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    if tail > 0 && file.metadata()?.len() > tail { file.seek(SeekFrom::End(-(tail as i64)))?; }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string())
}

#[derive(Default)]
struct Transcript {
    path: Option<PathBuf>,
    stamp: Option<SystemTime>,
    asks: bool,
    question: String,
    tool: String,
    last: String,
    ask_id: String,
    questions: Vec<Question>,
    requests: Vec<Request>,
}

impl Transcript {
    fn pending(&self) -> Option<Request> {
        let mut first = self.requests.last()?.clone();
        first.rivals = self.requests[..self.requests.len() - 1].to_vec();
        first.ambiguous = first.rivals.iter().any(|r| r.proofs == first.proofs);
        Some(first)
    }

    fn exists(&self) -> bool { self.path.as_ref().is_some_and(|p| p.exists()) }

    fn refresh(&mut self, say: &Say) {
        let Some(path) = self.path.clone() else { return };
        let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        if modified.is_none() || modified == self.stamp { return; }
        if let Ok(tail) = read_shared(&path, TAIL) {
            self.parse(&tail, say);
            self.stamp = modified;
        }
    }

    fn parse(&mut self, tail: &str, say: &Say) {
        self.asks = false;
        self.question.clear();
        self.tool.clear();
        self.last.clear();
        self.ask_id.clear();
        self.questions.clear();
        self.requests.clear();
        let mut answered = HashSet::new();
        let mut read = 0;
        for line in tail.lines().rev() {
            if read >= MOST_ENTRIES { return; }
            if !line.contains("\"type\":\"assistant\"") && !line.contains("\"type\":\"user\"") { continue; }
            let Ok(entry) = serde_json::from_str::<Value>(line) else { continue };
            read += 1;
            let kind = text(&entry, "type");
            if kind != "assistant" && kind != "user" { continue; }
            let Some(content) = entry.get("message").and_then(|m| m.get("content")) else { continue };
            let meta = entry.get("isMeta").is_some();
            let Some(blocks) = content.as_array() else {
                if kind == "user" && !meta { return; }
                continue;
            };
            for block in blocks.iter().rev() {
                match text(block, "type") {
                    "tool_result" => { answered.insert(text(block, "tool_use_id").to_string()); }
                    "tool_use" if !answered.contains(text(block, "id")) => self.note(block, say),
                    "text" if kind == "assistant" && self.last.is_empty() => self.last = clean(text(block, "text")),
                    "text" if kind == "user" && !meta => return,
                    _ => {}
                }
            }
        }
    }

    fn note(&mut self, block: &Value, say: &Say) {
        let name = text(block, "name");
        let input = block.get("input").cloned().unwrap_or(Value::Null);
        if name == "ExitPlanMode" {
            self.asks = true;
            self.question = "Son plan est prêt, il attend ton accord.".into();
        } else if name == "AskUserQuestion" {
            self.asks = true;
            self.questions = Question::read(&input);
            self.ask_id = text(block, "id").into();
            self.question = self.questions.first().map(|q| clean(&q.text)).unwrap_or_else(|| "Il a une question pour toi.".into());
        } else {
            self.requests.push(Request::read(text(block, "id"), name, &input, say));
            if !self.tool.is_empty() { return; }
            let what = ["description", "command", "file_path", "url"].iter().map(|k| text(&input, k)).find(|v| !v.is_empty());
            self.tool = format!("{}{}{}", say.it("Autorisation demandée : "), name, what.map(|w| format!(" ({})", clean(w))).unwrap_or_default());
        }
    }
}

fn unlinked(source: &str) -> String {
    let mut out = String::new();
    let mut rest = source;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let link = after.find(']').filter(|e| *e > 0 && after[e + 1..].starts_with('(')).and_then(|e| after[e + 2..].find(')').map(|z| (e, e + 3 + z)));
        out.push_str(&rest[..open]);
        match link {
            Some((e, end)) => { out.push_str(&after[..e]); rest = &after[end..]; }
            None => { out.push('['); rest = after; }
        }
    }
    out + rest
}

pub fn clean(source: &str) -> String {
    let mut plain = String::new();
    for (i, part) in source.split("```").enumerate() {
        if i % 2 == 0 { plain.push_str(part); } else { plain.push(' '); }
    }
    let plain: String = unlinked(&plain).chars().filter(|c| !"*`#".contains(*c)).collect();
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    if plain.chars().count() > 400 { plain.chars().take(400).collect::<String>() + "…" } else { plain }
}

fn page(host: &str, remote: &str) -> Option<String> {
    let simple = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if host.strip_prefix("local_").is_some_and(simple) { return Some(format!("claude://code/continue?session={host}")); }
    ["session_", "cse_"].iter().find_map(|p| remote.strip_prefix(p)).filter(|r| simple(r)).map(|_| format!("claude://code/{remote}"))
}

pub struct Reader {
    home: PathBuf,
    transcripts: HashMap<String, Transcript>,
    behind: HashMap<String, Behind>,
    good: HashMap<PathBuf, Value>,
    codex: CodexReader,
    gemini: Option<Watcher>,
    vibe: VibeReader,
    say: Say,
    language: String,
}

impl Reader {
    pub fn new() -> Reader {
        Reader { home: home(), transcripts: HashMap::new(), behind: HashMap::new(), good: HashMap::new(), codex: CodexReader::default(), gemini: None, vibe: VibeReader::default(), say: Say::new("fr"), language: "?".into() }
    }

    pub fn read(&mut self, settings: &Settings) -> Vec<Session> {
        if self.language != settings.language { self.language = settings.language.clone(); self.say = Say::new(&self.language); self.transcripts.clear(); }
        let mut found = Vec::new();
        let programs = Programs::now();
        if settings.codex_follows { found.extend(self.codex.read(&programs)); }
        if settings.gemini_follows && self.gemini.is_none() && crate::gemini::present() { self.gemini = Some(Watcher::start()); }
        if let Some(g) = &self.gemini { found.extend(g.read(settings.gemini_follows)); }
        if settings.vibe_follows { found.extend(self.vibe.read(&programs, &self.say)); }
        if settings.follows {
            for file in std::fs::read_dir(self.home.join("sessions")).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json")) {
                if let Some(data) = read_shared(&file, 0).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) { self.good.insert(file.clone(), data); }
                let Some(data) = self.good.get(&file).cloned() else { continue };
                let program = programs.name(data.get("pid").and_then(Value::as_u64).unwrap_or(0) as u32);
                if !["claude", "node", "bun"].iter().any(|n| program.contains(n)) { continue; }
                found.extend(self.build(&data));
            }
        }
        found.sort_by(|a: &Session, b| a.shown().cmp(&b.shown()).then(b.since.total_cmp(&a.since)));
        found
    }

    fn build(&mut self, data: &Value) -> Option<Session> {
        let id = text(data, "sessionId").to_string();
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') { return None; }
        if Path::new(&text(data, "cwd").to_lowercase()) == Path::new(&crate::settings::folder().display().to_string().to_lowercase()) { return None; }
        let status = text(data, "status");
        let name = text(data, "name");
        let own = if name.is_empty() { Path::new(text(data, "cwd")).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() } else { name.into() };
        let mut session = Session::new(id, own, false);
        session.state = State::Working;
        session.since = data.get("statusUpdatedAt").and_then(Value::as_f64).map(|m| m / 1000.0).unwrap_or_else(now);
        session.page = page(text(data, "hostSessionId"), text(data, "bridgeSessionId"));
        session.link = session.page.clone().filter(|p| p.contains("session=local_"));
        self.transcript(&session.id);
        let transcript = self.transcripts.get_mut(&session.id)?;
        transcript.refresh(&self.say);
        if status.is_empty() || status == "idle" {
            let recent = data.get("promptedAt").is_some() && now() - session.since < DONE_VISIBLE;
            session.state = if recent { State::Done } else { State::Idle };
            if recent { session.detail = transcript.last.clone(); }
            let (path, began) = (transcript.path.clone(), data.get("startedAt").and_then(Value::as_f64).unwrap_or(0.0) / 1000.0);
            if !self.behind.get(&session.id).is_some_and(|b| b.follows(&path)) { self.behind.insert(session.id.clone(), Behind::new(path)); }
            session.behind = self.behind.get_mut(&session.id)?.count(began);
        } else if transcript.asks {
            session.state = State::Waiting;
            session.detail = transcript.question.clone();
            session.questions = transcript.questions.clone();
            session.ask_id = transcript.ask_id.clone();
        } else if status == "waiting" {
            session.state = State::Waiting;
            session.detail = if transcript.tool.is_empty() { "Il attend ta réponse.".into() } else { transcript.tool.clone() };
            session.request = transcript.pending();
            session.ask_id = session.request.as_ref().map(|r| r.id.clone()).unwrap_or_default();
        }
        Some(session)
    }

    fn transcript(&mut self, id: &str) {
        if !self.transcripts.get(id).is_some_and(Transcript::exists) {
            let path = crate::tail::transcript(id);
            self.transcripts.insert(id.into(), Transcript { path, ..Default::default() });
        }
    }
}

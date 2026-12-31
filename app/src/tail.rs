use crate::ask::hides;
use crate::codex;
use crate::dates::moment;
use crate::phrases;
use crate::sessions::text;
use serde_json::Value;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

pub struct Tail { path: Option<PathBuf>, position: u64 }

pub fn transcript(id: &str) -> Option<PathBuf> {
    let file = format!("{id}.jsonl");
    std::fs::read_dir(crate::sessions::home().join("projects")).ok()?.flatten().map(|d| d.path().join(&file)).find(|p| p.exists())
}

impl Tail {
    pub fn new(path: Option<PathBuf>) -> Tail { let position = path.as_ref().and_then(|p| std::fs::File::open(p).ok()).and_then(|f| f.metadata().ok()).map(|m| m.len()).unwrap_or(0); Tail { path, position } }

    pub fn fresh(&mut self) -> Vec<String> { self.read().unwrap_or_default() }

    fn read(&mut self) -> Option<Vec<String>> {
        let mut file = std::fs::File::open(self.path.as_ref()?).ok()?;
        if file.metadata().ok()?.len() <= self.position { return None; }
        file.seek(SeekFrom::Start(self.position)).ok()?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).ok()?;
        let end = memchr::memrchr(b'\n', &bytes)? + 1;
        self.position += end as u64;
        Some(bytes[..end].split(|b| *b == b'\n').filter(|l| l.len() > 2).map(|l| String::from_utf8_lossy(l).into_owned()).collect())
    }
}

pub struct Spoken { pub by_user: bool, pub text: String, pub at: f64 }

pub struct Subtitles(Tail);

impl Subtitles {
    pub fn of(id: &str, codex: bool) -> Subtitles { Subtitles(Tail::new(if codex { codex::files(false).into_iter().map(|f| f.path).find(|p| codex::thread_of(p) == id) } else { transcript(id) })) }

    pub fn poll(&mut self) -> Vec<Spoken> { self.0.fresh().iter().flat_map(|l| read_spoken(l)).collect() }
}

pub fn read_spoken(line: &str) -> Vec<Spoken> {
    let claude = line.contains("\"voice_call_talk\"");
    if !claude && !(line.contains("\"realtime_item\"") && line.contains("\"transcript_segment\"")) { return Vec::new(); }
    let Ok(entry) = serde_json::from_str::<Value>(line) else { return Vec::new() };
    if !claude {
        let Some(part) = entry.get("payload").filter(|_| text(&entry, "type") == "realtime_item") else { return Vec::new() };
        return moment(text(&entry, "timestamp")).map(|at| Spoken { by_user: text(part, "role") == "user", text: text(part, "text").trim().into(), at }).into_iter().collect();
    }
    if text(&entry, "subtype") != "voice_call_talk" { return Vec::new(); }
    let Some(at) = entry.get("origin").and_then(|o| moment(text(o, "saidAt"))) else { return Vec::new() };
    text(&entry, "content").split('\n').filter_map(|part| {
        part.strip_prefix("User (voice): ").map(|t| (true, t)).or_else(|| part.strip_prefix("Claude (voice): ").map(|t| (false, t))).map(|(by_user, t)| Spoken { by_user, text: t.chars().filter(|c| !hides(*c)).collect(), at })
    }).collect()
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Order { None, CloseItem, HangUp }

#[derive(Default)]
pub struct Orders { handled: Option<f64> }

impl Orders {
    pub fn handled(&mut self, at: f64) { self.handled = Some(at); }
    pub fn repeats(&self, at: f64) -> bool { self.handled.is_some_and(|h| at < h + 4.0) }

    pub fn judge(&self, said: &Spoken, now: f64, item_open: bool) -> Order {
        if !said.by_user || now - said.at > 10.0 || self.repeats(said.at) && !phrases::any_hang_up(&said.text) { return Order::None; }
        if item_open && phrases::any_item_ok(&said.text) { return Order::CloseItem; }
        if phrases::any_goodbye(&said.text) { Order::HangUp } else { Order::None }
    }
}

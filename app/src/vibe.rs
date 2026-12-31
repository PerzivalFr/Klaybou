use crate::programs::Programs;
use crate::say::Say;
use crate::sessions::{clean, now, read_shared, text, Session, State};
use crate::win;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const PROCESS: &str = "vibe";
const SHOWN: f64 = 30.0 * 60.0;
const TAIL: u64 = 4 << 20;

fn home() -> PathBuf { std::env::var_os("VIBE_HOME").map(PathBuf::from).unwrap_or_else(|| crate::settings::user().join(".vibe")) }

#[cfg(windows)]
fn app() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Programs\le-chat-desktop\Vibe.exe")).filter(|p| p.exists()) }
#[cfg(unix)]
fn app() -> Option<PathBuf> { None }

pub fn present() -> bool { home().join("logs").is_dir() || app().is_some() }

pub fn open() { if let Some(p) = app() { let _ = std::process::Command::new(p).spawn(); } }

pub fn in_front() -> bool { win::pids("vibe").contains(&win::owner(win::front())) }

#[derive(Default, Clone, PartialEq, Debug)]
struct Story { running: bool, child: bool, title: String, began: f64, ended: f64, last: String, permits: Vec<(String, String)>, asks: Vec<(String, String)> }

impl Story {
    fn learn(&mut self, line: &Value) {
        let load = &line["payload"];
        match text(line, "type") {
            "callback_registered" => {
                let detail = &load["routing"]["detail"];
                let (tool, input) = (text(&detail["effect"], "toolName"), &detail["effect"]["input"]);
                let what = ["command", "path", "file_path", "url", "description"].iter().map(|k| text(input, k)).find(|v| !v.is_empty()).unwrap_or(tool);
                self.permits.push((text(load, "callback_id").into(), clean(what)));
            }
            "callback_resolved" => self.permits.retain(|p| p.0 != text(load, "callback_id")),
            "projection_delta" => for part in load["delta"].as_array().into_iter().flatten() {
                if part["entry"].is_object() { self.entry(&part["entry"]); }
                if part["state"].is_object() { self.state(&part["state"]); }
            },
            _ => {}
        }
    }

    fn entry(&mut self, entry: &Value) {
        if text(entry, "type") == "message" && text(entry, "role") == "assistant" {
            let said: Vec<&str> = entry["content"].as_array().into_iter().flatten().map(|c| text(c, "text")).collect();
            self.last = clean(&said.join(" "));
        }
        if !text(&entry["detail"], "toolName").ends_with("ask_user_question") { return; }
        let id = text(entry, "id").to_string();
        self.asks.retain(|a| a.0 != id);
        if text(entry, "generationStatus") == "in_progress" { self.asks.push((id, clean(text(&entry["detail"]["input"]["questions"][0], "question")))); }
    }

    fn state(&mut self, state: &Value) {
        let (session, turn) = (&state["session"], &state["latestTurn"]);
        let moment = |v: &Value| v.as_f64().unwrap_or(0.0) / 1000.0;
        self.running = text(&session["status"], "type") == "running";
        self.child = !text(session, "parentSessionId").is_empty();
        self.title = text(session, "title").into();
        (self.began, self.ended) = (moment(&turn["startedAt"]), moment(&turn["completedAt"]));
        if !self.running { self.permits.clear(); self.asks.clear(); }
    }

    fn told(&self, id: &str, say: &Say) -> Option<Session> {
        if self.child { return None; }
        let mut s = Session::new(id.into(), if self.title.is_empty() { "Vibe".into() } else { self.title.clone() }, false);
        s.other = 3;
        if let Some((id, question)) = self.asks.first() {
            (s.state, s.since, s.ask_id) = (State::Waiting, self.began, id.clone());
            s.detail = if question.is_empty() { "Il a une question pour toi.".into() } else { question.clone() };
        } else if let Some((id, what)) = self.permits.first() {
            (s.state, s.since, s.ask_id) = (State::Waiting, self.began, id.clone());
            s.detail = format!("{}{what}", say.it("Autorisation demandée : "));
        } else if self.running {
            (s.state, s.since) = (State::Working, self.began);
        } else {
            let recent = self.ended > 0.0 && now() - self.ended < SHOWN;
            (s.state, s.since) = (if recent { State::Done } else { State::Idle }, if self.ended > 0.0 { self.ended } else { now() });
            if recent { s.detail = self.last.clone(); }
        }
        Some(s)
    }
}

fn segments(place: &Path) -> Vec<(PathBuf, u64, Option<SystemTime>)> {
    let mut all: Vec<_> = std::fs::read_dir(place.join("journal")).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "jsonl")).filter_map(|f| { let m = f.metadata().ok()?; Some((f.path(), m.len(), m.modified().ok())) }).collect();
    all.sort();
    all
}

fn tell(place: &Path, parts: &[(PathBuf, u64, Option<SystemTime>)]) -> Option<Story> {
    let mut story = Story::default();
    let current: Option<Value> = read_shared(&place.join("CURRENT"), 0).ok().and_then(|t| serde_json::from_str(&t).ok());
    if let Some(kept) = current.and_then(|c| read_shared(&place.join("generations").join(text(&c, "generation")).join("projection-state.json"), 0).ok()).and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        for entry in kept["snapshot"]["history"]["entries"].as_array().into_iter().flatten() { story.entry(entry); }
        story.state(&kept["snapshot"]);
    }
    for (path, _, _) in parts.iter().skip(parts.len().saturating_sub(2)) { for line in read_shared(path, TAIL).ok()?.lines() { if let Ok(v) = serde_json::from_str(line) { story.learn(&v); } } }
    Some(story)
}

type Known = (Vec<(PathBuf, u64, Option<SystemTime>)>, Story);

#[derive(Default)]
pub struct VibeReader { known: HashMap<String, Known> }

impl VibeReader {
    pub fn read(&mut self, programs: &Programs, say: &Say) -> Vec<Session> {
        let logs = home().join("logs").join("session");
        let mut found = Vec::new();
        for lock in std::fs::read_dir(logs.join("active")).into_iter().flatten().flatten().map(|f| f.path()) {
            let Some(id) = lock.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".lock.json")).map(String::from) else { continue };
            let Some(held) = read_shared(&lock, 0).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
            if !programs.name(held["process_id"].as_u64().unwrap_or(0) as u32).contains("vibe") { continue; }
            let place = logs.join("unified").join(&id);
            let parts = segments(&place);
            if self.known.get(&id).is_none_or(|k| k.0 != parts) { if let Some(story) = tell(&place, &parts) { self.known.insert(id.clone(), (parts, story)); } }
            found.extend(self.known.get(&id).and_then(|k| k.1.told(&id, say)));
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn state(kind: &str) -> Value { json!({"session": {"status": {"type": kind}, "title": "Essai", "parentSessionId": null}, "latestTurn": {"startedAt": 1000.0, "completedAt": if kind == "idle" { json!(now() * 1000.0) } else { Value::Null }}}) }

    #[test]
    fn follows_a_whole_turn() {
        let say = Say::new("fr");
        let mut s = Story::default();
        let mut step = |v: Value| { s.learn(&v); let t = s.told("a", &say).unwrap(); (t.state, t.detail) };
        assert_eq!(step(json!({"type": "projection_delta", "payload": {"delta": [{"state": state("running")}]}})).0, State::Working);
        let ask = |status: &str| json!({"type": "projection_delta", "payload": {"delta": [{"entry": {"type": "effect", "id": "e", "generationStatus": status, "detail": {"toolName": "ui.ask_user_question", "input": {"questions": [{"question": "Bleu ou rouge ?"}]}}}}]}});
        assert_eq!(step(ask("in_progress")), (State::Waiting, "Bleu ou rouge ?".into()));
        assert_eq!(step(ask("completed")).0, State::Working);
        assert_eq!(step(json!({"type": "callback_registered", "payload": {"callback_id": "c", "routing": {"detail": {"effect": {"toolName": "file_system.bash", "input": {"command": "mkdir x"}}}}}})), (State::Waiting, "Autorisation demandée : mkdir x".into()));
        assert_eq!(step(json!({"type": "callback_resolved", "payload": {"callback_id": "c"}})).0, State::Working);
        assert_eq!(step(json!({"type": "projection_delta", "payload": {"delta": [{"entry": {"type": "message", "role": "assistant", "content": [{"text": "C'est fait."}]}}, {"state": state("idle")}]}})), (State::Done, "C'est fait.".into()));
    }
}

use crate::dates::moment;
use crate::sessions::{now, text};
use memchr::memmem;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const FIRST_LOOK: u64 = 128 << 20;
const LONGEST: f64 = 12.0 * 3600.0;
const CLUES: [&str; 5] = ["\"run_in_background\":true", "Command running in background with ID: ", "Async agent launched successfully", "<task-notification>", "\"TaskStop\""];

struct Task { at: f64, output: Option<PathBuf> }

#[derive(Default)]
pub struct Behind { path: Option<PathBuf>, position: Option<u64>, lasting: HashSet<String>, open: HashMap<String, Task> }

impl Behind {
    pub fn new(path: Option<PathBuf>) -> Behind { Behind { path, ..Default::default() } }

    pub fn follows(&self, path: &Option<PathBuf>) -> bool { self.path == *path }

    pub fn count(&mut self, since: f64) -> usize {
        let _ = self.advance();
        self.open.retain(|_, t| t.at >= since && now() - t.at < LONGEST && !t.output.as_deref().is_some_and(over));
        self.open.len()
    }

    fn advance(&mut self) -> Option<()> {
        let mut file = std::fs::File::open(self.path.as_ref()?).ok()?;
        let length = file.metadata().ok()?.len();
        let mut at = self.position.unwrap_or(length.saturating_sub(FIRST_LOOK));
        if at >= length { self.position = Some(at.min(length)); return None; }
        file.seek(SeekFrom::Start(at)).ok()?;
        let (mut held, mut part) = (Vec::new(), vec![0u8; 4 << 20]);
        loop {
            let got = file.read(&mut part).ok()?;
            if got == 0 { break; }
            held.extend_from_slice(&part[..got]);
            let Some(end) = memchr::memrchr(b'\n', &held).map(|e| e + 1) else { continue };
            for line in held[..end].split(|b| *b == b'\n') { self.learn(line); }
            held.drain(..end);
            at += end as u64;
        }
        self.position = Some(at);
        Some(())
    }

    fn learn(&mut self, line: &[u8]) {
        if !CLUES.iter().any(|c| memmem::find(line, c.as_bytes()).is_some()) { return; }
        let Ok(entry) = serde_json::from_slice::<Value>(line) else { return };
        let kind = text(&entry, "type");
        let told = matches!(kind, "queue-operation" | "attachment") || entry.get("origin").is_some_and(|o| text(o, "kind") == "task-notification");
        if told { if let Ok(whole) = std::str::from_utf8(line) { self.close(whole); } }
        let at = moment(text(&entry, "timestamp")).unwrap_or(0.0);
        for block in entry.get("message").and_then(|m| m.get("content")).and_then(Value::as_array).into_iter().flatten() {
            match (kind, text(block, "type")) {
                ("assistant", "tool_use") => {
                    let Some(input) = block.get("input") else { continue };
                    if text(block, "name") == "TaskStop" { self.open.remove(text(input, "task_id")); }
                    if lasts(text(input, "command")) { self.lasting.insert(text(block, "id").into()); }
                }
                ("user", "tool_result") if !self.lasting.contains(text(block, "tool_use_id")) => if let Some((id, output)) = started(&said(block)) { self.open.insert(id, Task { at, output }); },
                _ => {}
            }
        }
    }

    fn close(&mut self, whole: &str) {
        for part in whole.split("<task-id>").skip(1) { if let Some((id, _)) = part.split_once("</task-id>") { self.open.remove(id); } }
    }
}

fn said(block: &Value) -> String {
    match block.get("content") {
        Some(Value::String(one)) => one.clone(),
        Some(Value::Array(parts)) => parts.iter().map(|p| text(p, "text")).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

fn started(told: &str) -> Option<(String, Option<PathBuf>)> {
    let name = |rest: &str| rest.chars().take_while(char::is_ascii_alphanumeric).collect::<String>();
    let told = told.trim_start();
    if let Some(rest) = told.strip_prefix(CLUES[1]) {
        let output = rest.split_once("written to: ").and_then(|(_, r)| r.split_once(".output")).map(|(p, _)| PathBuf::from(format!("{p}.output")));
        return Some((name(rest), output)).filter(|t| !t.0.is_empty());
    }
    if !told.starts_with(CLUES[2]) { return None; }
    Some((name(told.split_once("agentId: ")?.1), None)).filter(|t| !t.0.is_empty())
}

fn over(output: &Path) -> bool { crate::sessions::read_shared(output, 60).is_ok_and(|t| t.trim_end().rsplit('\n').next().is_some_and(|l| l.starts_with("[exited with code"))) }

fn lasts(command: &str) -> bool {
    let words: Vec<String> = command.to_lowercase().split(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|' | '"' | '\'' | '(' | ')')).filter(|w| !w.is_empty()).map(String::from).collect();
    words.iter().any(|w| matches!(w.as_str(), "serve" | "http.server" | "nodemon" | "live-server" | "--watch" | "runserver"))
        || words.windows(2).any(|w| matches!((w[0].as_str(), w[1].as_str()), ("npm" | "pnpm" | "yarn" | "bun", "start") | ("run" | "npm" | "pnpm" | "yarn" | "bun" | "next" | "nuxt" | "astro" | "wrangler", "dev") | ("run", "watch") | ("npx" | "bunx", "vite")) || w[1] == "-f" && matches!(w[0].as_str(), "tail" | "logs"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn learned(lines: &[Value]) -> Vec<String> {
        let mut b = Behind::default();
        for l in lines { b.learn(l.to_string().as_bytes()); }
        let mut ids: Vec<String> = b.open.into_keys().collect();
        ids.sort();
        ids
    }

    fn call(id: &str, command: &str) -> Value { serde_json::json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":id,"name":"Bash","input":{"command":command,"run_in_background":true}}]}}) }

    fn result(id: &str, told: &str) -> Value { serde_json::json!({"type":"user","timestamp":"2026-12-30T18:00:00.000Z","message":{"content":[{"type":"tool_result","tool_use_id":id,"content":told}]}}) }

    const RUN: &str = "Command running in background with ID: b1abc. Output is being written to: C:\\x\\b1abc.output. You will be notified";

    #[test]
    fn follows_work_until_it_ends() {
        assert_eq!(learned(&[call("t", "bash rendu.sh"), result("t", RUN)]), ["b1abc"]);
        assert_eq!(learned(&[call("t", "bash rendu.sh 2>/dev/null; echo watch dev"), result("t", RUN)]), ["b1abc"]);
        for server in ["npm run dev", "cd site && yarn dev --port 3000", "python -m http.server 80", "docker logs -f web"] { assert_eq!(learned(&[call("t", server), result("t", RUN)]), Vec::<String>::new()); }
        let end = serde_json::json!({"type":"queue-operation","operation":"enqueue","content":"<task-notification>\n<task-id>b1abc</task-id>"});
        assert_eq!(learned(&[result("t", RUN), end]), Vec::<String>::new());
        let stop = serde_json::json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":"s","name":"TaskStop","input":{"task_id":"b1abc"}}]}});
        assert_eq!(learned(&[result("t", RUN), stop]), Vec::<String>::new());
        assert_eq!(learned(&[result("t", "Async agent launched successfully. (x)\nagentId: a99 (internal")]), ["a99"]);
    }

    #[test]
    fn ignores_quotes() {
        assert_eq!(learned(&[result("t", &format!("voici : {RUN}"))]), Vec::<String>::new());
        let quoted = result("t", "<task-notification><task-id>b1abc</task-id>");
        assert_eq!(learned(&[result("t", RUN), quoted]), ["b1abc"]);
    }
}

use crate::ask::Request;
use crate::codex::home;
use crate::say::Say;
use crate::sessions::{now, read_shared, text};
use crate::settings::folder;
use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{FlushFileBuffers, ReadFile, WriteFile, PIPE_ACCESS_DUPLEX};
use windows::Win32::System::Pipes::*;

const EVENT: &str = "PermissionRequest";
pub const MARK: &str = "codex-hook";
pub const HIDDEN: u32 = 0x08000000;

#[derive(Clone)]
pub struct Held { pub thread: String, pub folder: String, pub request: Request, pub since: f64, answer: Arc<AtomicU8> }

static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());
static FRESH: AtomicBool = AtomicBool::new(false);

const RELEASED: u8 = 1;

pub fn waiting() -> Vec<Held> { HELD.lock().unwrap().clone() }
pub fn take_fresh() -> bool { FRESH.swap(false, Ordering::SeqCst) }

pub fn decide(id: &str, allow: bool) -> bool { reply(id, if allow { b'A' } else { b'D' }) }
pub fn release(id: &str) { reply(id, RELEASED); }

fn reply(id: &str, answer: u8) -> bool {
    let held = HELD.lock().unwrap();
    let Some(asked) = held.iter().find(|h| h.request.id == id) else { return false };
    asked.answer.store(answer, Ordering::SeqCst);
    true
}

#[derive(Clone, Copy)]
struct Line(isize);

impl Line { fn raw(self) -> HANDLE { HANDLE(self.0 as *mut _) } }

pub fn pipe_name() -> String { crate::option("--pipe").unwrap_or_else(|| format!("klaybou-codex-{}", std::env::var("USERNAME").unwrap_or_default())) }

pub fn listen(allowed: Arc<RwLock<crate::settings::Settings>>, ring: impl Fn() + Send + Sync + Clone + 'static) {
    std::thread::spawn(move || loop {
        let name = HSTRING::from(format!(r"\\.\pipe\{}", pipe_name()));
        unsafe {
            let line = CreateNamedPipeW(&name, PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES, 1 << 16, 1 << 16, 0, None);
            if line == INVALID_HANDLE_VALUE { std::thread::sleep(Duration::from_secs(5)); continue; }
            let joined = ConnectNamedPipe(line, None);
            if joined.is_err() && windows::Win32::Foundation::GetLastError() != windows::Win32::Foundation::ERROR_PIPE_CONNECTED { let _ = CloseHandle(line); continue; }
            let (line, allowed, ring) = (Line(line.0 as isize), allowed.clone(), ring.clone());
            std::thread::spawn(move || { serve(line, &allowed, &ring); let _ = DisconnectNamedPipe(line.raw()); let _ = CloseHandle(line.raw()); });
        }
    });
}

fn read(line: Line, count: usize) -> Option<Vec<u8>> {
    let mut bytes = vec![0u8; count];
    let mut done = 0;
    while done < count {
        let mut got = 0u32;
        unsafe { ReadFile(line.raw(), Some(&mut bytes[done..]), Some(&mut got), None).ok()?; }
        if got == 0 { return None; }
        done += got as usize;
    }
    Some(bytes)
}

fn serve(line: Line, allowed: &RwLock<crate::settings::Settings>, ring: &impl Fn()) {
    let Some(size) = read(line, 4).map(|b| i32::from_le_bytes(b.try_into().unwrap())).filter(|s| *s > 0 && *s <= 8 << 20) else { return };
    let Some(entry) = read(line, size as usize).and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { return };
    let (on, say) = { let s = allowed.read().unwrap(); (s.yes("codex-follows") && s.yes("codex-answers"), Say::new(&s.language)) };
    let Some(input) = entry.get("tool_input").filter(|_| on && text(&entry, "hook_event_name") == EVENT) else { return };
    let id = format!("codex-{:x}-{:x}", (now() * 1e6) as u64, line.0);
    let asked = Held { thread: text(&entry, "session_id").into(), folder: text(&entry, "cwd").into(), request: Request::from_codex(&id, text(&entry, "tool_name"), input, &say), since: now(), answer: Arc::default() };
    HELD.lock().unwrap().push(asked.clone());
    FRESH.store(true, Ordering::SeqCst);
    ring();
    let mut answer = 0;
    while answer == 0 {
        std::thread::sleep(Duration::from_millis(60));
        answer = asked.answer.load(Ordering::SeqCst);
        if unsafe { PeekNamedPipe(line.raw(), None, 0, None, None, None) }.is_err() { break; }
    }
    if answer > RELEASED {
        unsafe {
            let _ = WriteFile(line.raw(), Some(&[answer]), None, None);
            let _ = FlushFileBuffers(line.raw());
        }
    }
    HELD.lock().unwrap().retain(|h| h.request.id != id);
    FRESH.store(true, Ordering::SeqCst);
    ring();
}

fn hooks_file() -> PathBuf { home().join("hooks.json") }

fn hooks() -> Option<Map<String, Value>> {
    if !hooks_file().exists() { return Some(Map::new()); }
    let text = read_shared(&hooks_file(), 0).ok()?;
    if text.trim().is_empty() { return Some(Map::new()); }
    match serde_json::from_str(&text).ok()? { Value::Object(map) => Some(map), _ => None }
}

fn groups(all: &Map<String, Value>) -> Vec<Value> { all.get("hooks").and_then(|h| h.get(EVENT)).and_then(Value::as_array).cloned().unwrap_or_default() }

fn ours(group: &Value) -> bool { group.to_string().contains(MARK) }

pub fn installed() -> bool { hooks().is_some_and(|all| groups(&all).iter().any(ours)) }

pub fn install() -> bool {
    let Some(all) = hooks() else { return false };
    let mut kept = groups(&all);
    if kept.iter().any(ours) { return true; }
    let file = folder().join("codex-hook.exe");
    if !file.exists() && (std::fs::create_dir_all(folder()).is_err() || std::fs::write(&file, include_bytes!("../../assets/codex-hook.exe")).is_err()) { return false; }
    let path = file.display().to_string();
    let command = if path.chars().all(|c| c.is_alphanumeric() || ":\\._-".contains(c)) { path } else { format!("& '{}'", path.replace('\'', "''")) };
    kept.push(json!({ "hooks": [{ "type": "command", "command": command, "timeout": 3600 }] }));
    save(all, kept)
}

pub fn remove() -> bool {
    let Some(all) = hooks() else { return false };
    let before = groups(&all);
    let kept: Vec<Value> = before.iter().filter(|g| !ours(g)).cloned().collect();
    kept.len() == before.len() || save(all, kept)
}

fn save(mut all: Map<String, Value>, groups: Vec<Value>) -> bool {
    let mut events = all.get("hooks").and_then(Value::as_object).cloned().unwrap_or_default();
    if groups.is_empty() { events.remove(EVENT); } else { events.insert(EVENT.into(), Value::Array(groups)); }
    if events.is_empty() { all.remove("hooks"); } else { all.insert("hooks".into(), Value::Object(events)); }
    if all.is_empty() { return std::fs::remove_file(hooks_file()).is_ok(); }
    let fresh = hooks_file().with_extension("json.klaybou");
    let Ok(text) = serde_json::to_string_pretty(&all) else { return false };
    std::fs::write(&fresh, text + "\n").is_ok() && std::fs::rename(fresh, hooks_file()).is_ok()
}

pub fn program() -> Option<PathBuf> { crate::win::program_of(*crate::win::pids("codex").iter().next()?) }

pub fn send(thread: &str, message: &str, say: &Say) -> Option<String> {
    let Some(program) = program() else { return Some(say.it("Codex n'est pas ouvert.").into()) };
    let failed = || Some(say.it("Le message n'est pas parti. Réessaie.").to_string());
    let Ok(mut sending) = Command::new(program).args(["queue", "--thread", thread, "--message", message]).creation_flags(HIDDEN).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return failed() };
    for _ in 0..400 {
        match sending.try_wait() { Ok(Some(code)) => return if code.success() { None } else { failed() }, Ok(None) => std::thread::sleep(Duration::from_millis(50)), Err(_) => break }
    }
    let _ = sending.kill();
    failed()
}

pub fn trust() -> String {
    let Some(program) = program() else { return String::new() };
    let Ok(mut server) = Command::new(program).arg("app-server").creation_flags(HIDDEN).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return String::new() };
    let (Some(mut input), Some(output)) = (server.stdin.take(), server.stdout.take()) else { return String::new() };
    let (tell, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || for line in BufReader::new(output).lines().map_while(Result::ok) { if line.contains("\"id\":2") { let _ = tell.send(line); return; } });
    let ask = json!({ "id": 2, "method": "hooks/list", "params": { "cwds": [home().display().to_string()] } });
    let hello = json!({ "id": 1, "method": "initialize", "params": { "clientInfo": { "name": "klaybou", "title": "Klaybou", "version": "1" }, "capabilities": { "experimentalApi": true } } });
    let _ = writeln!(input, "{hello}\n{}\n{ask}", json!({ "method": "initialized" }));
    let _ = input.flush();
    let answer = heard.recv_timeout(Duration::from_secs(20)).unwrap_or_default();
    drop(input);
    for _ in 0..30 { if !matches!(server.try_wait(), Ok(None)) { break; } std::thread::sleep(Duration::from_millis(100)); }
    let _ = server.kill();
    let _ = server.wait();
    serde_json::from_str::<Value>(&answer).map(|a| seen(&a)).unwrap_or_default()
}

fn seen(part: &Value) -> String {
    match part {
        Value::Object(map) => {
            if text(part, "command").contains(MARK) && !text(part, "trustStatus").is_empty() { return if map.get("enabled") == Some(&Value::Bool(false)) { "untrusted".into() } else { text(part, "trustStatus").into() }; }
            map.values().map(seen).find(|s| !s.is_empty()).unwrap_or_default()
        }
        Value::Array(list) => list.iter().map(seen).find(|s| !s.is_empty()).unwrap_or_default(),
        _ => String::new(),
    }
}

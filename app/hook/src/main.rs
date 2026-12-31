use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

fn main() {
    let mut asked = Vec::new();
    if std::io::stdin().read_to_end(&mut asked).is_err() || asked.is_empty() || asked.len() > 8 << 20 { return; }
    let name = std::env::args().nth(1).unwrap_or_else(|| format!("klaybou-codex-{}", std::env::var("USERNAME").unwrap_or_default()));
    let started = Instant::now();
    let mut line = loop {
        match OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\{name}")) {
            Ok(line) => break line,
            Err(_) if started.elapsed() < Duration::from_millis(400) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => return,
        }
    };
    if line.write_all(&(asked.len() as i32).to_le_bytes()).is_err() || line.write_all(&asked).is_err() || line.flush().is_err() { return; }
    let mut answer = [0u8];
    if line.read_exact(&mut answer).is_err() { return; }
    let decision = match answer[0] { b'A' => r#"{"behavior":"allow"}"#, b'D' => r#"{"behavior":"deny","message":"The user denied this from Klaybou."}"#, _ => return };
    println!(r#"{{"hookSpecificOutput":{{"hookEventName":"PermissionRequest","decision":{decision}}}}}"#);
}

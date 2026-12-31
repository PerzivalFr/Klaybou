use crate::claude_app::runs;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PLAYERS: [&str; 2] = ["com.spotify.client", "com.apple.Music"];
const PATIENCE: Duration = Duration::from_secs(2);

pub fn playing() -> bool { PLAYERS.iter().any(|p| runs(p) && ask(&format!("tell application id \"{p}\" to if player state is playing then return \"Playing\"")).contains("Playing")) }

fn ask(script: &str) -> String {
    let Ok(mut child) = Command::new("/usr/bin/osascript").args(["-e", script]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return String::new() };
    let end = Instant::now() + PATIENCE;
    while matches!(child.try_wait(), Ok(None)) {
        if Instant::now() >= end { let _ = child.kill(); let _ = child.wait(); return String::new(); }
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut text = String::new();
    if let Some(mut out) = child.stdout.take() { let _ = out.read_to_string(&mut text); }
    text
}

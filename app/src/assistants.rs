use crate::settings::{user, Settings};
use crate::{claude_app, codex, gemini, vibe, win};

pub const ALL: [(&str, &str); 4] = [("Claude Code", "follows"), ("Codex", "codex-follows"), ("Gemini", "gemini-follows"), ("Vibe", "mistral-follows")];

pub fn present() -> [bool; 4] {
    let claude = user().join(".claude").is_dir() || std::env::var_os("APPDATA").is_some_and(|a| std::path::Path::new(&a).join("Claude").is_dir());
    [claude, codex::present(), gemini::present(), vibe::present()]
}

pub fn one_is_open(s: &Settings) -> bool {
    let followed = ALL.map(|(_, key)| s.yes(key));
    let open = [claude_app::is_open, || win::has_window(crate::codex_app::PROCESS), || win::has_window(gemini::PROCESS), || win::has_window(vibe::PROCESS)];
    let none = !followed.contains(&true);
    (0..ALL.len()).any(|i| (followed[i] || none) && open[i]())
}

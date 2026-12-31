#![cfg_attr(windows, windows_subsystem = "windows")]

mod able;
mod act;
mod actor;
mod app;
mod archive;
mod art;
mod ask;
mod assistants;
mod behind;
mod call;
mod cards;
mod catalogue;
mod changes;
mod check;
mod codex;
mod companion;
mod crowd;
mod dates;
mod dialog;
mod editor;
mod ext;
mod feed;
mod flow;
mod gauges;
mod gif;
mod icons;
mod keys;
#[cfg_attr(unix, allow(dead_code))]
mod labels;
mod levels;
mod limits;
mod log;
mod look;
mod pages;
mod phrases;
mod postcard;
mod preview;
mod prompt;
mod recap;
mod say;
mod sessions;
mod settings;
mod share;
mod sprites;
mod tail;
mod tokens;
mod ui;
mod update;
mod usage;
mod vibe;
mod view;

#[cfg_attr(windows, path = "windows/audio.rs")]
#[cfg_attr(unix, path = "unix/audio.rs")]
mod audio;
#[cfg_attr(windows, path = "windows/claude_app.rs")]
#[cfg_attr(target_os = "linux", path = "linux/claude_app.rs")]
#[cfg_attr(target_os = "macos", path = "mac/claude_app.rs")]
mod claude_app;
#[cfg_attr(windows, path = "windows/clip.rs")]
#[cfg_attr(target_os = "linux", path = "linux/clip.rs")]
#[cfg_attr(target_os = "macos", path = "mac/clip.rs")]
mod clip;
#[cfg_attr(windows, path = "windows/clock.rs")]
#[cfg_attr(unix, path = "unix/clock.rs")]
mod clock;
#[cfg_attr(windows, path = "windows/codex_app.rs")]
#[cfg_attr(unix, path = "unix/codex_app.rs")]
mod codex_app;
#[cfg_attr(windows, path = "windows/desk.rs")]
#[cfg_attr(target_os = "linux", path = "linux/desk.rs")]
#[cfg_attr(target_os = "macos", path = "mac/desk.rs")]
mod desk;
#[cfg_attr(windows, path = "windows/ear.rs")]
#[cfg_attr(unix, path = "unix/ear.rs")]
mod ear;
#[cfg_attr(windows, path = "windows/film.rs")]
#[cfg_attr(unix, path = "soft/film.rs")]
mod film;
#[cfg_attr(windows, path = "windows/gate.rs")]
#[cfg_attr(unix, path = "unix/gate.rs")]
mod gate;
#[cfg_attr(windows, path = "windows/gemini.rs")]
#[cfg_attr(unix, path = "unix/gemini.rs")]
mod gemini;
#[cfg_attr(windows, path = "windows/gfx.rs")]
#[cfg_attr(unix, path = "soft/gfx.rs")]
mod gfx;
#[cfg_attr(windows, path = "windows/grip.rs")]
#[cfg_attr(target_os = "linux", path = "linux/grip.rs")]
#[cfg_attr(target_os = "macos", path = "mac/grip.rs")]
mod grip;
#[cfg_attr(windows, path = "windows/image.rs")]
#[cfg_attr(unix, path = "soft/image.rs")]
mod image;
#[cfg_attr(windows, path = "windows/meters.rs")]
#[cfg_attr(unix, path = "unix/meters.rs")]
mod meters;
#[cfg_attr(windows, path = "windows/programs.rs")]
#[cfg_attr(unix, path = "unix/programs.rs")]
mod programs;
#[cfg_attr(windows, path = "windows/setup.rs")]
#[cfg_attr(unix, path = "unix/setup.rs")]
mod setup;
#[cfg_attr(windows, path = "windows/tray.rs")]
#[cfg_attr(target_os = "linux", path = "linux/tray.rs")]
#[cfg_attr(target_os = "macos", path = "mac/tray.rs")]
mod tray;
#[cfg_attr(windows, path = "windows/uia.rs")]
#[cfg_attr(unix, path = "unix/uia.rs")]
mod uia;
#[cfg_attr(windows, path = "windows/web.rs")]
#[cfg_attr(unix, path = "unix/web.rs")]
mod web;
#[cfg_attr(windows, path = "windows/win.rs")]
#[cfg_attr(unix, path = "unix/win.rs")]
mod win;

#[cfg(unix)]
mod fault;
#[cfg(unix)]
#[cfg_attr(target_os = "linux", path = "linux/music.rs")]
#[cfg_attr(target_os = "macos", path = "mac/music.rs")]
mod music;

fn main() {
    #[cfg(unix)]
    if std::env::args().any(|a| a == "--codex-hook") { leave(0); }
    desk::harden();
    if let Some(kind) = option("--check") {
        check::print(&kind);
        leave(0);
    }
    std::panic::set_hook(Box::new(|e| { log::log(&format!("panic {e}")); win::restore_any(); }));
    if !win::aside() { let _ = std::env::set_current_dir(win::system()); }
    let ended = app::run();
    win::restore_any();
    leave(ended.is_err() as u32)
}

fn leave(code: u32) -> ! {
    let _ = std::io::Write::flush(&mut std::io::stdout());
    desk::leave(code)
}

pub fn option(name: &str) -> Option<String> { std::env::args().skip_while(|a| a != name).nth(1) }

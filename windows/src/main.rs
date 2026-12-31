#![windows_subsystem = "windows"]

mod act;
mod actor;
mod app;
mod ask;
mod audio;
mod behind;
mod call;
mod changes;
mod claude_app;
mod codex_app;
mod archive;
mod art;
mod cards;
mod catalogue;
mod check;
mod codex;
mod companion;
mod crowd;
mod dates;
mod dialog;
mod ear;
mod editor;
mod ext;
mod feed;
mod film;
mod flow;
mod gate;
mod gauges;
mod gemini;
mod gfx;
mod gif;
mod icons;
mod keys;
mod labels;
mod levels;
mod limits;
mod log;
mod look;
mod pages;
mod phrases;
mod postcard;
mod preview;
mod programs;
mod prompt;
mod recap;
mod say;
mod sessions;
mod settings;
mod setup;
mod share;
mod sprites;
mod tail;
mod tokens;
mod tray;
mod ui;
mod uia;
mod update;
mod usage;
mod vibe;
mod view;
mod web;
mod win;

fn main() {
    unsafe { use windows::Win32::System::LibraryLoader::*; let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS); }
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
    unsafe { let _ = windows::Win32::System::Threading::TerminateProcess(windows::Win32::System::Threading::GetCurrentProcess(), code); }
    std::process::exit(code as i32)
}

pub fn option(name: &str) -> Option<String> { std::env::args().skip_while(|a| a != name).nth(1) }

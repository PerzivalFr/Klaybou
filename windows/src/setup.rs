use crate::win;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows::core::{Interface, Result, HSTRING};
use windows::Win32::Foundation::{CloseHandle, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

fn local() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()) }
fn home() -> PathBuf { local().join("Programs").join("Klaybou") }
fn shortcut() -> PathBuf { PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Start Menu\Programs\Startup\Klaybou.lnk") }
fn running() -> PathBuf { std::env::current_exe().unwrap_or_default() }

fn same(a: &Path, b: &Path) -> bool { let plain = |p: &Path| p.to_string_lossy().trim_start_matches(r"\\?\").to_lowercase(); plain(a) == plain(b) }

fn link() -> Result<IShellLinkW> { unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) } }

fn target() -> Option<PathBuf> {
    if !shortcut().exists() { return None; }
    let mut text = [0u16; 1024];
    unsafe {
        let link = link().ok()?;
        link.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(shortcut().as_path()), STGM_READ).ok()?;
        link.GetPath(&mut text, std::ptr::null_mut(), 0).ok()?;
    }
    let end = text.iter().position(|c| *c == 0)?;
    (end > 0).then(|| PathBuf::from(String::from_utf16_lossy(&text[..end])))
}

fn point(to: &Path) -> Result<()> {
    unsafe {
        let link = link()?;
        link.SetPath(&HSTRING::from(to))?;
        link.SetWorkingDirectory(&HSTRING::from(to.parent().unwrap_or(to)))?;
        link.cast::<IPersistFile>()?.Save(&HSTRING::from(shortcut().as_path()), true)
    }
}

pub fn starts_with_windows() -> bool { target().is_some_and(|t| same(&t, &running())) }

pub fn follow_launch(launch: String) {
    static ONE: Mutex<()> = Mutex::new(());
    if win::aside() { return; }
    std::thread::spawn(move || {
        let _one = ONE.lock().unwrap();
        let _com = crate::uia::Com::start();
        let wanted = !launch.is_empty() && launch != "Never";
        if starts_with_windows() == wanted { return; }
        if wanted { let _ = point(&running()); } else { let _ = std::fs::remove_file(shortcut()); }
    });
}

pub fn has_older_copy() -> bool { let t = target().unwrap_or_else(|| home().join("Klaybou.exe")); !same(&t, &running()) && t.exists() }

pub fn is_installed() -> bool { starts_with_windows() || same(&home().join("Klaybou.exe"), &running()) }

fn others(target: &Path) -> Vec<u32> {
    let programs = crate::programs::Programs::now();
    let own = running().file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut session = 0;
    unsafe { let _ = windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(GetCurrentProcessId(), &mut session); }
    programs.all().filter(|(id, name)| {
        let mut theirs = u32::MAX;
        unsafe { let _ = windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(*id, &mut theirs); }
        *id != std::process::id() && theirs == session && (*name == own.as_str() && own.starts_with("klaybou") || name.starts_with("klaybou") && win::program_of(*id).is_some_and(|p| same(&p, target)))
    }).map(|p| p.0).collect()
}

fn close(pid: u32) {
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid) else { return };
        for h in win::windows().into_iter().filter(|h| win::owner(*h) == pid && win::visible(*h)) { let _ = PostMessageW(win::raw(h), WM_CLOSE, WPARAM(0), LPARAM(0)); }
        if WaitForSingleObject(process, 3000).0 != 0 { let _ = TerminateProcess(process, 0); WaitForSingleObject(process, 3000); }
        let _ = CloseHandle(process);
    }
}

pub fn install() -> std::result::Result<(), String> {
    let _com = crate::uia::Com::start();
    let to = target().unwrap_or_else(|| home().join("Klaybou.exe"));
    std::fs::create_dir_all(to.parent().ok_or("dossier")?).map_err(|e| e.to_string())?;
    for pid in others(&to) { close(pid); }
    if !same(&to, &running()) {
        let mut tries = 0;
        while let Err(e) = std::fs::copy(running(), &to) { tries += 1; if tries == 10 { return Err(e.to_string()); } std::thread::sleep(std::time::Duration::from_millis(200)); }
    }
    point(&to).map_err(|e| e.message())?;
    std::process::Command::new(&to).spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn uninstall(mic: bool) {
    if win::aside() { return; }
    if mic { crate::audio::release_mics(); }
    crate::gate::remove();
    let _ = std::fs::remove_file(shortcut());
    let data = local().join("Klaybou");
    for file in ["codex-hook.exe", "codex.dat", "codex.dat.tmp", "settings.txt", "settings.bak", "settings.txt.new", "overlay.log", "overlay.old.log", "sessions.dat", "sessions.dat.tmp", "carnet.json", "limites.json"] { let _ = std::fs::remove_file(data.join(file)); }
    let _ = std::fs::remove_dir(&data);
    if !same(&home().join("Klaybou.exe"), &running()) { return; }
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new(win::system().join("cmd.exe")).raw_arg(format!("/c {} -n 3 127.0.0.1 >nul & del \"{}\" & rmdir \"{}\"", win::system().join("ping.exe").display(), running().display(), home().display())).creation_flags(crate::gate::HIDDEN).current_dir(win::windows_folder()).spawn();
}

use crate::win;
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::Mutex;
use windows::core::{Interface, Result, HSTRING};
use windows::Win32::Foundation::{CloseHandle, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, IShellItem, IShellLinkW, SHCreateItemFromParsingName, ShellLink, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};
use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, PostMessageW, WM_CLOSE};

fn local() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()) }
pub fn usual() -> PathBuf { local().join("Programs").join("Klaybou") }
fn chosen() -> Option<PathBuf> { Some(PathBuf::from(crate::settings::Settings::load().raw("installed"))).filter(|p| p.is_absolute()) }
fn home() -> PathBuf { chosen().unwrap_or_else(usual) }
fn programs() -> PathBuf { PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Start Menu\Programs") }
fn shortcut() -> PathBuf { programs().join(r"Startup\Klaybou.lnk") }
fn entry() -> PathBuf { programs().join("Klaybou.lnk") }
fn running() -> PathBuf { std::env::current_exe().unwrap_or_default() }

fn same(a: &Path, b: &Path) -> bool { let plain = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.into()).to_string_lossy().trim_start_matches(r"\\?\").to_lowercase(); plain(a) == plain(b) }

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

fn point(from: &Path, to: &Path) -> Result<()> {
    unsafe {
        let link = link()?;
        link.SetPath(&HSTRING::from(to))?;
        link.SetWorkingDirectory(&HSTRING::from(to.parent().unwrap_or(to)))?;
        link.cast::<IPersistFile>()?.Save(&HSTRING::from(from), true)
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
        if wanted { let _ = point(&shortcut(), &running()); } else { let _ = std::fs::remove_file(shortcut()); }
    });
}

fn program() -> PathBuf { chosen().map(|c| c.join("Klaybou.exe")).or_else(target).unwrap_or_else(|| usual().join("Klaybou.exe")) }

pub fn fits(place: &Path) -> bool {
    let local = matches!(place.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)));
    let Some(text) = place.to_str().filter(|t| local && place.is_absolute() && !t.contains('%') && t.len() < 200) else { return false };
    let Some(there) = Path::new(text).ancestors().find(|a| a.is_dir()) else { return false };
    let probe = there.join(format!("klaybou-{}.tmp", std::process::id()));
    let written = std::fs::OpenOptions::new().write(true).create_new(true).open(&probe).is_ok();
    if written { let _ = std::fs::remove_file(probe); }
    written
}

pub fn choose(owner: win::Handle, title: &str, from: &Path) -> Option<PathBuf> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let picker: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        picker.SetOptions(picker.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST).ok()?;
        let _ = picker.SetTitle(&HSTRING::from(title));
        if let Some(start) = from.ancestors().skip(1).find(|a| a.is_dir()) { if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(start), None) { let _ = picker.SetFolder(&item); } }
        picker.Show(win::raw(owner)).ok()?;
        let name = picker.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let place = PathBuf::from(name.to_string().ok()?);
        CoTaskMemFree(Some(name.0 as *const _));
        Some(if place.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Klaybou")) { place } else { place.join("Klaybou") })
    }
}

pub fn has_older_copy() -> bool { let t = program(); !same(&t, &running()) && t.exists() }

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
    let to = program();
    for pid in others(&to) { close(pid); }
    lay(&to)?;
    std::process::Command::new(&to).spawn().map(|child| { let _ = unsafe { AllowSetForegroundWindow(child.id()) }; }).map_err(|e| e.to_string())
}

fn lay(to: &Path) -> std::result::Result<(), String> {
    std::fs::create_dir_all(to.parent().ok_or("dossier")?).map_err(|e| e.to_string())?;
    if !same(to, &running()) {
        let mut tries = 0;
        while let Err(e) = std::fs::copy(running(), to) { tries += 1; if tries == 10 { return Err(e.to_string()); } std::thread::sleep(std::time::Duration::from_millis(200)); }
    }
    if let Some(folder) = shortcut().parent() { let _ = std::fs::create_dir_all(folder); }
    point(&shortcut(), to).map_err(|e| e.message())?;
    let _ = point(&entry(), to);
    Ok(())
}

fn own_folder() -> Option<PathBuf> {
    let there = running().parent()?.to_path_buf();
    let named = there.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Klaybou"));
    (same(&home().join("Klaybou.exe"), &running()) || named && starts_with_windows()).then_some(there)
}

pub fn uninstall(mic: bool) {
    if win::aside() { return; }
    if mic { crate::audio::release_mics(); }
    crate::gate::remove();
    let place = own_folder();
    crate::ext::leave();
    for link in [shortcut(), entry()] { let _ = std::fs::remove_file(link); }
    let data = local().join("Klaybou");
    for file in ["codex-hook.exe", "codex.dat", "codex.dat.tmp", "settings.txt", "settings.bak", "settings.txt.new", "overlay.log", "overlay.old.log", "sessions.dat", "sessions.dat.tmp", "carnet.json", "carnet.json.new", "limites.json", "limites.json.new"] { let _ = std::fs::remove_file(data.join(file)); }
    let _ = std::fs::remove_dir(&data);
    let Some(place) = place else { return };
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new(win::system().join("cmd.exe")).raw_arg(format!("/c {} -n 3 127.0.0.1 >nul & del \"{}\" & rmdir \"{}\"", win::system().join("ping.exe").display(), running().display(), place.display())).creation_flags(crate::gate::HIDDEN).current_dir(win::windows_folder()).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use std::time::Duration;

    const NAME: &str = "windows_setup_round_trip";

    fn stage(program: &Path, stage: &str, base: &Path) -> bool {
        Command::new(program).args(["round_trip", "--nocapture"]).env("KLAYBOU_POSE", stage).env("KLAYBOU_BASE", base).env("LOCALAPPDATA", base.join("local")).env("APPDATA", base.join("roaming")).env("USERPROFILE", base).env_remove("CODEX_HOME").status().is_ok_and(|s| s.success())
    }

    #[test]
    fn round_trip() {
        let base = std::env::var_os("KLAYBOU_BASE").map(PathBuf::from);
        match (std::env::var("KLAYBOU_POSE").as_deref(), base) {
            (Ok("pose"), Some(base)) => {
                let _com = crate::uia::Com::start();
                let place = base.join(r"Mes jeux é\Klaybou");
                assert!(fits(&place) && !place.exists());
                crate::settings::Settings::load().with(&[("name", "Klaybou".into()), ("launch", "Claude".into()), ("installed", place.display().to_string())]).save();
                lay(&program()).unwrap();
                assert!(place.join("Klaybou.exe").is_file() && entry().is_file() && target().is_some_and(|t| same(&t, &place.join("Klaybou.exe"))));
                assert!(has_older_copy() && !is_installed());
                assert!(stage(&place.join("Klaybou.exe"), "retire", &base));
            }
            (Ok("retire"), Some(_)) => {
                let _com = crate::uia::Com::start();
                assert!(is_installed() && starts_with_windows());
                uninstall(false);
                assert!(!shortcut().exists() && !entry().exists() && !crate::settings::Settings::saved());
            }
            _ => {
                let base = std::env::temp_dir().join(format!("{NAME}-{}", std::process::id()));
                std::fs::create_dir_all(base.join("local")).unwrap();
                std::fs::write(base.join("à garder.txt"), "x").unwrap();
                let done = stage(&running(), "pose", &base);
                let place = base.join(r"Mes jeux é\Klaybou");
                let gone = (0..40).any(|_| { std::thread::sleep(Duration::from_millis(250)); !place.exists() });
                let kept = base.join("à garder.txt").is_file() && place.parent().is_some_and(Path::is_dir);
                let _ = std::fs::remove_dir_all(&base);
                assert!(done && gone && kept, "{done} {gone} {kept}");
            }
        }
    }

    #[test]
    fn refuses_unusable_folders() {
        let good = std::env::temp_dir().join("nouveau").join("Klaybou");
        assert!(fits(&good) && !good.exists());
        for bad in ["", "Klaybou", r"\\serveur\partage\Klaybou", r"C:\%TEMP%\Klaybou", r"Q:\nulle part\Klaybou"] { assert!(!fits(Path::new(bad)), "{bad}"); }
    }
}

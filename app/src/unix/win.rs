use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub type Handle = isize;

#[cfg(target_os = "linux")]
const FOLDERS: [&str; 4] = ["/usr/bin", "/bin", "/usr/local/bin", "/run/current-system/sw/bin"];
#[cfg(not(target_os = "linux"))]
const FOLDERS: [&str; 2] = ["/usr/bin", "/bin"];

pub fn handle(w: crate::gfx::Window) -> Handle { w as Handle }
pub fn tested() -> bool { crate::option("--script").is_some() }
pub fn aside() -> bool { tested() || crate::option("--data").is_some() || crate::option("--home").is_some() }

pub fn tool(name: &str) -> Option<PathBuf> { FOLDERS.iter().map(|f| Path::new(f).join(name)).find(|p| p.is_file()) }

fn launch(mut order: Command) {
    if let Ok(mut run) = order.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() { std::thread::spawn(move || run.wait()); }
}

fn is_link(address: &str) -> bool { ["https://", "claude://", "codex://"].iter().any(|s| address.starts_with(s)) && !address.chars().any(|c| c.is_control() || c.is_whitespace()) }

fn is_page(place: &Path) -> bool { place.is_file() && place.extension().is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm")) }

pub fn browse(address: &str) {
    let place = Path::new(address);
    let folder = place.is_absolute() && place.is_dir();
    if tested() || !folder && !is_link(address) && !(place.is_absolute() && is_page(place)) { return; }
    show(address, folder);
}

#[cfg(target_os = "macos")]
fn show(address: &str, folder: bool) {
    let mut order = Command::new("/usr/bin/open");
    if folder { order.args(["-a", "Finder"]); }
    order.arg(address);
    launch(order);
}

#[cfg(not(target_os = "macos"))]
fn show(address: &str, _folder: bool) {
    let Some(program) = tool("xdg-open") else { return };
    let mut order = Command::new(program);
    order.arg(address);
    launch(order);
}

#[cfg(target_os = "macos")]
pub fn reveal(file: &str) {
    if tested() || !Path::new(file).is_absolute() { return; }
    let mut order = Command::new("/usr/bin/open");
    order.args(["-R", file]);
    launch(order);
}

#[cfg(not(target_os = "macos"))]
pub fn reveal(file: &str) {
    let place = PathBuf::from(file);
    if tested() || !place.is_absolute() { return; }
    std::thread::spawn(move || if point_at(&place).is_err() { if let Some(folder) = place.parent().and_then(Path::to_str) { browse(folder); } });
}

#[cfg(target_os = "linux")]
fn point_at(place: &Path) -> zbus::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let address: String = place.as_os_str().as_bytes().iter().map(|b| if b.is_ascii_alphanumeric() || b"/-_.~".contains(b) { (*b as char).to_string() } else { format!("%{b:02X}") }).collect();
    let line = zbus::blocking::connection::Builder::session()?.method_timeout(std::time::Duration::from_secs(5)).build()?;
    line.call_method(Some("org.freedesktop.FileManager1"), "/org/freedesktop/FileManager1", Some("org.freedesktop.FileManager1"), "ShowItems", &(vec![format!("file://{address}")], ""))?;
    Ok(())
}

pub fn system() -> PathBuf { PathBuf::from("/") }
pub fn pids(name: &str) -> HashSet<u32> { crate::programs::Programs::now().ids(name) }
pub fn has_window(process: &str) -> bool { !pids(process).is_empty() }
pub fn front() -> Handle { 0 }
pub fn owner(_h: Handle) -> u32 { 0 }
pub fn exists(h: Handle) -> bool { h != 0 }
pub fn title(_h: Handle) -> String { String::new() }
pub fn activate(_h: Handle) {}

#[cfg(target_os = "linux")]
pub fn idle() -> u128 {
    use std::sync::OnceLock;
    use x11rb::connection::Connection;
    use x11rb::protocol::screensaver::ConnectionExt;
    static LINE: OnceLock<Option<(x11rb::rust_connection::RustConnection, u32)>> = OnceLock::new();
    let line = LINE.get_or_init(|| { let (line, screen) = x11rb::connect(None).ok()?; let root = line.setup().roots.get(screen)?.root; Some((line, root)) });
    let still = line.as_ref().and_then(|(line, root)| line.screensaver_query_info(*root).ok()?.reply().ok());
    still.map_or(0, |s| s.ms_since_user_input as u128)
}

#[cfg(target_os = "macos")]
pub fn idle() -> u128 {
    use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
    (CGEventSource::seconds_since_last_event_type(CGEventSourceStateID::CombinedSessionState, CGEventType(u32::MAX)).max(0.0) * 1000.0) as u128
}

#[cfg(target_os = "macos")]
pub fn let_focus(h: Handle, allowed: bool) { crate::desk::let_focus(h as crate::gfx::Window, allowed); }

#[cfg(not(target_os = "macos"))]
pub fn let_focus(h: Handle, allowed: bool) { if !allowed { crate::desk::unfocus(h as crate::gfx::Window); } }

pub fn restore_any() {}
pub fn rescue(_window: Handle) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_only_known_addresses() {
        assert!(is_link("https://github.com/PerzivalFr/Klaybou") && is_link("claude://code/session_1") && is_link("codex://threads/1"));
        assert!(!is_link("http://example.com/") && !is_link("file:///etc/passwd") && !is_link("--help") && !is_link("https://a b") && !is_link("smb://a/b"));
    }

    #[test]
    fn starts_programs_by_their_full_path() {
        let bare = ["Command::new", "(\""].concat();
        for folder in ["unix", "linux", "mac", "soft"] {
            for file in std::fs::read_dir(format!("{}/src/{folder}", env!("CARGO_MANIFEST_DIR"))).unwrap().flatten() {
                let text = std::fs::read_to_string(file.path()).unwrap();
                assert!(text.split(&bare).skip(1).all(|rest| rest.starts_with('/')), "{:?}", file.path());
            }
        }
    }
}

use crate::settings::{folder, user};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const OWN: [&str; 14] = ["klaybou.lock", "settings.txt", "settings.bak", "settings.txt.new", "overlay.log", "overlay.old.log", "sessions.dat", "sessions.dat.tmp", "codex.dat", "codex.dat.tmp", "carnet.json", "limites.json", "limites.json.new", "running"];

fn running() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    let text = program.to_str()?;
    Some(PathBuf::from(text.strip_suffix(" (deleted)").unwrap_or(text)))
}

#[cfg(target_os = "macos")]
fn startup() -> PathBuf { user().join("Library/LaunchAgents/io.github.klaybou.plist") }

#[cfg(not(target_os = "macos"))]
fn startup() -> PathBuf { crate::settings::settled("XDG_CONFIG_HOME", ".config").join("autostart/klaybou.desktop") }

#[cfg(any(target_os = "macos", test))]
fn agent(program: &str) -> String {
    let program = program.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;");
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>io.github.klaybou</string>
  <key>ProgramArguments</key><array><string>{program}</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#)
}

#[cfg(any(not(target_os = "macos"), test))]
fn desktop(program: &str) -> String {
    let program = program.replace('\\', "\\\\").replace('"', "\\\"").replace('`', "\\`").replace('$', "\\$").replace('%', "%%");
    format!("[Desktop Entry]\nType=Application\nName=Klaybou\nExec=\"{program}\"\nTerminal=false\n")
}

#[cfg(target_os = "macos")]
fn order(program: &str) -> Option<String> { (!program.contains("/AppTranslocation/")).then(|| agent(program)) }

#[cfg(not(target_os = "macos"))]
fn order(program: &str) -> Option<String> { Some(desktop(program)) }

pub fn starts_with_windows() -> bool { startup().is_file() }

fn follow(wanted: bool) -> std::io::Result<()> {
    let place = startup();
    if !wanted { return if place.exists() { std::fs::remove_file(place) } else { Ok(()) }; }
    let Some(text) = running().and_then(|p| order(p.to_str()?)) else { return Ok(()) };
    if std::fs::read_to_string(&place).is_ok_and(|t| t == text) { return Ok(()); }
    if let Some(folder) = place.parent() { std::fs::create_dir_all(folder)?; }
    std::fs::write(place, text)
}

pub fn follow_launch(launch: String) {
    static ONE: Mutex<()> = Mutex::new(());
    if crate::win::aside() { return; }
    std::thread::spawn(move || { let _one = ONE.lock(); let _ = follow(!launch.is_empty() && launch != "Never"); });
}

pub fn usual() -> PathBuf { PathBuf::new() }
pub fn fits(_place: &Path) -> bool { false }
pub fn choose(_owner: crate::win::Handle, _title: &str, _from: &Path) -> Option<PathBuf> { None }
pub fn has_older_copy() -> bool { false }
pub fn is_installed() -> bool { true }
pub fn install() -> std::result::Result<(), String> { Ok(()) }

fn remove(files: impl IntoIterator<Item = PathBuf>) { for file in files { let _ = std::fs::remove_file(file); } }

#[cfg(target_os = "macos")]
fn remove_program(program: &Path) {
    let app = program.ancestors().nth(3).filter(|a| a.file_name().is_some_and(|n| n == "Klaybou.app") && program.ends_with("Contents/MacOS/Klaybou"));
    if let Some(app) = app { crate::clip::trash(app); }
}

#[cfg(not(target_os = "macos"))]
fn remove_program(program: &Path) {
    if program != user().join(".local/bin/klaybou") { return; }
    let share = crate::settings::settled("XDG_DATA_HOME", ".local/share");
    remove([program.into(), share.join("applications/klaybou.desktop"), share.join("icons/hicolor/256x256/apps/klaybou.png")]);
}

pub fn uninstall(_mic: bool) {
    if crate::win::aside() { return; }
    crate::gate::remove();
    crate::ext::leave();
    let data = folder();
    remove([startup(), data.join(crate::audio::CHIME)]);
    remove(OWN.map(|f| data.join(f)));
    let _ = std::fs::remove_dir(&data);
    if let Some(program) = running() { remove_program(&program); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_same_files_as_before() {
        assert_eq!(desktop(r#"/home/a b/`$x`/100%/"q"\k"#), "[Desktop Entry]\nType=Application\nName=Klaybou\nExec=\"/home/a b/\\`\\$x\\`/100%%/\\\"q\\\"\\\\k\"\nTerminal=false\n");
        assert!(agent("/Users/a&b/<'\">/Klaybou").contains("<array><string>/Users/a&amp;b/&lt;&apos;&quot;&gt;/Klaybou</string></array>"));
    }
}

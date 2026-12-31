use crate::settings::folder;
use crate::win;
use serde_json::Value;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const LATEST: &str = "https://api.github.com/repos/PerzivalFr/Klaybou/releases/latest";
const FILES: &str = "https://github.com/PerzivalFr/Klaybou/releases/download/";
const HEAVIEST: u64 = 300 << 20;
const STOPPED: &str = "Le téléchargement s'est arrêté.";
const WRONG: &str = "Le fichier reçu n'est pas le bon.";
const STUCK: &str = "Klaybou n'arrive pas à se remplacer. Télécharge la version sur GitHub.";
const LAME: &str = "La nouvelle version ne démarre pas sur ce PC. L'ancienne est gardée.";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Check { None, Asking, UpToDate, Failed }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Rest, Coming(u32), Trying, Ready, Missed(&'static str) }

#[derive(Clone, PartialEq, Debug)]
struct Parcel { version: String, address: String, weight: u64, seal: String }

struct Known { latest: String, parcel: Option<Parcel>, next: f64, check: Check, phase: Phase }

static KNOWN: Mutex<Known> = Mutex::new(Known { latest: String::new(), parcel: None, next: 0.0, check: Check::None, phase: Phase::Rest });
static ASKED: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);

fn parts(v: &str) -> Vec<u32> { v.split('.').map(|p| p.parse().unwrap_or(0)).collect() }

pub fn is_newer(found: &str, than: &str) -> bool { !found.is_empty() && parts(found) > parts(than) }

pub fn check() -> Check { KNOWN.lock().unwrap().check }

pub fn phase() -> Phase { KNOWN.lock().unwrap().phase }

pub fn weight() -> Option<u64> { KNOWN.lock().unwrap().parcel.as_ref().map(|p| p.weight) }

fn turn(phase: Phase) { KNOWN.lock().unwrap().phase = phase; }

pub fn newer(wanted: bool) -> String { let k = KNOWN.lock().unwrap(); if (wanted || ASKED.load(Ordering::SeqCst)) && is_newer(&k.latest, CURRENT) { k.latest.clone() } else { String::new() } }

fn silent() -> bool { win::tested() && crate::option("--annonce").is_none() }

pub fn look() { let due = crate::sessions::now() >= KNOWN.lock().unwrap().next; if due && !silent() { KNOWN.lock().unwrap().next = crate::sessions::now() + 3600.0; fetch(); } }

pub fn ask(ring: impl Fn() + Send + 'static) {
    if check() == Check::Asking || silent() { return; }
    ASKED.store(true, Ordering::SeqCst);
    KNOWN.lock().unwrap().check = Check::Asking;
    std::thread::spawn(move || {
        let found = fetch();
        let mut k = KNOWN.lock().unwrap();
        k.check = if !found { Check::Failed } else if is_newer(&k.latest, CURRENT) { Check::None } else { Check::UpToDate };
        drop(k);
        ring();
    });
}

pub fn settle() { let mut k = KNOWN.lock().unwrap(); if k.check != Check::Asking { k.check = Check::None; } }

pub fn open() { win::browse("https://github.com/PerzivalFr/Klaybou/releases/latest"); }

fn trusted(address: &str) -> bool { address.starts_with(FILES) || win::tested() && address.starts_with("http://127.0.0.1:") }

fn read(body: &[u8]) -> Option<(String, Option<Parcel>)> {
    let about: Value = serde_json::from_slice(body).ok()?;
    let version = about["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if !(2..=4).contains(&version.split('.').count()) || !version.split('.').all(|p| !p.is_empty() && p.len() < 9 && p.bytes().all(|b| b.is_ascii_digit())) { return None; }
    let parcel = about["assets"].as_array().into_iter().flatten().find(|a| a["name"] == "Klaybou.exe").and_then(|a| {
        let seal = a["digest"].as_str()?.strip_prefix("sha256:")?.to_lowercase();
        let (address, weight) = (a["browser_download_url"].as_str()?.to_string(), a["size"].as_u64()?);
        (seal.len() == 64 && trusted(&address) && (1 << 20..HEAVIEST).contains(&weight)).then(|| Parcel { version: version.clone(), address, weight, seal })
    });
    Some((version, parcel))
}

fn fetch() -> bool {
    let place = if win::tested() { crate::option("--annonce") } else { None }.unwrap_or_else(|| LATEST.into());
    let Some((version, parcel)) = crate::web::get(&place, 1 << 20, |_| true).and_then(|b| read(&b)) else { return false };
    let mut k = KNOWN.lock().unwrap();
    (k.latest, k.parcel) = (version, parcel);
    k.next = crate::sessions::now() + 86400.0;
    true
}

pub fn begin(ring: impl Fn() + Send + 'static) {
    if matches!(phase(), Phase::Coming(_)) { STOP.store(true, Ordering::SeqCst); return; }
    if matches!(phase(), Phase::Trying | Phase::Ready) { return; }
    let Some(parcel) = KNOWN.lock().unwrap().parcel.clone().filter(|p| is_newer(&p.version, CURRENT)) else { open(); return };
    STOP.store(false, Ordering::SeqCst);
    turn(Phase::Coming(0));
    std::thread::spawn(move || {
        let done = receive(&parcel, &ring);
        turn(match done { Ok(()) => Phase::Ready, Err("") => Phase::Rest, Err(why) => Phase::Missed(why) });
        ring();
    });
}

fn draft() -> PathBuf { folder().join("arrivees").join("Klaybou-nouveau.exe") }

fn receive(parcel: &Parcel, ring: &impl Fn()) -> Result<(), &'static str> {
    let mut last = 0;
    let body = crate::web::get(&parcel.address, parcel.weight as usize, |got| {
        let now = (got as u64 * 100 / parcel.weight) as u32;
        if now > last { last = now; turn(Phase::Coming(now.min(99))); ring(); }
        !STOP.load(Ordering::SeqCst)
    });
    let Some(body) = body else { return Err(if STOP.load(Ordering::SeqCst) { "" } else { STOPPED }) };
    if body.len() as u64 != parcel.weight || crate::ext::seal(&body) != parcel.seal || !body.starts_with(b"MZ") { return Err(WRONG); }
    turn(Phase::Trying);
    ring();
    let fresh = draft();
    std::fs::create_dir_all(fresh.parent().unwrap()).and_then(|_| std::fs::write(&fresh, &body)).map_err(|_| STUCK)?;
    drop(body);
    if starts(&fresh).as_deref() == Some(parcel.version.as_str()) { return Ok(()); }
    let _ = std::fs::remove_file(&fresh);
    Err(LAME)
}

fn starts(program: &Path) -> Option<String> {
    let mut run = Command::new(program).args(["--check", "version"]).creation_flags(crate::gate::HIDDEN).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let since = Instant::now();
    while run.try_wait().ok()?.is_none() {
        if since.elapsed() > Duration::from_secs(20) { let _ = run.kill(); let _ = run.wait(); return None; }
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut said = String::new();
    std::io::Read::read_to_string(&mut run.stdout.take()?, &mut said).ok()?;
    Some(said.trim().to_string())
}

fn beside(program: &Path) -> PathBuf { program.with_extension("exe.avant") }

fn swap(program: &Path, fresh: &Path) -> std::io::Result<()> {
    let old = beside(program);
    let near = program.with_extension("exe.nouveau");
    std::fs::copy(fresh, &near)?;
    if old.exists() { std::fs::remove_file(&old)?; }
    if let Err(e) = std::fs::rename(program, &old) { let _ = std::fs::remove_file(&near); return Err(e); }
    if let Err(e) = std::fs::rename(&near, program) { let _ = std::fs::rename(&old, program); let _ = std::fs::remove_file(&near); return Err(e); }
    let _ = std::fs::remove_file(fresh);
    Ok(())
}

pub fn put_in_place() -> bool {
    let done = std::env::current_exe().is_ok_and(|program| swap(&program, &draft()).is_ok());
    turn(if done { Phase::Rest } else { Phase::Missed(STUCK) });
    done
}

pub fn restart() { if let Ok(program) = std::env::current_exe() { let _ = Command::new(program).args(std::env::args().skip(1)).spawn(); } }

pub fn tidy() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(30));
        if let Ok(program) = std::env::current_exe() { let _ = std::fs::remove_file(beside(&program)); }
        if matches!(phase(), Phase::Rest) { let _ = std::fs::remove_file(draft()); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn announce(version: &str, address: &str, digest: &str) -> Vec<u8> { format!(r#"{{"tag_name":"{version}","assets":[{{"name":"Klaybou-linux-x64.tar.gz","size":5}},{{"name":"Klaybou.exe","size":90000000,"digest":"{digest}","browser_download_url":"{address}"}}]}}"#).into_bytes() }

    #[test]
    fn trusts_only_our_own_sealed_files() {
        let seal = format!("sha256:{}", "a".repeat(64));
        let good = format!("{FILES}2.1.0/Klaybou.exe");
        let (version, parcel) = read(&announce("v2.1.0", &good, &seal)).unwrap();
        assert_eq!((version.as_str(), parcel.unwrap().weight), ("2.1.0", 90000000));
        assert_eq!(read(&announce("2.1.0", "https://ailleurs.example/Klaybou.exe", &seal)).unwrap().1, None);
        assert_eq!(read(&announce("2.1.0", "https://github.com/Autre/Klaybou/releases/download/2/Klaybou.exe", &seal)).unwrap().1, None);
        assert_eq!(read(&announce("2.1.0", &good, "")).unwrap().1, None);
        assert_eq!(read(&announce("extensions", &good, &seal)), None);
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("2.0.1", "2.0.0") && is_newer("2.10", "2.9.9") && !is_newer("2.0.0", "2.0.0") && !is_newer("1.4.4", "2.0.0") && !is_newer("", "2.0.0"));
    }

    #[test]
    fn swapping_keeps_the_old_program() {
        let hall = std::env::temp_dir().join(format!("klaybou-maj-{}", std::process::id()));
        std::fs::create_dir_all(&hall).unwrap();
        let (program, fresh) = (hall.join("Klaybou.exe"), hall.join("neuf.exe"));
        std::fs::write(&program, "vieux").unwrap();
        assert!(swap(&program, &fresh).is_err());
        assert_eq!(std::fs::read_to_string(&program).unwrap(), "vieux");
        std::fs::write(&fresh, "neuf").unwrap();
        swap(&program, &fresh).unwrap();
        assert_eq!((std::fs::read_to_string(&program).unwrap(), std::fs::read_to_string(beside(&program)).unwrap()), ("neuf".into(), "vieux".into()));
        std::fs::remove_dir_all(hall).unwrap();
    }
}

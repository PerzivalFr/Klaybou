use crate::feed::{decode, Shared};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use crate::desk::Quiet;
use std::path::{Path, PathBuf, MAIN_SEPARATOR, MAIN_SEPARATOR_STR};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub fn draw(item: Arc<Shared>, project: PathBuf, ring: impl Fn() + Send + 'static) {
    static ONE: Mutex<()> = Mutex::new(());
    std::thread::spawn(move || {
        let _one = ONE.lock().unwrap();
        let _com = crate::uia::Com::start();
        if shoot(&item, &project).is_some() { ring(); }
    });
}

#[cfg(windows)]
fn browser() -> Option<PathBuf> {
    let roots = ["ProgramFiles(x86)", "ProgramFiles"].map(|k| std::env::var(k).unwrap_or_default());
    [r"Microsoft\Edge\Application\msedge.exe", r"Google\Chrome\Application\chrome.exe"].iter().flat_map(|n| roots.iter().map(move |r| Path::new(r).join(n))).find(|p| p.exists())
}

#[cfg(target_os = "macos")]
fn browser() -> Option<PathBuf> { ["Google Chrome", "Microsoft Edge", "Chromium", "Brave Browser"].iter().map(|n| PathBuf::from(format!("/Applications/{n}.app/Contents/MacOS/{n}"))).find(|p| p.is_file()) }

#[cfg(all(unix, not(target_os = "macos")))]
fn browser() -> Option<PathBuf> { ["google-chrome-stable", "google-chrome", "chromium", "chromium-browser", "microsoft-edge-stable", "brave-browser"].iter().map(|n| Path::new("/usr/bin").join(n)).find(|p| p.is_file()) }

#[cfg(windows)]
fn private(folder: &Path) -> std::io::Result<()> { std::fs::create_dir_all(folder) }
#[cfg(unix)]
fn private(folder: &Path) -> std::io::Result<()> { std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(folder) }

fn token() -> String { use std::hash::{BuildHasher, Hasher}; (0..2).map(|_| format!("{:016x}", std::collections::hash_map::RandomState::new().build_hasher().finish())).collect() }

fn shoot(item: &Shared, project: &Path) -> Option<()> {
    let browser = browser()?;
    let folder = std::env::temp_dir().join(format!("Klaybou-{}", token()));
    let shot = folder.join("page.png");
    private(&folder).ok()?;
    let site = Site::open(item.path.as_ref()?, project)?;
    let started = Command::new(browser).humble().current_dir(&folder)
        .args(["--headless=new", "--disable-gpu", "--mute-audio", "--hide-scrollbars", "--no-first-run", "--disable-extensions", "--disable-background-networking", "--force-device-scale-factor=1", "--window-size=1280,800", "--virtual-time-budget=4000", "--timeout=8000", "--proxy-server=127.0.0.1:9"])
        .arg(format!("--proxy-bypass-list=<-loopback>;127.0.0.1:{}", site.port)).arg("--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1")
        .arg(format!("--user-data-dir={}", folder.join("profile").display())).arg(format!("--screenshot={}", shot.display())).arg(&site.address).spawn();
    if let Ok(mut process) = started {
        for _ in 0..120 { if !matches!(process.try_wait(), Ok(None)) { break; } std::thread::sleep(Duration::from_millis(100)); }
        let _ = process.kill();
        let _ = process.wait();
    }
    drop(site);
    let picture = std::fs::read(&shot).ok().and_then(|b| decode(&b));
    for _ in 0..20 { if std::fs::remove_dir_all(&folder).is_ok() || !folder.exists() { break; } std::thread::sleep(Duration::from_millis(250)); }
    item.draw(picture?);
    Some(())
}

struct Site { port: u16, address: String, closed: Arc<AtomicBool> }

fn folder(path: &Path) -> String { path.to_string_lossy().trim_end_matches(MAIN_SEPARATOR).to_string() + MAIN_SEPARATOR_STR }

fn within(path: &str, root: &str) -> bool { path.get(..root.len()).is_some_and(|p| if cfg!(windows) { p.eq_ignore_ascii_case(root) } else { p == root }) }

fn streams(path: &str) -> bool { cfg!(windows) && path.get(2..).is_some_and(|p| p.contains(':')) }

fn escape(part: &str) -> String { part.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }

fn unescape(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        if bytes[i] == b'%' { out.push(u8::from_str_radix(text.get(i + 1..i + 3)?, 16).ok()?); i += 3; } else { out.push(bytes[i]); i += 1; }
    }
    String::from_utf8(out).ok()
}

impl Site {
    fn open(page: &Path, project: &Path) -> Option<Site> {
        let whole = page.to_string_lossy().into_owned();
        let own = folder(project);
        let root = if own.len() > 1 && within(&whole, &own) { own } else { folder(page.parent()?) };
        let listener = TcpListener::bind("127.0.0.1:0").ok()?;
        let port = listener.local_addr().ok()?.port();
        let key = format!("/{}/", token());
        let address = format!("http://127.0.0.1:{port}{key}{}", whole[root.len()..].split(MAIN_SEPARATOR).map(escape).collect::<Vec<_>>().join("/"));
        let closed = Arc::new(AtomicBool::new(false));
        let over = closed.clone();
        std::thread::spawn(move || for client in listener.incoming().flatten() {
            if over.load(Ordering::SeqCst) { return; }
            let (root, key) = (root.clone(), key.clone());
            std::thread::spawn(move || serve(client, &root, &key));
        });
        Some(Site { port, address, closed })
    }
}

impl Drop for Site { fn drop(&mut self) { self.closed.store(true, Ordering::SeqCst); let _ = TcpStream::connect(("127.0.0.1", self.port)); } }

fn find(target: &str, root: &str, key: &str) -> Option<PathBuf> {
    let path = crate::feed::tidy(Path::new(&(root.to_string() + &unescape(target.split('?').next()?.strip_prefix(key)?)?.replace('/', MAIN_SEPARATOR_STR))));
    let whole = path.to_string_lossy();
    (within(&whole, root) && path.is_file() && !streams(&whole)).then_some(path.clone())
}

fn serve(mut client: TcpStream, root: &str, key: &str) {
    let _ = client.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = client.set_write_timeout(Some(Duration::from_secs(5)));
    let Ok(copy) = client.try_clone() else { return };
    let mut lines = BufReader::new(copy).lines();
    let Some(Ok(first)) = lines.next() else { return };
    while lines.next().is_some_and(|l| l.is_ok_and(|l| !l.is_empty())) {}
    let parts: Vec<&str> = first.split(' ').collect();
    let file = if parts.len() == 3 && parts[0] == "GET" { find(parts[1], root, key) } else { None };
    let kind = match file.as_ref().and_then(|f| f.extension()).map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("html" | "htm") => "text/html", Some("css") => "text/css", Some("js" | "mjs") => "text/javascript", Some("json") => "application/json", Some("svg") => "image/svg+xml", Some("png") => "image/png", Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif", Some("webp") => "image/webp", Some("avif") => "image/avif", Some("woff") => "font/woff", Some("woff2") => "font/woff2", Some("wasm") => "application/wasm", _ => "application/octet-stream",
    };
    let body = file.as_ref().and_then(|f| std::fs::read(f).ok());
    let status = if body.is_some() { "200 OK" } else { "404 Not Found" };
    let body = body.unwrap_or_default();
    let _ = write!(client, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Security-Policy: sandbox allow-scripts allow-same-origin\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    let _ = client.write_all(&body);
}

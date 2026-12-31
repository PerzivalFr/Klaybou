use crate::win::{tested, tool};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};

const HOPS: usize = 6;

struct Running(Child);

impl Drop for Running { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

enum Told { Body(Vec<u8>), Elsewhere(String) }

fn allowed(address: &str, tested: bool) -> bool {
    let (safe, rest) = match address.strip_prefix("https://") { Some(rest) => (true, rest), None => match address.strip_prefix("http://") { Some(rest) => (false, rest), None => return false } };
    let Some((host, _)) = rest.split_once('/') else { return false };
    let (name, port) = host.split_once(':').map_or((host, true), |(h, p)| (h, p.parse::<u16>().is_ok()));
    let plain = address.bytes().all(|b| b.is_ascii_graphic()) && !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    plain && port && (safe || name == "127.0.0.1" && tested)
}

fn curl(program: &Path, address: &str, most: usize) -> Command {
    let mut order = Command::new(program);
    let scheme = if address.starts_with("https://") { "=https" } else { "=http" };
    order.args(["--disable", "--silent", "--fail", "--globoff", "--location", "--max-redirs", "5", "--proto", scheme, "--proto-redir", "=https", "--tlsv1.2"])
        .args(["--connect-timeout", "8", "--speed-limit", "1", "--speed-time", "8", "--user-agent", "Klaybou", "--max-filesize", &most.to_string(), "--url", address]);
    order
}

fn wget(program: &Path, address: &str) -> Command {
    let mut order = Command::new(program);
    order.env("LC_ALL", "C").args(["--no-config", "--no-verbose", "--server-response", "--max-redirect=0", "--tries=1", "--timeout=8", "--no-hsts", "--user-agent=Klaybou", "--output-document=-", "--", address]);
    order
}

fn place(line: &str) -> Option<String> { let (key, value) = line.trim().split_once(':')?; key.eq_ignore_ascii_case("location").then(|| value.trim().to_string()) }

fn read(mut order: Command, most: usize, step: &mut impl FnMut(usize) -> bool) -> Option<Told> {
    let mut run = Running(order.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().ok()?);
    let (mut out, errors) = (run.0.stdout.take()?, run.0.stderr.take()?);
    let aside = std::thread::spawn(move || BufReader::new(errors).split(b'\n').map_while(|l| l.ok()).filter_map(|l| place(&String::from_utf8_lossy(&l))).last());
    let mut body = Vec::new();
    let mut part = vec![0u8; 1 << 16];
    loop {
        let got = out.read(&mut part).ok()?;
        if got == 0 { break; }
        body.extend_from_slice(&part[..got]);
        if body.len() > most || !step(body.len()) { return None; }
    }
    if run.0.wait().ok()?.success() { return Some(Told::Body(body)); }
    aside.join().ok()?.map(Told::Elsewhere)
}

pub fn get(address: &str, most: usize, mut step: impl FnMut(usize) -> bool) -> Option<Vec<u8>> {
    if !allowed(address, tested()) { return None; }
    if let Some(program) = tool("curl") { return match read(curl(&program, address, most), most, &mut step)? { Told::Body(body) => Some(body), Told::Elsewhere(_) => None }; }
    let program = tool("wget")?;
    let mut next = address.to_string();
    for _ in 0..HOPS {
        match read(wget(&program, &next), most, &mut step)? {
            Told::Body(body) => return Some(body),
            Told::Elsewhere(place) => { if !allowed(&place, false) { return None; } next = place; }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_unsafe_addresses() {
        assert!(allowed("https://github.com/PerzivalFr/Klaybou/releases/latest", false));
        assert!(allowed("https://release-assets.githubusercontent.com/a?b=c%20d&e=f", false));
        assert!(allowed("http://127.0.0.1:8000/a", true) && !allowed("http://127.0.0.1:8000/a", false));
        for bad in ["http://example.com/", "http://127.0.0.1.example.com/", "http://127.0.0.1:80@example.com/", "https://a@example.com/", "https://example.com", "https:///a", "file:///etc/passwd", "--output=/tmp/a", "https://example.com/a b", "ftp://example.com/"] { assert!(!allowed(bad, true), "{bad}"); }
    }

    #[test]
    fn finds_where_a_page_moved() {
        assert_eq!(place("  Location: https://github.com/a").as_deref(), Some("https://github.com/a"));
        assert_eq!(place("location: https://github.com/a\r").as_deref(), Some("https://github.com/a"));
        assert_eq!(place("  Content-Security-Policy: default-src"), None);
    }
}

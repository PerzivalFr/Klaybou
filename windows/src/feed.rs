use crate::ask::hides;
use crate::film::Film;
use crate::sessions::text;
use crate::tail::{transcript, Tail};
use crate::ui::Picture;
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use windows::core::Interface;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};

pub struct Shared { pub id: u64, pub title: String, pub path: Option<PathBuf>, pub code: Option<String>, pub film: Option<Arc<Film>>, picture: Mutex<Option<Arc<Picture>>> }

impl std::fmt::Debug for Shared { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}{}", self.id, self.picture.lock().unwrap().is_some()) } }

impl Shared {
    pub fn new(title: String, path: Option<PathBuf>, code: Option<String>, picture: Option<Picture>, film: Option<Arc<Film>>) -> Shared {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Shared { id: NEXT.fetch_add(1, Ordering::Relaxed), title, path, code, film, picture: Mutex::new(picture.map(Arc::new)) }
    }

    pub fn is_page(&self) -> bool { self.path.as_ref().and_then(|p| p.extension()).is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm")) }
    pub fn still(&self) -> Option<Arc<Picture>> { self.picture.lock().unwrap().clone() }
    pub fn shown(&self) -> Option<Arc<Picture>> { self.film.as_ref().and_then(|f| f.now()).or_else(|| self.still()) }
    pub fn draw(&self, picture: Picture) { *self.picture.lock().unwrap() = Some(Arc::new(picture)); }
}

pub fn factory() -> windows::core::Result<IWICImagingFactory> { unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) } }

pub fn opened(wic: &IWICImagingFactory, bytes: &[u8]) -> windows::core::Result<IWICBitmapDecoder> {
    unsafe {
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
    }
}

pub fn pixels(wic: &IWICImagingFactory, source: &IWICBitmapSource, most: u32) -> windows::core::Result<Picture> {
    unsafe {
        let (mut w, mut h) = (0, 0);
        source.GetSize(&mut w, &mut h)?;
        let mut source = source.clone();
        if w > most {
            let (nw, nh) = (most, ((h as u64 * most as u64) / w as u64).max(1) as u32);
            let scaler = wic.CreateBitmapScaler()?;
            scaler.Initialize(&source, nw, nh, WICBitmapInterpolationModeFant)?;
            source = scaler.cast()?;
            (w, h) = (nw, nh);
        }
        let plain = wic.CreateFormatConverter()?;
        plain.Initialize(&source, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        if w as u64 * h as u64 > 60_000_000 { return Err(windows::Win32::Foundation::E_OUTOFMEMORY.into()); }
        let mut all = vec![0u8; (w * h * 4) as usize];
        plain.CopyPixels(std::ptr::null(), w * 4, &mut all)?;
        Ok(Picture { pixels: all, w, h })
    }
}

pub fn decode(bytes: &[u8]) -> Option<Picture> { let wic = factory().ok()?; let frame = unsafe { opened(&wic, bytes).ok()?.GetFrame(0).ok()? }; pixels(&wic, &frame.cast().ok()?, 1600).ok() }

pub fn unbase(text: &str) -> Vec<u8> {
    let (mut out, mut held, mut bits) = (Vec::with_capacity(text.len() * 3 / 4), 0u32, 0);
    for b in text.bytes() {
        let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => continue };
        held = held << 6 | v as u32;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((held >> bits) as u8); held &= (1 << bits) - 1; }
    }
    out
}

pub struct Feed { pub session: String, tail: Tail, captures: HashSet<String> }

impl Feed {
    pub fn new(id: &str) -> Feed { Feed { session: id.into(), tail: Tail::new(transcript(id)), captures: HashSet::new() } }

    pub fn poll(&mut self, capture: &str, ring: &(impl Fn() + Send + Clone + 'static)) -> Vec<Arc<Shared>> {
        let mut found = Vec::new();
        for line in self.tail.fresh() {
            if !line.contains("\"type\":\"assistant\"") && !line.contains("\"type\":\"user\"") { continue; }
            if let Ok(entry) = serde_json::from_str::<Value>(&line) { self.read(&entry, capture, ring, &mut found); }
        }
        found
    }

    fn read(&mut self, entry: &Value, capture: &str, ring: &(impl Fn() + Send + Clone + 'static), found: &mut Vec<Arc<Shared>>) {
        let by_claude = text(entry, "type") == "assistant";
        for block in entry.get("message").and_then(|m| m.get("content")).and_then(Value::as_array).into_iter().flatten() {
            match text(block, "type") {
                "text" if by_claude => found.extend(codes(text(block, "text")).into_iter().map(|(title, code)| Arc::new(Shared::new(title, None, Some(code), None, None)))),
                "tool_use" if by_claude => self.tool(block, text(entry, "cwd"), ring, found),
                "tool_result" if self.captures.remove(text(block, "tool_use_id")) => for part in block.get("content").and_then(Value::as_array).into_iter().flatten().filter(|p| text(p, "type") == "image") {
                    let data = part.get("source").map(|s| text(s, "data")).unwrap_or("");
                    if let Some(p) = decode(&unbase(data)) { found.push(Arc::new(Shared::new(capture.into(), None, None, Some(p), None))); }
                },
                _ => {}
            }
        }
    }

    fn tool(&mut self, block: &Value, cwd: &str, ring: &(impl Fn() + Send + Clone + 'static), found: &mut Vec<Arc<Shared>>) {
        let name = text(block, "name");
        let Some(input) = block.get("input") else { return };
        if name.ends_with("screenshot") || text(input, "action") == "screenshot" { self.captures.insert(text(block, "id").into()); }
        if name != "SendUserFile" { return; }
        for file in input.get("files").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            let path = tidy(&Path::new(cwd).join(file));
            if path.to_string_lossy().starts_with(r"\\") || !path.is_file() { continue; }
            let kind = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            let picture = if ["png", "jpg", "jpeg", "gif", "bmp", "webp"].contains(&kind.as_str()) { std::fs::read(&path).ok().and_then(|b| decode(&b)) } else { None };
            let film = if picture.is_some() && kind == "gif" { Film::open(&path, ring.clone()) } else { None };
            let title = path.file_name().map(|n| n.to_string_lossy().chars().filter(|c| !hides(*c)).collect()).unwrap_or_default();
            let item = Arc::new(Shared::new(title, Some(path), None, picture, film));
            if item.is_page() { crate::preview::draw(item.clone(), cwd.into(), ring.clone()); }
            found.push(item);
        }
    }
}

pub fn tidy(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() { match part { Component::ParentDir => { out.pop(); } Component::CurDir => {} other => out.push(other) } }
    out
}

fn codes(text: &str) -> Vec<(String, String)> {
    let mut all = Vec::new();
    let mut open: Option<(String, String)> = None;
    for line in text.split_inclusive('\n') {
        let mark = line.trim_start_matches([' ', '\t']).strip_prefix("```");
        match (&mut open, mark) {
            (None, Some(rest)) if line.ends_with('\n') => {
                let title: String = rest.chars().take_while(|c| c.is_alphanumeric() || "_+#.-".contains(*c)).collect();
                open = Some((if title.is_empty() { "Code".into() } else { title }, String::new()));
            }
            (Some(_), Some(_)) => {
                let (title, code) = open.take().unwrap();
                let code = code.trim_end();
                if !code.is_empty() { all.push((title, if code.chars().count() > 20000 { code.chars().take(20000).collect::<String>() + "\n…" } else { code.into() })); }
            }
            (Some((_, code)), None) => code.push_str(line),
            _ => {}
        }
    }
    all
}

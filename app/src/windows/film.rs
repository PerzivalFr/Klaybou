use crate::image::{factory, opened, pixels};
use crate::sessions::now;
use crate::ui::Picture;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::Graphics::Imaging::{IWICBitmapFrameDecode, IWICMetadataQueryReader};

pub struct Film { latest: Mutex<Option<Arc<Picture>>>, version: AtomicU64, watched: AtomicU64 }

impl Film {
    pub fn open(path: &Path, ring: impl Fn() + Send + 'static) -> Option<Arc<Film>> {
        let bytes = std::fs::read(path).ok()?;
        if unsafe { opened(&factory().ok()?, &bytes).ok()?.GetFrameCount().ok()? } < 2 { return None; }
        let film = Arc::new(Film { latest: Mutex::new(None), version: AtomicU64::new(0), watched: AtomicU64::new(0) });
        let (seen, path) = (Arc::downgrade(&film), path.to_path_buf());
        std::thread::spawn(move || { let _com = crate::uia::Com::start(); let _ = roll(&seen, path, ring); });
        Some(film)
    }

    pub fn now(&self) -> Option<Arc<Picture>> { self.latest.lock().unwrap().clone() }
    pub fn version(&self) -> u64 { self.watched.store((now() * 1000.0) as u64, Ordering::Relaxed); self.version.load(Ordering::Relaxed) }
}

fn number(notes: &Option<IWICMetadataQueryReader>, name: &str) -> Option<u32> {
    let mut value = windows::core::PROPVARIANT::default();
    unsafe { notes.as_ref()?.GetMetadataByName(&windows::core::HSTRING::from(name), &mut value).ok()?; }
    u32::try_from(&value).ok().or_else(|| value.to_string().parse().ok())
}

fn roll(film: &Weak<Film>, path: PathBuf, ring: impl Fn()) -> Option<()> {
    let wic = factory().ok()?;
    let bytes = std::fs::read(path).ok()?;
    let decoder = opened(&wic, &bytes).ok()?;
    let (count, notes) = unsafe { (decoder.GetFrameCount().ok()?, decoder.GetMetadataQueryReader().ok()) };
    let frame = |i: u32| -> Option<(IWICBitmapFrameDecode, Picture)> { let f = unsafe { decoder.GetFrame(i).ok()? }; let p = pixels(&wic, &f.cast().ok()?, u32::MAX).ok()?; Some((f, p)) };
    let first = frame(0)?.1;
    let (wide, tall) = (number(&notes, "/logscrdesc/Width").unwrap_or(first.w), number(&notes, "/logscrdesc/Height").unwrap_or(first.h));
    if wide as u64 * tall as u64 > 20_000_000 { return None; }
    let mut canvas = vec![0u8; (wide * tall * 4) as usize];
    let (mut next, mut due) = (0, Instant::now());
    loop {
        let held = film.upgrade()?;
        if (now() * 1000.0) as u64 - held.watched.load(Ordering::Relaxed) > 600 { drop(held); std::thread::sleep(Duration::from_millis(200)); due = Instant::now(); continue; }
        if next == 0 { canvas.fill(0); }
        let (raw, part) = frame(next)?;
        next = (next + 1) % count;
        let notes = unsafe { raw.GetMetadataQueryReader().ok() };
        let (x, y) = (number(&notes, "/imgdesc/Left").unwrap_or(0).min(wide), number(&notes, "/imgdesc/Top").unwrap_or(0).min(tall));
        let (w, h) = (part.w.min(wide - x), part.h.min(tall - y));
        let disposal = number(&notes, "/grctlext/Disposal").unwrap_or(0);
        let saved = (disposal == 3).then(|| canvas.clone());
        for row in 0..h {
            for col in 0..w {
                let (from, to) = (((row * part.w + col) * 4) as usize, (((row + y) * wide + col + x) * 4) as usize);
                if part.pixels[from + 3] > 0 { canvas[to..to + 4].copy_from_slice(&part.pixels[from..from + 4]); }
            }
        }
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
        if due < Instant::now() - Duration::from_millis(200) { due = Instant::now(); }
        *held.latest.lock().unwrap() = Some(Arc::new(Picture { pixels: canvas.clone(), w: wide, h: tall }));
        held.version.fetch_add(1, Ordering::Relaxed);
        drop(held);
        ring();
        if disposal == 2 { for row in y..y + h { let at = ((row * wide + x) * 4) as usize; canvas[at..at + (w * 4) as usize].fill(0); } } else if let Some(s) = saved { canvas = s; }
        let delay = number(&notes, "/grctlext/Delay").unwrap_or(0) as u64 * 10;
        due += Duration::from_millis(if delay < 20 { 100 } else { delay });
    }
}

use crate::image::premultiplied;
use crate::sessions::now;
use crate::ui::Picture;
use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder, Frames, ImageDecoder};
use std::io::Cursor;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

const MOST_DOTS: u64 = 20_000_000;

pub struct Film { latest: Mutex<Option<Arc<Picture>>>, version: AtomicU64, watched: AtomicU64 }

impl Film {
    pub fn open(path: &Path, ring: impl Fn() + Send + 'static) -> Option<Arc<Film>> {
        let bytes = std::fs::read(path).ok()?;
        if frames(&bytes)?.take(2).filter(|f| f.is_ok()).count() < 2 { return None; }
        let film = Arc::new(Film { latest: Mutex::new(None), version: AtomicU64::new(0), watched: AtomicU64::new(0) });
        let seen = Arc::downgrade(&film);
        std::thread::Builder::new().spawn(move || { let _ = roll(&seen, &bytes, ring); }).ok()?;
        Some(film)
    }

    pub fn now(&self) -> Option<Arc<Picture>> { self.latest.lock().unwrap().clone() }
    pub fn version(&self) -> u64 { self.watched.store((now() * 1000.0) as u64, Ordering::Relaxed); self.version.load(Ordering::Relaxed) }
}

fn frames(bytes: &[u8]) -> Option<Frames<'_>> {
    let decoder = GifDecoder::new(Cursor::new(bytes)).ok()?;
    let (w, h) = decoder.dimensions();
    (w as u64 * h as u64 <= MOST_DOTS).then(|| decoder.into_frames())
}

fn roll(film: &Weak<Film>, bytes: &[u8], ring: impl Fn()) -> Option<()> {
    let mut due = Instant::now();
    loop {
        let mut shown = 0;
        for frame in frames(bytes)?.map_while(|f| f.ok()) {
            while asleep(&*film.upgrade()?) { std::thread::sleep(Duration::from_millis(200)); due = Instant::now(); }
            let (delay, one) = frame.delay().numer_denom_ms();
            let picture = premultiplied(frame.into_buffer())?;
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
            if due + Duration::from_millis(200) < Instant::now() { due = Instant::now(); }
            let held = film.upgrade()?;
            *held.latest.lock().unwrap() = Some(Arc::new(picture));
            held.version.fetch_add(1, Ordering::Relaxed);
            drop(held);
            ring();
            shown += 1;
            let delay = (delay / one.max(1)) as u64;
            due += Duration::from_millis(if delay < 20 { 100 } else { delay });
        }
        if shown == 0 { return None; }
    }
}

fn asleep(film: &Film) -> bool { ((now() * 1000.0) as u64).saturating_sub(film.watched.load(Ordering::Relaxed)) > 600 }

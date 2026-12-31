use crate::win;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const CHIME: &str = "sonnerie.wav";

pub fn mic_used(_process: &str) -> bool { false }
pub fn mics() -> Vec<(String, String)> { Vec::new() }
pub fn chosen(_mic: &str) -> Option<String> { None }

pub struct MicMeter;

impl MicMeter {
    pub fn new(_mic: &str) -> MicMeter { MicMeter }
    pub fn works(&self) -> bool { false }
}

pub struct AppSpeaker;

impl AppSpeaker {
    pub fn new(_process: &'static str) -> AppSpeaker { AppSpeaker }
    pub fn peak(&mut self) -> f32 { 0.0 }
}

pub fn routed(_process: &str) -> Vec<String> { Vec::new() }
pub fn route(_process: &str, _id: &str) -> bool { false }
pub fn release_mics() {}

fn wave() -> Vec<u8> {
    const RATE: u32 = 22050;
    let notes = [(0.0, 659.3), (0.16, 987.8), (0.62, 659.3), (0.78, 987.8)];
    let count = (RATE as f64 * 1.7) as u32;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + count * 2).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0]);
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend([2, 0, 16, 0]);
    out.extend(b"data");
    out.extend((count * 2).to_le_bytes());
    for i in 0..count {
        let t = i as f64 / RATE as f64;
        let level: f64 = notes.iter().map(|(at, pitch)| (t - at, pitch * std::f64::consts::TAU)).filter(|n| n.0 > 0.0).map(|(s, w)| (s * 90.0).min(1.0) * (-s * 6.5).exp() * ((w * s).sin() + 0.25 * (2.0 * w * s).sin())).sum();
        out.extend(((level * 5200.0) as i16).to_le_bytes());
    }
    out
}

fn chime() -> Option<PathBuf> {
    let (place, wave) = (crate::settings::folder().join(CHIME), wave());
    if std::fs::read(&place).is_ok_and(|kept| kept == wave) { return Some(place); }
    std::fs::write(&place, wave).ok().map(|_| place)
}

#[cfg(target_os = "macos")]
fn players() -> Vec<PathBuf> { win::tool("afplay").into_iter().collect() }

#[cfg(not(target_os = "macos"))]
fn players() -> Vec<PathBuf> { ["paplay", "pw-play", "aplay"].iter().filter_map(|p| win::tool(p)).collect() }

fn play(stop: &AtomicBool) {
    let Some(chime) = chime() else { return };
    for player in players() {
        let Ok(mut run) = Command::new(player).arg(&chime).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { continue };
        let since = Instant::now();
        loop {
            match run.try_wait() { Ok(Some(end)) if end.success() => return, Ok(None) => {} _ => break }
            if stop.load(Ordering::SeqCst) || since.elapsed() > Duration::from_secs(8) { let _ = run.kill(); let _ = run.wait(); return; }
            std::thread::sleep(Duration::from_millis(40));
        }
    }
}

#[derive(Default)]
pub struct Bell { rung: Option<Instant>, stop: Arc<AtomicBool> }

impl Bell {
    pub fn ring(&mut self) {
        if win::tested() || self.rung.is_some_and(|r| r.elapsed().as_secs() < 6) { return; }
        self.stop.store(true, Ordering::SeqCst);
        (self.rung, self.stop) = (Some(Instant::now()), Arc::default());
        let stop = self.stop.clone();
        std::thread::spawn(move || play(&stop));
    }

    pub fn hush(&mut self) { if self.rung.take().is_some() { self.stop.store(true, Ordering::SeqCst); } }
}

pub fn watch_music(wanted: impl Fn() -> bool + Send + 'static, tell: impl Fn(bool) + Send + 'static) {
    std::thread::spawn(move || {
        let mut before = false;
        loop {
            let now = wanted() && crate::music::playing();
            if now != before { before = now; tell(now); }
            std::thread::sleep(Duration::from_secs(2));
        }
    });
}

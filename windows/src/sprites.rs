use crate::gfx::Rect;
use crate::settings::{folder, Dye, Settings};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};

use crate::ui::Picture;

const CLAY_LIGHT: f64 = 0.62;
const MOST_BYTES: usize = 12 << 20;

struct Sheet {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
}

struct Cut {
    left: usize,
    top: usize,
    wide: usize,
    tall: usize,
    pixels: Vec<u8>,
}

pub struct Strip {
    pub side: usize,
    cuts: Vec<Cut>,
    bytes: usize,
}

impl Strip {
    pub fn len(&self) -> usize { self.cuts.len() }

    pub fn soles(&self) -> f32 { self.cuts.iter().map(|c| c.top + c.tall).max().unwrap_or(self.side) as f32 / self.side as f32 }

    fn of(sheet: &Sheet, side: usize, backwards: bool) -> Strip {
        let size = sheet.height;
        let side = side.min(size);
        let mut cuts: Vec<Cut> = (0..sheet.width / size).map(|i| {
            let mut frame = vec![0u8; size * size * 4];
            for y in 0..size {
                let from = (y * sheet.width + i * size) * 4;
                frame[y * size * 4..(y + 1) * size * 4].copy_from_slice(&sheet.pixels[from..from + size * 4]);
            }
            trim(&shrink(&frame, size, size, side, side), side)
        }).collect();
        if backwards { cuts.reverse(); }
        Strip { side, bytes: cuts.iter().map(|c| c.pixels.len()).sum(), cuts }
    }
}

fn trim(pixels: &[u8], side: usize) -> Cut {
    let (mut left, mut right, mut top, mut bottom) = (side, 0, side, 0);
    for y in 0..side {
        for x in 0..side {
            if pixels[(y * side + x) * 4 + 3] == 0 { continue; }
            left = left.min(x);
            right = right.max(x + 1);
            top = top.min(y);
            bottom = y + 1;
        }
    }
    if right == 0 { return Cut { left: 0, top: 0, wide: 0, tall: 0, pixels: Vec::new() }; }
    let (wide, tall) = (right - left, bottom - top);
    let mut kept = Vec::with_capacity(wide * tall * 4);
    for y in top..bottom { kept.extend_from_slice(&pixels[(y * side + left) * 4..(y * side + right) * 4]); }
    Cut { left, top, wide, tall, pixels: kept }
}

fn shares(from: f32, length: f32, count: usize, first: i32, last: i32) -> Vec<(usize, Vec<f32>)> {
    let step = count as f32 / length;
    (first..last).map(|i| {
        let a = ((i as f32 - from) * step).max(0.0);
        let b = ((i as f32 + 1.0 - from) * step).min(count as f32);
        if b <= a { return (0, Vec::new()); }
        let low = a.floor() as usize;
        let high = (b.ceil() as usize).min(count);
        (low, (low..high).map(|s| ((b.min(s as f32 + 1.0) - a.max(s as f32)) / step).max(0.0)).collect())
    }).collect()
}

pub fn shrink(pixels: &[u8], w: usize, h: usize, to_w: usize, to_h: usize) -> Vec<u8> {
    if w == to_w && h == to_h { return pixels.to_vec(); }
    let mut out = vec![0u8; to_w * to_h * 4];
    lay(pixels, w, h, 0.0, 0.0, to_w as f32, to_h as f32, &mut out, to_w, (0, 0, to_w as i32, to_h as i32));
    out
}

fn cubic(from: f32, step: f32, count: usize, first: i32, last: i32) -> Vec<Vec<(usize, f32)>> {
    (first..last).map(|i| {
        let at = (i as f32 + 0.5 - from) * step - 0.5;
        let low = at.floor();
        let t = at - low;
        let weights = [((2.0 - t) * t - 1.0) * t / 2.0, ((3.0 * t - 5.0) * t * t + 2.0) / 2.0, ((4.0 - 3.0 * t) * t + 1.0) * t / 2.0, (t - 1.0) * t * t / 2.0];
        weights.into_iter().enumerate().filter_map(|(k, w)| { let s = low as i32 - 1 + k as i32; (s >= 0 && s < count as i32).then_some((s as usize, w)) }).collect()
    }).collect()
}

#[allow(clippy::too_many_arguments)]
fn enlarge(pixels: &[u8], w: usize, h: usize, x: f32, y: f32, wide: f32, tall: f32, onto: &mut [u8], stride: usize, clip: (i32, i32, i32, i32)) {
    let edge = (wide / w as f32).ceil() as i32;
    let (x0, x1) = ((x.floor() as i32 - edge).max(clip.0), ((x + wide).ceil() as i32 + edge).min(clip.2));
    let (y0, y1) = ((y.floor() as i32 - edge).max(clip.1), ((y + tall).ceil() as i32 + edge).min(clip.3));
    if x0 >= x1 || y0 >= y1 { return; }
    let (across, down) = (cubic(x, w as f32 / wide, w, x0, x1), cubic(y, h as f32 / tall, h, y0, y1));
    let columns = (x1 - x0) as usize;
    let (first, last) = (down.iter().flatten().map(|d| d.0).min().unwrap_or(0), down.iter().flatten().map(|d| d.0 + 1).max().unwrap_or(0));
    let mut rows = vec![[0f32; 4]; columns * last.saturating_sub(first)];
    for (row, line) in rows.chunks_exact_mut(columns).enumerate() {
        let source = &pixels[(first + row) * w * 4..(first + row + 1) * w * 4];
        for (cell, taps) in line.iter_mut().zip(&across) { for (s, weight) in taps { for c in 0..4 { cell[c] += source[s * 4 + c] as f32 * weight; } } }
    }
    let mut line = vec![[0f32; 4]; columns];
    for (row, taps) in down.iter().enumerate() {
        line.fill([0.0; 4]);
        for (s, weight) in taps { for (cell, from) in line.iter_mut().zip(&rows[(s - first) * columns..]) { for c in 0..4 { cell[c] += from[c] * weight; } } }
        let start = ((y0 as usize + row) * stride + x0 as usize) * 4;
        for (cell, out) in line.iter().zip(onto[start..start + columns * 4].chunks_exact_mut(4)) {
            let alpha = cell[3].min(255.0);
            if alpha < 0.5 { continue; }
            let left = 1.0 - alpha / 255.0;
            for c in 0..4 { out[c] = (cell[c].clamp(0.0, alpha) + out[c] as f32 * left + 0.5).min(255.0) as u8; }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn place(pixels: &[u8], w: usize, h: usize, x: i32, y: i32, onto: &mut [u8], stride: usize, clip: (i32, i32, i32, i32)) {
    let (x0, x1) = (x.max(clip.0), (x + w as i32).min(clip.2));
    if x0 >= x1 { return; }
    for row in y.max(clip.1)..(y + h as i32).min(clip.3) {
        let from = ((row - y) as usize * w + (x0 - x) as usize) * 4;
        let start = (row as usize * stride + x0 as usize) * 4;
        let length = (x1 - x0) as usize * 4;
        for (out, p) in onto[start..start + length].chunks_exact_mut(4).zip(pixels[from..from + length].chunks_exact(4)) {
            match p[3] {
                0 => {}
                255 => out.copy_from_slice(p),
                alpha => { let left = 255 - alpha as u32; for c in 0..4 { out[c] = (p[c] as u32 + (out[c] as u32 * left + 127) / 255).min(255) as u8; } }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn lay(pixels: &[u8], w: usize, h: usize, x: f32, y: f32, wide: f32, tall: f32, onto: &mut [u8], stride: usize, clip: (i32, i32, i32, i32)) {
    let whole = |v: f32| (v - v.round()).abs() < 0.01;
    if whole(x) && whole(y) && (wide - w as f32).abs() < 0.01 && (tall - h as f32).abs() < 0.01 { return place(pixels, w, h, x.round() as i32, y.round() as i32, onto, stride, clip); }
    if w > 0 && h > 0 && wide > w as f32 * 1.02 { return enlarge(pixels, w, h, x, y, wide, tall, onto, stride, clip); }
    let (x0, x1) = ((x.floor() as i32).max(clip.0), ((x + wide).ceil() as i32).min(clip.2));
    let (y0, y1) = ((y.floor() as i32).max(clip.1), ((y + tall).ceil() as i32).min(clip.3));
    if x0 >= x1 || y0 >= y1 || w == 0 || h == 0 { return; }
    let (across, down) = (shares(x, wide, w, x0, x1), shares(y, tall, h, y0, y1));
    let columns = (x1 - x0) as usize;
    let mut line = vec![[0f32; 4]; columns];
    for (row, (first, weights)) in down.iter().enumerate() {
        line.fill([0.0; 4]);
        for (k, share) in weights.iter().enumerate() {
            let source = &pixels[(first + k) * w * 4..(first + k + 1) * w * 4];
            for (cell, (from, parts)) in line.iter_mut().zip(&across) {
                for (j, part) in parts.iter().enumerate() {
                    let p = &source[(from + j) * 4..(from + j) * 4 + 4];
                    if p[3] == 0 { continue; }
                    let weight = share * part;
                    for c in 0..4 { cell[c] += p[c] as f32 * weight; }
                }
            }
        }
        let start = ((y0 as usize + row) * stride + x0 as usize) * 4;
        for (cell, out) in line.iter().zip(onto[start..start + columns * 4].chunks_exact_mut(4)) {
            if cell[3] < 0.5 { continue; }
            let left = 1.0 - cell[3] / 255.0;
            for c in 0..4 { out[c] = (cell[c] + out[c] as f32 * left + 0.5).min(255.0) as u8; }
        }
    }
}

impl Strip {
    pub fn side(&self) -> f32 { self.side as f32 }

    pub fn draw(&self, index: usize, x: f32, y: f32, size: f32, onto: &mut [u8], stride: usize, clip: (i32, i32, i32, i32)) {
        let cut = &self.cuts[index % self.cuts.len()];
        let zoom = size / self.side as f32;
        lay(&cut.pixels, cut.wide, cut.tall, x + cut.left as f32 * zoom, y + cut.top as f32 * zoom, cut.wide as f32 * zoom, cut.tall as f32 * zoom, onto, stride, clip);
    }
}

fn decode(bytes: &[u8], mask: bool) -> Option<Sheet> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut raw = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut raw).ok()?;
    let (width, height) = (info.width as usize, info.height as usize);
    let step = info.color_type.samples();
    let pixels = if mask { raw[..width * height * step].chunks_exact(step).map(|p| p[0]).collect() } else {
        raw[..width * height * step].chunks_exact(step).flat_map(|p| {
            let (r, g, b, a) = match step { 1 => (p[0], p[0], p[0], 255), 2 => (p[0], p[0], p[0], p[1]), 3 => (p[0], p[1], p[2], 255), _ => (p[0], p[1], p[2], p[3]) };
            let by = |c: u8| ((c as u32 * a as u32 + 127) / 255) as u8;
            [by(b), by(g), by(r), a]
        }).collect()
    };
    Some(Sheet { pixels, width, height })
}

fn hue(degrees: f64) -> [f64; 3] {
    let (s, l) = (0.78, 0.60);
    let c = (1.0 - (2.0 * l - 1.0f64).abs()) * s;
    let x = c * (1.0 - ((degrees / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (degrees / 60.0) as i32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    [(r + m) * 255.0, (g + m) * 255.0, (b + m) * 255.0]
}

fn paint(sheet: &mut Sheet, clay: &[u8], dye: &Dye) {
    let hues: Option<Vec<[f64; 3]>> = (dye.id == "rainbow").then(|| (0..360).map(|h| hue(h as f64)).collect());
    let plain = [dye.rgb[0] as f64, dye.rgb[1] as f64, dye.rgb[2] as f64];
    let (width, size) = (sheet.width, sheet.height);
    for (i, p) in sheet.pixels.chunks_exact_mut(4).enumerate() {
        if clay[i] == 0 || p[3] == 0 { continue; }
        let color = hues.as_ref().map(|h| h[(330.0 * ((i % width % size) as f64 + 0.35 * (i / width) as f64) / size as f64) as usize % 360]).unwrap_or(plain);
        let (alpha, amount) = (p[3] as f64, clay[i] as f64 / 255.0);
        let light = (0.114 * p[0] as f64 + 0.587 * p[1] as f64 + 0.299 * p[2] as f64) / alpha / CLAY_LIGHT;
        let shine = ((light - 1.0) * 0.9).clamp(0.0, 1.0);
        let shade = light.min(1.0);
        for (c, target) in [(0, color[2]), (1, color[1]), (2, color[0])] {
            let painted = (target * shade * (1.0 - shine) + 255.0 * shine) * alpha / 255.0;
            p[c] = (p[c] as f64 + (painted - p[c] as f64) * amount) as u8;
        }
    }
}

fn cover(sheet: &mut Sheet, worn: &Sheet) {
    for (p, w) in sheet.pixels.chunks_exact_mut(4).zip(worn.pixels.chunks_exact(4)) {
        if w[3] == 0 { continue; }
        let left = 255 - w[3] as u32;
        for c in 0..4 { p[c] = (w[c] as u32 + p[c] as u32 * left / 255).min(255) as u8; }
    }
}

fn swap(sheet: &mut Sheet, robe: &Sheet) {
    for (p, r) in sheet.pixels.chunks_exact_mut(4).zip(robe.pixels.chunks_exact(4)) { if r[3] != 0 { p.copy_from_slice(r); } }
}

const PART: f32 = 0.60;
const SINK: f32 = 0.045;

pub fn around(hero: Rect) -> Rect {
    let side = hero.w / PART;
    Rect { x: hero.x + (hero.w - side) / 2.0, y: hero.y + (hero.h - side) / 2.0 - SINK * side, w: side, h: side }
}

pub fn inside(scene: Rect) -> Rect {
    let side = scene.w * PART;
    Rect { x: scene.x + (scene.w - side) / 2.0, y: scene.y + (scene.h - side) / 2.0 + SINK * scene.h, w: side, h: side }
}

#[derive(Clone)]
pub struct Wardrobe {
    guest: Option<PathBuf>,
    flat: bool,
    dye: Option<Dye>,
    coat: String,
    worn: Vec<String>,
    host: Option<Box<Wardrobe>>,
}

impl Wardrobe {
    pub fn of(settings: &Settings) -> Wardrobe {
        let guest = Some(folder().join("extensions").join(&settings.mascot_id)).filter(|p| !settings.mascot_id.is_empty() && p.join("wave.png").exists());
        let host = guest.as_ref().map(|_| Box::new(Wardrobe::host(settings)));
        let (dye, worn) = if guest.is_some() { (settings.mascot_color.clone(), settings.mascot_worn.clone()) } else {
            (Some(settings.color.clone()).filter(|d| d.id != "clay"), settings.worn.iter().filter(|w| !w.is_empty()).cloned().collect())
        };
        Wardrobe { guest, flat: settings.flat, dye, coat: settings.mascot_coat.clone(), worn, host }
    }

    pub fn backdrop(settings: &Settings) -> Option<Wardrobe> {
        let place = folder().join("extensions").join(&settings.decor);
        (!settings.decor.is_empty() && place.join("decor.png").exists()).then(|| Wardrobe::dressed(&place, settings.flat, None, "", &[]))
    }

    pub fn host(settings: &Settings) -> Wardrobe {
        Wardrobe { guest: None, flat: settings.flat, dye: Some(settings.color.clone()).filter(|d| d.id != "clay"), coat: String::new(), worn: settings.worn.iter().filter(|w| !w.is_empty()).cloned().collect(), host: None }
    }

    pub fn dressed(folder: &std::path::Path, flat: bool, dye: Option<Dye>, coat: &str, worn: &[String]) -> Wardrobe {
        Wardrobe { guest: Some(folder.into()), flat, dye, coat: coat.into(), worn: worn.to_vec(), host: None }
    }

    pub fn wearing(mut self, worn: Vec<String>) -> Wardrobe { self.worn = worn.into_iter().filter(|w| !w.is_empty()).collect(); self }

    pub fn has(&self, clip: &str) -> bool { self.guest.as_ref().is_some_and(|g| g.join(format!("{clip}.png")).exists()) }

    fn nearest(&self, clip: &str) -> String {
        if self.flat {
            for drawn in [sketch(clip), "flat-wave".into()] { if self.has(&drawn) { return drawn; } }
        }
        if self.has(clip) { return clip.into(); }
        match clip {
            "flip" | "confetti" | "trophy" | "lift" => "happy",
            "groove" | "disco" | "rave" | "robot" | "party" => if self.has("dance") { "dance" } else { "work" },
            "enter" => "wave",
            "walk" => if self.has("dance") { "dance" } else { "happy" },
            "wake" => "sleep",
            _ => "work",
        }.into()
    }

    fn open(&self, name: &str, mask: bool) -> Option<Sheet> {
        match &self.guest {
            Some(g) => decode(&std::fs::read(g.join(format!("{name}.png"))).ok()?, mask),
            None => decode(crate::art::find(name)?, mask),
        }
    }

    fn for_level(&self, level: &str) -> bool {
        let file = if self.flat { format!("flat-{level}") } else { level.into() };
        self.guest.is_none() || self.has(&file) && (self.flat || self.has(&format!("big.{level}")))
    }

    fn sheet(&self, name: &str, big: bool) -> Option<Sheet> {
        if crate::levels::has(name) && !self.for_level(name) { return self.host.as_ref()?.sheet(name, big); }
        let guest = self.guest.is_some();
        let clip = if guest { if big && !self.flat { name.into() } else { self.nearest(name) } } else if self.flat { sketch(name) } else { name.into() };
        let big = big && !self.flat;
        let base = if !big { clip.clone() } else if guest { format!("big.{clip}") } else { format!("{clip}.big") };
        let coated = format!("{}.{clip}", self.coat);
        let mut sheet = if guest && !big && self.dye.is_none() && !self.coat.is_empty() && self.has(&coated) { self.open(&coated, false)? } else { self.open(&base, false)? };
        if guest && !self.flat && self.dye.is_none() && !self.coat.is_empty() && crate::levels::has(name) {
            let robe = if big { format!("big.{}-{clip}", self.coat) } else { format!("coat-{}.{clip}", self.coat) };
            if let Some(robe) = self.open(&robe, false).filter(|r| r.width == sheet.width) { swap(&mut sheet, &robe); }
        }
        if let Some(dye) = &self.dye {
            let mask = if !guest { format!("clay.{base}") } else if big { format!("tint-{base}") } else { format!("tint.{clip}") };
            if let Some(mask) = self.open(&mask, true).filter(|m| m.width == sheet.width) { paint(&mut sheet, &mask.pixels, dye); }
        }
        for worn in &self.worn { if let Some(layer) = self.open(&format!("{worn}.{base}"), false).filter(|l| l.width == sheet.width) { cover(&mut sheet, &layer); } }
        Some(sheet)
    }

    pub fn load(&self, name: &str, side: usize) -> Option<Strip> {
        let backwards = name == "bedtime";
        Some(Strip::of(&self.sheet(if backwards { "wake" } else { name }, false)?, side, backwards))
    }

    pub fn still(&self, clip: &str, big: bool, frame: usize, side: usize) -> Option<Picture> {
        let sheet = self.sheet(clip, big)?;
        let size = sheet.height;
        let at = frame.min(sheet.width / size - 1);
        let mut one = Vec::with_capacity(size * size * 4);
        for y in 0..size { one.extend_from_slice(&sheet.pixels[(y * sheet.width + at * size) * 4..(y * sheet.width + (at + 1) * size) * 4]); }
        let side = side.min(size);
        Some(Picture { pixels: shrink(&one, size, size, side, side), w: side as u32, h: side as u32 })
    }
}

pub fn sketch(clip: &str) -> String {
    if crate::levels::has(clip) || clip == "decor" || clip == "bin" { return format!("flat-{clip}"); }
    match clip {
        "work" | "wave" | "talk" | "sleep" | "walk" | "happy" => return format!("flat-{clip}"),
        "raise" | "enter" => "flat-wave",
        "wake" | "bedtime" => "flat-sleep",
        "flip" | "confetti" | "trophy" | "lift" => "flat-happy",
        _ => "flat-work",
    }.into()
}

pub struct Sprites {
    pub wardrobe: Wardrobe,
    side: usize,
    pub most: usize,
    kept: HashMap<String, Arc<Strip>>,
    recent: Vec<String>,
    loading: Vec<String>,
    done: (Sender<(String, Option<Strip>)>, Receiver<(String, Option<Strip>)>),
}

impl Sprites {
    pub fn new(wardrobe: Wardrobe, side: usize) -> Sprites {
        Sprites { wardrobe, side, most: MOST_BYTES, kept: HashMap::new(), recent: Vec::new(), loading: Vec::new(), done: channel() }
    }

    pub fn ready(&mut self, name: &str) -> Option<Arc<Strip>> {
        while let Ok((name, strip)) = self.done.1.try_recv() {
            self.loading.retain(|l| *l != name);
            if let Some(strip) = strip { self.kept.insert(name, Arc::new(strip)); }
            while self.recent.len() > 2 && self.kept.values().map(|s| s.bytes).sum::<usize>() > self.most {
                let oldest = self.recent.remove(0);
                self.kept.remove(&oldest);
            }
        }
        self.recent.retain(|r| r != name);
        self.recent.push(name.into());
        if let Some(strip) = self.kept.get(name) { return Some(strip.clone()); }
        if !self.loading.iter().any(|l| l == name) {
            self.loading.push(name.into());
            let (wardrobe, side, tell, name) = (self.wardrobe.clone(), self.side, self.done.0.clone(), name.to_string());
            std::thread::spawn(move || {
                let strip = wardrobe.load(&name, side);
                let _ = tell.send((name, strip));
            });
        }
        None
    }
}

pub struct Gallery { kept: HashMap<String, (usize, Option<Arc<Picture>>)>, queue: Arc<(Mutex<(Vec<Order>, bool)>, Condvar)>, done: Receiver<(String, usize, Option<Picture>)> }

struct Order { key: String, from: Wardrobe, clip: String, big: bool, shade: Option<u8>, side: usize }

impl Gallery {
    pub fn new(ring: impl Fn() + Send + 'static) -> Gallery {
        let queue: Arc<(Mutex<(Vec<Order>, bool)>, Condvar)> = Arc::default();
        let (tell, done) = channel();
        let orders = queue.clone();
        std::thread::spawn(move || loop {
            let order = {
                let mut held = orders.0.lock().unwrap();
                while held.0.is_empty() && !held.1 { held = orders.1.wait(held).unwrap(); }
                if held.1 { return; }
                held.0.remove(0)
            };
            let mut picture = order.from.still(&order.clip, order.big, if order.big { 0 } else { 6 }, order.side);
            if let (Some(p), Some(grey)) = (&mut picture, order.shade) { for c in p.pixels.chunks_exact_mut(4) { let v = (grey as u32 * c[3] as u32 / 255) as u8; c[0] = v; c[1] = v; c[2] = v; } }
            if tell.send((order.key, order.side, picture)).is_err() { return; }
            ring();
        });
        Gallery { kept: HashMap::new(), queue, done }
    }

    pub fn take(&mut self) -> bool {
        let mut fresh = false;
        while let Ok((key, side, picture)) = self.done.try_recv() { if let Some(slot) = self.kept.get_mut(&key).filter(|s| s.0 == side) { slot.1 = picture.map(Arc::new); fresh = true; } }
        fresh
    }

    #[allow(clippy::too_many_arguments)]
    pub fn get(&mut self, key: String, from: impl FnOnce() -> Wardrobe, clip: &str, big: bool, shade: Option<u8>, side: usize) -> Option<Arc<Picture>> {
        let before = match self.kept.get(&key) { Some((made, picture)) if *made == side => return picture.clone(), known => known.and_then(|k| k.1.clone()) };
        self.kept.insert(key.clone(), (side, before.clone()));
        let mut queue = self.queue.0.lock().unwrap();
        queue.0.retain(|o| o.key != key);
        queue.0.push(Order { key, from: from(), clip: clip.into(), big, shade, side });
        drop(queue);
        self.queue.1.notify_one();
        before
    }
}

impl Drop for Gallery {
    fn drop(&mut self) { self.queue.0.lock().unwrap().1 = true; self.queue.1.notify_one(); }
}

pub fn portrait(bytes: &[u8], side: usize) -> Option<Picture> {
    let number = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if number(16)? != 240 || number(20)? != 240 { return None; }
    let sheet = decode(bytes, false)?;
    let side = side.min(240);
    Some(Picture { pixels: shrink(&sheet.pixels, 240, 240, side, side), w: side as u32, h: side as u32 })
}

pub fn logo(brand: u8, side: usize) -> Option<Picture> {
    let sheet = decode(crate::art::find(["logo-claude", "logo-codex", "logo-gemini", "logo-vibe"][brand as usize])?, false)?;
    let side = side.min(sheet.width);
    Some(Picture { pixels: shrink(&sheet.pixels, sheet.width, sheet.height, side, side), w: side as u32, h: side as u32 })
}

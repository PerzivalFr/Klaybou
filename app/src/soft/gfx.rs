use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use tiny_skia::{FillRule, LineCap, LineJoin, Mask, Path, PathBuilder, Stroke, Transform};

#[path = "text.rs"]
mod text;

pub use text::Layout;

#[cfg(unix)]
pub use crate::fault::Result;
#[cfg(windows)]
pub use windows::core::Result;
#[cfg(windows)]
pub use windows::Win32::Foundation::HWND as Window;

#[cfg(unix)]
pub type Window = u64;

const OVAL: f32 = 0.552_284_8;
const MOST_TAPS: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vector2 { pub x: f32, pub y: f32 }

pub fn at(x: f32, y: f32) -> Vector2 { Vector2 { x, y } }

type Dot = [u8; 4];

pub struct Ramp { from: Vector2, slope: Vector2, colors: Vec<Dot> }

#[derive(Clone)]
pub enum Brush { Flat(u32), Ramp(Rc<Ramp>) }

pub struct Shape(Option<Path>);

#[derive(Clone, Copy, Debug)]
pub enum Step { Move(Vector2), Line(Vector2), Curve(Vector2, Vector2, Vector2), Arc { to: Vector2, r: (f32, f32), large: bool, clockwise: bool }, Close }

pub struct Gfx { texts: text::Type, tones: RefCell<HashMap<u32, Rc<[u8; 256]>>>, spare: RefCell<Vec<Vec<u8>>> }

impl Gfx {
    pub fn new() -> Result<Gfx> { Ok(Gfx { texts: text::Type::new(), tones: RefCell::default(), spare: RefCell::default() }) }

    pub fn layout(&self, text: &str, font: Font, wide: f32, tall: f32) -> Result<Layout> { Ok(self.texts.layout(text, font, wide, tall)) }

    pub fn measure(&self, text: &str, font: Font) -> (f32, f32) { self.layout(text, font, 4000.0, 1000.0).map(|l| l.size()).unwrap_or_default() }

    fn tone(&self, argb: u32) -> Rc<[u8; 256]> {
        let mut tones = self.tones.borrow_mut();
        if tones.len() > 500 { tones.clear(); }
        tones.entry(argb & 0xFFFFFF).or_insert_with(|| Rc::new(tone(argb))).clone()
    }
}

fn tone(argb: u32) -> [u8; 256] {
    let part = |shift: u32| (argb >> shift & 255) as f32 / 255.0;
    let (r, g, b) = (part(16), part(8), part(0));
    let contrast = (3.0 - 4.0 * (0.3 * r + 0.59 * g + 0.11 * b)).clamp(0.0, 1.0);
    let light = 0.25 * r + 0.5 * g + 0.25 * b;
    std::array::from_fn(|i| {
        let a = i as f32 / 255.0;
        let a = a * (contrast + 1.0) / (a * contrast + 1.0);
        let a = a + a * (1.0 - a) * ((0.1469 * light - 0.8911) * a + (1.4644 * light - 0.3234));
        (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face { Text, Title, Code }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Font { pub face: Face, pub size: f32, pub weight: u8, pub wraps: bool, pub line: f32 }

impl Font {
    pub const fn text(size: f32) -> Font { Font { face: Face::Text, size, weight: 0, wraps: false, line: 0.0 } }

    pub const fn bold(size: f32) -> Font { Font { face: Face::Text, size, weight: 1, wraps: false, line: 0.0 } }

    fn key(&self) -> (u32, u32, u8, bool, u8) { ((self.size * 100.0) as u32, (self.line * 100.0) as u32, self.weight, self.wraps, self.face as u8) }
}

pub struct Surface { bits: Vec<u8>, pub alpha: u8, pub wide: i32, pub tall: i32 }

impl Surface {
    pub fn new(_gfx: &Gfx, wide: i32, tall: i32) -> Result<Surface> { let (wide, tall) = (wide.max(1), tall.max(1)); Ok(Surface { bits: vec![0; wide as usize * tall as usize * 4], alpha: 255, wide, tall }) }

    pub fn pixels(&mut self) -> &mut [u8] { &mut self.bits }

    pub fn mirror(&mut self) {
        for row in self.bits.chunks_exact_mut(self.wide as usize * 4) { let (dots, _) = row.as_chunks_mut::<4>(); dots.reverse(); }
    }

    pub fn copy_from(&mut self, other: &mut Surface, part: (i32, i32, i32, i32)) {
        let (from, to) = (other.wide as usize * 4, self.wide as usize * 4);
        let (x0, y0, x1, y1) = (part.0.max(0) as usize * 4, part.1.max(0) as usize, part.2.min(self.wide).min(other.wide).max(0) as usize * 4, part.3.min(self.tall).min(other.tall).max(0) as usize);
        if x0 >= x1 { return; }
        for y in y0..y1 { self.bits[y * to + x0..y * to + x1].copy_from_slice(&other.bits[y * from + x0..y * from + x1]); }
    }

    pub fn paint(&mut self, gfx: &Gfx, zoom: f32, clear: bool, draw: impl FnOnce(&Painter)) -> Result<()> {
        if clear { self.bits.fill(0); }
        let all = Area { x0: 0, y0: 0, x1: self.wide, y1: self.tall };
        draw(&Painter { gfx, zoom, canvas: RefCell::new(Canvas { bits: &mut self.bits, stride: self.wide as usize, clips: vec![all], layers: Vec::new() }) });
        Ok(())
    }

    pub fn show(&self, window: Window, x: i32, y: i32, dirty: Option<(i32, i32, i32, i32)>) { crate::desk::blit(window, &self.bits, (self.wide, self.tall), (x, y), self.alpha, dirty); }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Area { x0: i32, y0: i32, x1: i32, y1: i32 }

impl Area {
    fn meet(&self, o: &Area) -> Area { let (x0, y0) = (self.x0.max(o.x0), self.y0.max(o.y0)); Area { x0, y0, x1: self.x1.min(o.x1).max(x0), y1: self.y1.min(o.y1).max(y0) } }
    fn empty(&self) -> bool { self.x0 >= self.x1 || self.y0 >= self.y1 }
    fn wide(&self) -> usize { (self.x1 - self.x0) as usize }
    fn tall(&self) -> usize { (self.y1 - self.y0) as usize }
    fn around(x0: f32, y0: f32, x1: f32, y1: f32) -> Area { Area { x0: (x0 + 0.002).floor() as i32, y0: (y0 + 0.002).floor() as i32, x1: (x1 - 0.002).ceil() as i32, y1: (y1 - 0.002).ceil() as i32 } }
}

struct Layer { area: Area, saved: Vec<u8>, mask: Option<Mask>, fade: Option<Brush>, opacity: u32 }

struct Canvas<'a> { bits: &'a mut [u8], stride: usize, clips: Vec<Area>, layers: Vec<Option<Layer>> }

impl Canvas<'_> {
    fn clip(&self) -> Area { self.clips.last().copied().unwrap_or(Area { x0: 0, y0: 0, x1: 0, y1: 0 }) }

    fn row(&mut self, area: &Area, y: usize) -> &mut [Dot] {
        let start = ((area.y0 as usize + y) * self.stride + area.x0 as usize) * 4;
        self.bits[start..start + area.wide() * 4].as_chunks_mut::<4>().0
    }
}

fn dot(argb: u32) -> Dot {
    let a = argb >> 24;
    let by = |shift: u32| (((argb >> shift & 255) * a + 127) / 255) as u8;
    [by(0), by(8), by(16), a as u8]
}

fn part(v: u32) -> u32 { (v * 257 + 32_896) >> 16 }

fn blend(under: &mut Dot, over: Dot, amount: u32) {
    let left = 255 - part(over[3] as u32 * amount);
    for (u, o) in under.iter_mut().zip(over) { *u = part(o as u32 * amount + *u as u32 * left).min(255) as u8; }
}

fn wash(row: &mut [Dot], color: Dot) {
    if color[3] == 255 { return row.fill(color); }
    let after = |mut under: Dot| { blend(&mut under, color, 255); under };
    let (mut under, mut over) = ([0; 4], after([0; 4]));
    let mut runs = row.chunks_exact_mut(8);
    for run in &mut runs {
        if *run == [under; 8] { run.fill(over); continue; }
        for dot in run { if *dot != under { (under, over) = (*dot, after(*dot)); } *dot = over; }
    }
    for dot in runs.into_remainder() { *dot = after(*dot); }
}

fn tint(row: &mut [Dot], cover: &[u8], color: Dot) {
    if color[3] == 0 { return; }
    let mut i = 0;
    let end = row.len().min(cover.len());
    while i < end {
        if let Some(many) = cover[i..end].first_chunk::<16>() {
            if *many == [0; 16] { i += 16; continue; }
            if *many == [255; 16] {
                let to = i + cover[i..end].chunks_exact(16).take_while(|c| **c == [255; 16]).count() * 16;
                wash(&mut row[i..to], color);
                i = to;
                continue;
            }
        }
        if cover[i] > 0 { blend(&mut row[i], color, cover[i] as u32); }
        i += 1;
    }
}

impl Ramp {
    fn place(&self, x: f32, y: f32) -> f32 { (x - self.from.x) * self.slope.x + (y - self.from.y) * self.slope.y }
    fn color(&self, place: f32) -> Dot { self.colors[(place.clamp(0.0, 1.0) * 1023.0 + 0.5) as usize] }
}

impl Brush {
    fn row(&self, area: &Area, y: usize, zoom: f32, mut each: impl FnMut(usize, usize, Dot)) {
        match self {
            Brush::Flat(argb) => each(0, area.wide(), dot(*argb)),
            Brush::Ramp(ramp) => {
                let mut place = ramp.place((area.x0 as f32 + 0.5) / zoom, ((area.y0 + y as i32) as f32 + 0.5) / zoom);
                let step = ramp.slope.x / zoom;
                if step == 0.0 { return each(0, area.wide(), ramp.color(place)); }
                for x in 0..area.wide() { each(x, x + 1, ramp.color(place)); place += step; }
            }
        }
    }
}

pub struct Painter<'a> { pub gfx: &'a Gfx, zoom: f32, canvas: RefCell<Canvas<'a>> }

fn curved(path: &mut PathBuilder, from: Vector2, to: Vector2, r: (f32, f32), large: bool, clockwise: bool) {
    let (mut rx, mut ry) = (r.0.abs() as f64, r.1.abs() as f64);
    let (x1, y1, x2, y2) = (from.x as f64, from.y as f64, to.x as f64, to.y as f64);
    if rx < 1e-4 || ry < 1e-4 || (x1 == x2 && y1 == y2) { return path.line_to(to.x, to.y); }
    let (dx, dy) = ((x1 - x2) / 2.0, (y1 - y2) / 2.0);
    let reach = (dx / rx).powi(2) + (dy / ry).powi(2);
    if reach > 1.0 { rx *= reach.sqrt(); ry *= reach.sqrt(); }
    let spread = (rx * dy).powi(2) + (ry * dx).powi(2);
    let pull = (((rx * ry).powi(2) - spread).max(0.0) / spread).sqrt() * if large == clockwise { -1.0 } else { 1.0 };
    let (px, py) = (pull * rx * dy / ry, -pull * ry * dx / rx);
    let (cx, cy) = (px + (x1 + x2) / 2.0, py + (y1 + y2) / 2.0);
    let start = ((dy - py) / ry).atan2((dx - px) / rx);
    let mut sweep = ((-dy - py) / ry).atan2((-dx - px) / rx) - start;
    if clockwise && sweep < 0.0 { sweep += std::f64::consts::TAU; } else if !clockwise && sweep > 0.0 { sweep -= std::f64::consts::TAU; }
    let parts = (sweep.abs() / std::f64::consts::FRAC_PI_2 - 1e-6).ceil().max(1.0) as usize;
    let step = sweep / parts as f64;
    let pull = 4.0 / 3.0 * (step / 4.0).tan();
    let on = |a: f64| (cx + rx * a.cos(), cy + ry * a.sin());
    for i in 0..parts {
        let (a, b) = (start + step * i as f64, start + step * (i + 1) as f64);
        let ((ax, ay), (bx, by)) = (on(a), if i + 1 == parts { (x2, y2) } else { on(b) });
        path.cubic_to((ax - pull * rx * a.sin()) as f32, (ay + pull * ry * a.cos()) as f32, (bx + pull * rx * b.sin()) as f32, (by - pull * ry * b.cos()) as f32, bx as f32, by as f32);
    }
}

fn oval(x: f32, y: f32, r: f32) -> Option<Path> {
    let mut path = PathBuilder::with_capacity(6, 13);
    let k = r * OVAL;
    path.move_to(x + r, y);
    path.cubic_to(x + r, y + k, x + k, y + r, x, y + r);
    path.cubic_to(x - k, y + r, x - r, y + k, x - r, y);
    path.cubic_to(x - r, y - k, x - k, y - r, x, y - r);
    path.cubic_to(x + k, y - r, x + r, y - k, x + r, y);
    path.close();
    path.finish()
}

fn pen(thick: f32, round: bool) -> Stroke {
    if round { Stroke { width: thick, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() } } else { Stroke { width: thick, miter_limit: 10.0, ..Default::default() } }
}

impl Painter<'_> {
    pub fn solid(&self, argb: u32) -> Brush { Brush::Flat(argb) }

    pub fn stops(&self, from: Vector2, to: Vector2, colors: &[(f32, u32)]) -> Brush {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let long = (dx * dx + dy * dy).max(1e-6);
        let mix = |a: u32, b: u32, t: f32| [24, 16, 8, 0].iter().fold(0, |all, s| { let (a, b) = ((a >> s & 255) as f32, (b >> s & 255) as f32); all << 8 | (a + (b - a) * t + 0.5) as u32 });
        let color = |place: f32| {
            let after = colors.iter().position(|c| c.0 >= place).unwrap_or(colors.len());
            if after == 0 { return colors.first().map(|c| c.1).unwrap_or(0); }
            let a = colors[after - 1];
            colors.get(after).map(|b| mix(a.1, b.1, (place - a.0) / (b.0 - a.0).max(1e-6))).unwrap_or(a.1)
        };
        Brush::Ramp(Rc::new(Ramp { from, slope: at(dx / long, dy / long), colors: (0..1024).map(|i| dot(color(i as f32 / 1023.0))).collect() }))
    }

    pub fn glow(&self, center: Vector2, r: f32, argb: u32) {
        let (x, y, r) = (center.x * self.zoom, center.y * self.zoom, r * self.zoom);
        let canvas = &mut *self.canvas.borrow_mut();
        let area = Area::around(x - r, y - r, x + r, y + r).meet(&canvas.clip());
        if area.empty() || r <= 0.0 { return; }
        let color = dot(argb | 0xFF00_0000);
        for row in 0..area.tall() {
            let dy = (area.y0 + row as i32) as f32 + 0.5 - y;
            for (i, under) in canvas.row(&area, row).iter_mut().enumerate() {
                let dx = (area.x0 + i as i32) as f32 + 0.5 - x;
                let far = (dx * dx + dy * dy).sqrt() / r;
                if far < 1.0 { blend(under, color, ((argb >> 24) as f32 * (1.0 - far) + 0.5) as u32); }
            }
        }
    }

    fn cover(&self, path: &Path, within: &Area) -> Option<(Area, Mask)> {
        let (b, z) = (path.bounds(), self.zoom);
        let area = Area::around(b.left() * z, b.top() * z, b.right() * z, b.bottom() * z).meet(within);
        if area.empty() { return None; }
        let mut mask = Mask::new(area.wide() as u32, area.tall() as u32)?;
        mask.fill_path(path, FillRule::Winding, true, Transform::from_row(z, 0.0, 0.0, z, -area.x0 as f32, -area.y0 as f32));
        Some((area, mask))
    }

    fn spread(&self, path: Option<&Path>, brush: &Brush) { self.spread_rows(path, brush, i32::MIN, i32::MAX); }

    fn spread_rows(&self, path: Option<&Path>, brush: &Brush, top: i32, bottom: i32) {
        let canvas = &mut *self.canvas.borrow_mut();
        let clip = canvas.clip();
        let Some((area, mask)) = path.and_then(|p| self.cover(p, &clip.meet(&Area { y0: top, y1: bottom, ..clip }))) else { return };
        for (y, cover) in mask.data().chunks_exact(area.wide()).enumerate() {
            let row = canvas.row(&area, y);
            brush.row(&area, y, self.zoom, |a, b, color| tint(&mut row[a..b], &cover[a..b], color));
        }
    }

    fn trace(&self, path: Option<&Path>, thick: f32, argb: u32, round: bool) {
        if argb >> 24 > 0 { self.spread(path.and_then(|p| p.stroke(&pen(thick, round), self.zoom)).as_ref(), &Brush::Flat(argb)); }
    }

    pub fn disc(&self, x: f32, y: f32, r: f32, argb: u32) { self.spread(oval(x, y, r).as_ref(), &Brush::Flat(argb)); }

    pub fn ring(&self, x: f32, y: f32, r: f32, thick: f32, argb: u32) { self.trace(oval(x, y, r).as_ref(), thick, argb, false); }

    pub fn line(&self, a: Vector2, b: Vector2, thick: f32, argb: u32) {
        let mut path = PathBuilder::new();
        path.move_to(a.x, a.y);
        path.line_to(b.x, b.y);
        self.trace(path.finish().as_ref(), thick, argb, true);
    }

    pub fn arc(&self, from: Vector2, to: Vector2, r: f32, thick: f32, argb: u32) {
        let mut path = PathBuilder::new();
        path.move_to(from.x, from.y);
        curved(&mut path, from, to, (r, r), false, true);
        self.trace(path.finish().as_ref(), thick, argb, true);
    }

    pub fn text(&self, x: f32, y: f32, text: &str, font: Font, argb: u32) { if let Ok(layout) = self.gfx.layout(text, font, 4000.0, 1000.0) { self.lay(x, y, &layout, argb); } }

    pub fn lay(&self, x: f32, y: f32, layout: &Layout, argb: u32) {
        let canvas = &mut *self.canvas.borrow_mut();
        let (clip, z, alpha) = (canvas.clip(), self.zoom, argb >> 24);
        if clip.empty() || alpha == 0 { return; }
        let (color, tone) = (dot(argb | 0xFF00_0000), self.gfx.tone(argb));
        layout.each(|glyph, base| {
            let base = ((y + base) * z).round();
            if base + glyph.font_size * z * 2.0 < clip.y0 as f32 || base - glyph.font_size * z * 2.0 > clip.y1 as f32 { return; }
            let Some((tile, left, top)) = self.gfx.texts.tile(glyph, x * z, base, z) else { return };
            let (left, top) = (left + tile.left, top - tile.top);
            let area = Area { x0: left, y0: top, x1: left + tile.wide as i32, y1: top + tile.tall as i32 }.meet(&clip);
            if area.empty() { return; }
            for row in 0..area.tall() {
                let from = (area.y0 - top) as usize * tile.wide + row * tile.wide + (area.x0 - left) as usize;
                let under = canvas.row(&area, row);
                if tile.colored {
                    for (u, p) in under.iter_mut().zip(tile.data[from * 4..].as_chunks::<4>().0) { if p[3] > 0 { blend(u, dot(u32::from_be_bytes([p[3], p[0], p[1], p[2]])), alpha); } }
                } else {
                    for (u, c) in under.iter_mut().zip(&tile.data[from..]) { if *c > 0 { blend(u, color, part(tone[*c as usize] as u32 * alpha)); } }
                }
            }
        });
    }

    pub fn shape(&self, steps: &[Step], filled: bool) -> Shape {
        let (mut path, mut here, mut open) = (PathBuilder::new(), at(0.0, 0.0), false);
        for step in steps {
            match *step {
                Step::Move(to) => { if open && filled { path.close(); } path.move_to(to.x, to.y); here = to; open = true; }
                Step::Line(to) => { path.line_to(to.x, to.y); here = to; }
                Step::Curve(a, b, to) => { path.cubic_to(a.x, a.y, b.x, b.y, to.x, to.y); here = to; }
                Step::Arc { to, r, large, clockwise } => { curved(&mut path, here, to, r, large, clockwise); here = to; }
                Step::Close => { if open { path.close(); } open = false; }
            }
        }
        Shape(path.finish())
    }

    pub fn paint_shape(&self, shape: &Shape, brush: &Brush) { self.spread(shape.0.as_ref(), brush); }

    pub fn outline(&self, shape: &Shape, thick: f32, argb: u32, round: bool) { self.trace(shape.0.as_ref(), thick, argb, round); }

    pub fn frame(&self, r: Rect, radius: [f32; 4]) -> Shape {
        let most = (r.w.min(r.h) / 2.0).max(0.0);
        let q = radius.map(|v| v.clamp(0.0, most));
        let (right, bottom) = (r.x + r.w, r.y + r.h);
        let k = q.map(|v| v * (1.0 - OVAL));
        let mut path = PathBuilder::with_capacity(10, 18);
        path.move_to(r.x + q[0], r.y);
        path.line_to(right - q[1], r.y);
        if q[1] > 0.0 { path.cubic_to(right - k[1], r.y, right, r.y + k[1], right, r.y + q[1]); }
        path.line_to(right, bottom - q[2]);
        if q[2] > 0.0 { path.cubic_to(right, bottom - k[2], right - k[2], bottom, right - q[2], bottom); }
        path.line_to(r.x + q[3], bottom);
        if q[3] > 0.0 { path.cubic_to(r.x + k[3], bottom, r.x, bottom - k[3], r.x, bottom - q[3]); }
        path.line_to(r.x, r.y + q[0]);
        if q[0] > 0.0 { path.cubic_to(r.x, r.y + k[0], r.x + k[0], r.y, r.x + q[0], r.y); }
        path.close();
        Shape(path.finish())
    }

    pub fn fill(&self, r: Rect, radius: [f32; 4], brush: &Brush) {
        if r.w <= 0.0 || r.h <= 0.0 { return; }
        if radius.iter().all(|v| *v <= 0.0) { return self.block(r, brush, i32::MIN, i32::MAX); }
        let z = self.zoom;
        let round = |a: f32, b: f32| a.max(b).clamp(0.0, r.w.min(r.h) / 2.0);
        let (top, bottom) = (((r.y + round(radius[0], radius[1])) * z).ceil() as i32, ((r.y + r.h - round(radius[2], radius[3])) * z).floor() as i32);
        let shape = self.frame(r, radius);
        if bottom - top < 32 { return self.paint_shape(&shape, brush); }
        self.spread_rows(shape.0.as_ref(), brush, i32::MIN, top);
        self.block(r, brush, top, bottom);
        self.spread_rows(shape.0.as_ref(), brush, bottom, i32::MAX);
    }

    fn block(&self, r: Rect, brush: &Brush, top: i32, bottom: i32) {
        let z = self.zoom;
        let (x0, y0, x1, y1) = (r.x * z, r.y * z, (r.x + r.w) * z, (r.y + r.h) * z);
        let canvas = &mut *self.canvas.borrow_mut();
        let clip = canvas.clip();
        let area = Area::around(x0, y0, x1, y1).meet(&clip.meet(&Area { y0: top, y1: bottom, ..clip }));
        if area.empty() { return; }
        let share = |from: f32, to: f32, at: i32| (to.min(at as f32 + 1.0) - from.max(at as f32)).clamp(0.0, 1.0);
        let across: Vec<f32> = (area.x0..area.x1).map(|x| share(x0, x1, x)).collect();
        let mut cover = vec![0; area.wide()];
        let mut last = -1.0;
        for y in 0..area.tall() {
            let down = share(y0, y1, area.y0 + y as i32);
            if down != last { for (c, a) in cover.iter_mut().zip(&across) { *c = (a * down * 255.0 + 0.5) as u8; } last = down; }
            let row = canvas.row(&area, y);
            brush.row(&area, y, z, |a, b, color| tint(&mut row[a..b], &cover[a..b], color));
        }
    }

    pub fn edge(&self, r: Rect, radius: [f32; 4], thick: f32, argb: u32) {
        let inner = Rect { x: r.x + thick / 2.0, y: r.y + thick / 2.0, w: r.w - thick, h: r.h - thick };
        if inner.w <= 0.0 || inner.h <= 0.0 { return; }
        self.trace(self.frame(inner, radius.map(|v| (v - thick / 2.0).max(0.0))).0.as_ref(), thick, argb, false);
    }

    pub fn clip(&self, r: Rect) {
        let z = self.zoom;
        let canvas = &mut *self.canvas.borrow_mut();
        let area = Area { x0: (r.x * z).round() as i32, y0: (r.y * z).round() as i32, x1: ((r.x + r.w) * z).round() as i32, y1: ((r.y + r.h) * z).round() as i32 }.meet(&canvas.clip());
        canvas.clips.push(area);
    }

    pub fn unclip(&self) { let canvas = &mut *self.canvas.borrow_mut(); if canvas.clips.len() > 1 { canvas.clips.pop(); } }

    pub fn push(&self, r: Rect, shape: Option<&Shape>, opacity: f32) { self.enter(r, shape, None, opacity); }

    pub fn push_faded(&self, r: Rect, fade: &Brush) { self.enter(r, None, Some(fade.clone()), 1.0); }

    fn enter(&self, r: Rect, shape: Option<&Shape>, fade: Option<Brush>, opacity: f32) {
        let z = self.zoom;
        let canvas = &mut *self.canvas.borrow_mut();
        let mut area = Area::around(r.x * z, r.y * z, (r.x + r.w) * z, (r.y + r.h) * z).meet(&canvas.clip());
        let opacity = (opacity.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
        let mut mask = None;
        if let Some(shape) = shape {
            match shape.0.as_ref().filter(|_| opacity > 0).and_then(|p| self.cover(p, &area)) { Some((a, m)) => { area = a; mask = Some(m); } None => area.x1 = area.x0 }
        }
        if opacity == 0 { area.x1 = area.x0; }
        canvas.clips.push(area);
        if area.empty() || (opacity == 255 && mask.is_none() && fade.is_none()) { return canvas.layers.push(None); }
        let mut saved = self.gfx.spare.borrow_mut().pop().unwrap_or_default();
        saved.clear();
        for y in 0..area.tall() { saved.extend_from_slice(canvas.row(&area, y).as_flattened()); }
        canvas.layers.push(Some(Layer { area, saved, mask, fade, opacity }));
    }

    pub fn pop(&self) {
        let canvas = &mut *self.canvas.borrow_mut();
        if canvas.clips.len() > 1 { canvas.clips.pop(); }
        let Some(Layer { area, saved, mask, fade, opacity }) = canvas.layers.pop().flatten() else { return };
        let wide = area.wide();
        for (y, before) in saved.as_chunks::<4>().0.chunks_exact(wide).enumerate() {
            let row = canvas.row(&area, y);
            if let Some(mask) = &mask { settle(row, before, &mask.data()[y * wide..(y + 1) * wide], opacity); } else if let Some(fade) = &fade {
                fade.row(&area, y, self.zoom, |a, b, color| fuse(&mut row[a..b], &before[a..b], color[3] as u32));
            } else { fuse(row, before, opacity); }
        }
        self.gfx.spare.borrow_mut().push(saved);
    }

    pub fn picture(&self, pixels: &[u8], w: u32, h: u32, to: Rect) {
        let zoom = self.zoom;
        let (wide, tall) = ((to.w * zoom).round().max(1.0), (to.h * zoom).round().max(1.0));
        let same = |a: f32, b: u32| (a - b as f32).abs() <= 1.0;
        if same(wide, w) && same(tall, h) { return self.stamp(pixels, w as usize, h as usize, ((to.x * zoom).round() as i32, (to.y * zoom).round() as i32)); }
        if wide < w as f32 && w <= 512 { return self.picture(&crate::sprites::shrink(pixels, w as usize, h as usize, wide as usize, tall as usize), wide as u32, tall as u32, to); }
        self.stretch(pixels, w as usize, h as usize, to);
    }

    fn stamp(&self, pixels: &[u8], w: usize, h: usize, to: (i32, i32)) {
        let canvas = &mut *self.canvas.borrow_mut();
        let area = Area { x0: to.0, y0: to.1, x1: to.0 + w as i32, y1: to.1 + h as i32 }.meet(&canvas.clip());
        if area.empty() || pixels.len() < w * h * 4 { return; }
        let dots = pixels.as_chunks::<4>().0;
        for y in 0..area.tall() {
            let from = ((area.y0 - to.1) as usize + y) * w + (area.x0 - to.0) as usize;
            for (under, over) in canvas.row(&area, y).iter_mut().zip(&dots[from..]) { match over[3] { 0 => {} 255 => *under = *over, _ => blend(under, *over, 255) } }
        }
    }

    fn stretch(&self, pixels: &[u8], w: usize, h: usize, to: Rect) {
        let z = self.zoom;
        let canvas = &mut *self.canvas.borrow_mut();
        let area = Area::around(to.x * z, to.y * z, (to.x + to.w) * z, (to.y + to.h) * z).meet(&canvas.clip());
        if area.empty() || w == 0 || h == 0 || pixels.len() < w * h * 4 { return; }
        let dots = pixels.as_chunks::<4>().0;
        let taps = |start: f32, length: f32, count: usize, first: i32, last: i32| -> Vec<Vec<(usize, usize, u32)>> {
            let step = count as f32 / (length * z);
            let many = (step.ceil().max(1.0) as usize).min(MOST_TAPS);
            (first..last).map(|i| (0..many).map(|k| {
                let place = ((i as f32 + (k as f32 + 0.5) / many as f32 - start * z) * step - 0.5).clamp(0.0, count as f32 - 1.0);
                (place as usize, (place as usize + 1).min(count - 1), (place.fract() * 256.0) as u32)
            }).collect()).collect()
        };
        let (across, down) = (taps(to.x, to.w, w, area.x0, area.x1), taps(to.y, to.h, h, area.y0, area.y1));
        for (y, rows) in down.iter().enumerate() {
            for (under, columns) in canvas.row(&area, y).iter_mut().zip(&across) {
                let mut sum = [0u32; 4];
                for (top, bottom, fy) in rows {
                    for (left, right, fx) in columns {
                        let (a, b, c, d) = (&dots[top * w + left], &dots[top * w + right], &dots[bottom * w + left], &dots[bottom * w + right]);
                        for k in 0..4 { sum[k] += ((a[k] as u32 * (256 - fx) + b[k] as u32 * fx) * (256 - fy) + (c[k] as u32 * (256 - fx) + d[k] as u32 * fx) * fy) >> 12; }
                    }
                }
                let many = (rows.len() * columns.len()) as u32;
                let over = sum.map(|s| ((s / many + 8) >> 4).min(255) as u8);
                match over[3] { 0 => {} 255 => *under = over, _ => blend(under, over, 255) }
            }
        }
    }
}

fn fuse(row: &mut [Dot], before: &[Dot], amount: u32) {
    if amount == 255 { return; }
    if amount == 0 { return row.copy_from_slice(before); }
    let left = 255 - amount;
    for (now, old) in row.as_flattened_mut().iter_mut().zip(before.as_flattened()) { *now = part(*now as u32 * amount + *old as u32 * left) as u8; }
}

fn settle(row: &mut [Dot], before: &[Dot], cover: &[u8], opacity: u32) {
    let mut start = 0;
    while start < cover.len() {
        let value = cover[start];
        let jump = start + cover[start..].chunks_exact(32).take_while(|c| **c == [value; 32]).count() * 32;
        let end = cover[jump..].iter().position(|c| *c != value).map(|n| jump + n).unwrap_or(cover.len());
        fuse(&mut row[start..end], &before[start..end], part(value as u32 * opacity));
        start = end;
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl Rect {
    pub fn has(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }

    pub fn meet(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        Rect { x, y, w: ((self.x + self.w).min(o.x + o.w) - x).max(0.0), h: ((self.y + self.h).min(o.y + o.h) - y).max(0.0) }
    }

    pub fn grown(&self, by: f32) -> Rect { Rect { x: self.x - by, y: self.y - by, w: self.w + 2.0 * by, h: self.h + 2.0 * by } }
}

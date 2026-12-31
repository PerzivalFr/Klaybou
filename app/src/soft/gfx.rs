pub use crate::fault::{Fault, Result};

pub type Window = u64;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vector2 { pub x: f32, pub y: f32 }

pub fn at(x: f32, y: f32) -> Vector2 { Vector2 { x, y } }

#[derive(Clone)]
pub struct Brush;

pub struct Shape;

#[derive(Clone)]
pub struct Layout;

#[derive(Clone, Copy, Debug)]
pub enum Step { Move(Vector2), Line(Vector2), Curve(Vector2, Vector2, Vector2), Arc { to: Vector2, r: (f32, f32), large: bool, clockwise: bool }, Close }

impl Layout {
    pub fn resize(&self, _wide: f32, _tall: f32) {}
    pub fn size(&self) -> (f32, f32) { (0.0, 0.0) }
    pub fn caret(&self, _place: u32) -> (f32, f32, f32) { (0.0, 0.0, 19.0) }
    pub fn under(&self, _x: f32, _y: f32) -> u32 { 0 }
    pub fn runs(&self, _start: u32, _length: u32) -> Vec<Rect> { Vec::new() }
}

pub struct Gfx;

impl Gfx {
    pub fn new() -> Result<Gfx> { Ok(Gfx) }
    pub fn layout(&self, _text: &str, _font: Font, _wide: f32, _tall: f32) -> Result<Layout> { Ok(Layout) }
    pub fn measure(&self, text: &str, font: Font) -> (f32, f32) { self.layout(text, font, 4000.0, 1000.0).map(|l| l.size()).unwrap_or_default() }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face { Text, Title, Code }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Font { pub face: Face, pub size: f32, pub weight: u8, pub wraps: bool, pub line: f32 }

impl Font {
    pub const fn text(size: f32) -> Font { Font { face: Face::Text, size, weight: 0, wraps: false, line: 0.0 } }
    pub const fn bold(size: f32) -> Font { Font { face: Face::Text, size, weight: 1, wraps: false, line: 0.0 } }
}

pub struct Surface { bits: Vec<u8>, pub alpha: u8, pub wide: i32, pub tall: i32 }

impl Surface {
    pub fn new(_gfx: &Gfx, wide: i32, tall: i32) -> Result<Surface> { Ok(Surface { bits: vec![0; (wide * tall * 4) as usize], alpha: 255, wide, tall }) }
    pub fn pixels(&mut self) -> &mut [u8] { &mut self.bits }
    pub fn mirror(&mut self) {}
    pub fn copy_from(&mut self, _other: &mut Surface, _part: (i32, i32, i32, i32)) {}
    pub fn paint(&mut self, gfx: &Gfx, _zoom: f32, _clear: bool, draw: impl FnOnce(&Painter)) -> Result<()> { draw(&Painter { gfx }); Ok(()) }
    pub fn show(&self, window: Window, x: i32, y: i32, dirty: Option<(i32, i32, i32, i32)>) { crate::desk::blit(window, &self.bits, (self.wide, self.tall), (x, y), self.alpha, dirty); }
}

pub struct Painter<'a> { pub gfx: &'a Gfx }

impl Painter<'_> {
    pub fn solid(&self, _argb: u32) -> Brush { Brush }
    pub fn stops(&self, _from: Vector2, _to: Vector2, _colors: &[(f32, u32)]) -> Brush { Brush }
    pub fn glow(&self, _center: Vector2, _r: f32, _argb: u32) {}
    pub fn disc(&self, _x: f32, _y: f32, _r: f32, _argb: u32) {}
    pub fn ring(&self, _x: f32, _y: f32, _r: f32, _thick: f32, _argb: u32) {}
    pub fn line(&self, _a: Vector2, _b: Vector2, _thick: f32, _argb: u32) {}
    pub fn arc(&self, _from: Vector2, _to: Vector2, _r: f32, _thick: f32, _argb: u32) {}
    pub fn text(&self, x: f32, y: f32, text: &str, font: Font, argb: u32) { if let Ok(layout) = self.gfx.layout(text, font, 4000.0, 1000.0) { self.lay(x, y, &layout, argb); } }
    pub fn lay(&self, _x: f32, _y: f32, _layout: &Layout, _argb: u32) {}
    pub fn shape(&self, _steps: &[Step], _filled: bool) -> Shape { Shape }
    pub fn paint_shape(&self, _shape: &Shape, _brush: &Brush) {}
    pub fn outline(&self, _shape: &Shape, _thick: f32, _argb: u32, _round: bool) {}
    pub fn push_faded(&self, _r: Rect, _fade: &Brush) {}
    pub fn frame(&self, _r: Rect, _radius: [f32; 4]) -> Shape { Shape }
    pub fn fill(&self, _r: Rect, _radius: [f32; 4], _brush: &Brush) {}
    pub fn edge(&self, _r: Rect, _radius: [f32; 4], _thick: f32, _argb: u32) {}
    pub fn clip(&self, _r: Rect) {}
    pub fn unclip(&self) {}
    pub fn push(&self, _r: Rect, _shape: Option<&Shape>, _opacity: f32) {}
    pub fn pop(&self) {}
    pub fn picture(&self, _pixels: &[u8], _w: u32, _h: u32, _to: Rect) {}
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

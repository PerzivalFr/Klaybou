use std::cell::RefCell;
use std::collections::HashMap;
use windows::core::{w, Interface};
pub use windows::core::Result;
pub use windows::Win32::Foundation::HWND as Window;
use windows::Win32::Foundation::{BOOL, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Foundation::Numerics::Matrix3x2;

pub type Vector2 = D2D_POINT_2F;
pub type Brush = ID2D1Brush;

pub struct Shape(ID2D1Geometry);

#[derive(Clone)]
pub struct Layout(IDWriteTextLayout);

#[derive(Clone, Copy, Debug)]
pub enum Step { Move(Vector2), Line(Vector2), Curve(Vector2, Vector2, Vector2), Arc { to: Vector2, r: (f32, f32), large: bool, clockwise: bool }, Close }

impl Layout {
    pub fn resize(&self, wide: f32, tall: f32) { unsafe { let _ = self.0.SetMaxWidth(wide); let _ = self.0.SetMaxHeight(tall); } }

    pub fn size(&self) -> (f32, f32) {
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe { let _ = self.0.GetMetrics(&mut m); }
        (m.widthIncludingTrailingWhitespace, m.height)
    }

    pub fn caret(&self, place: u32) -> (f32, f32, f32) {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        unsafe { let _ = self.0.HitTestTextPosition(place, false, &mut x, &mut y, &mut m); }
        (x, y, if m.height > 0.0 { m.height } else { 19.0 })
    }

    pub fn under(&self, x: f32, y: f32) -> u32 {
        let (mut after, mut inside, mut m) = (BOOL(0), BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        unsafe { let _ = self.0.HitTestPoint(x, y, &mut after, &mut inside, &mut m); }
        m.textPosition + if after.as_bool() { m.length } else { 0 }
    }

    pub fn runs(&self, start: u32, length: u32) -> Vec<Rect> {
        let mut runs = vec![DWRITE_HIT_TEST_METRICS::default(); 400];
        let mut count = 0;
        if unsafe { self.0.HitTestTextRange(start, length, 0.0, 0.0, Some(&mut runs), &mut count) }.is_err() { return Vec::new(); }
        runs.iter().take(count as usize).map(|m| Rect { x: m.left, y: m.top, w: m.width, h: m.height }).collect()
    }
}

pub struct Gfx {
    factory: ID2D1Factory1,
    write: IDWriteFactory,
    formats: RefCell<HashMap<(u32, u32, u8, bool, u8), IDWriteTextFormat>>,
}

pub fn color(argb: u32) -> D2D1_COLOR_F {
    let part = |shift: u32| (argb >> shift & 255) as f32 / 255.0;
    D2D1_COLOR_F { r: part(16), g: part(8), b: part(0), a: part(24) }
}

pub fn at(x: f32, y: f32) -> Vector2 { Vector2 { x, y } }

impl Gfx {
    pub fn new() -> Result<Gfx> {
        unsafe {
            Ok(Gfx {
                factory: D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?,
                write: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
                formats: RefCell::new(HashMap::new()),
            })
        }
    }

    pub fn layout(&self, text: &str, font: Font, wide: f32, tall: f32) -> Result<Layout> {
        let mut formats = self.formats.borrow_mut();
        let key = font.key();
        if !formats.contains_key(&key) {
            let family = match font.face { Face::Text => w!("Segoe UI Variable Text"), Face::Title => w!("Segoe UI Variable Display"), Face::Code => w!("Cascadia Mono") };
            let weight = match font.weight { 0 => DWRITE_FONT_WEIGHT_NORMAL, 1 => DWRITE_FONT_WEIGHT_SEMI_BOLD, _ => DWRITE_FONT_WEIGHT_BOLD };
            unsafe {
                let format = self.write.CreateTextFormat(family, None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, font.size, w!("fr-fr"))?;
                format.SetWordWrapping(if font.wraps { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
                if font.line > 0.0 { format.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, font.line, font.line * 0.5 + font.size * 0.36)?; }
                let dots = self.write.CreateEllipsisTrimmingSign(&format)?;
                format.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 }, &dots)?;
                formats.insert(key, format);
            }
        }
        unsafe { self.write.CreateTextLayout(&text.encode_utf16().collect::<Vec<u16>>(), &formats[&key], wide, tall) }.map(Layout)
    }

    pub fn measure(&self, text: &str, font: Font) -> (f32, f32) { self.layout(text, font, 4000.0, 1000.0).map(|l| l.size()).unwrap_or_default() }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face { Text, Title, Code }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Font {
    pub face: Face,
    pub size: f32,
    pub weight: u8,
    pub wraps: bool,
    pub line: f32,
}

impl Font {
    pub const fn text(size: f32) -> Font { Font { face: Face::Text, size, weight: 0, wraps: false, line: 0.0 } }

    pub const fn bold(size: f32) -> Font { Font { face: Face::Text, size, weight: 1, wraps: false, line: 0.0 } }

    fn key(&self) -> (u32, u32, u8, bool, u8) { ((self.size * 100.0) as u32, (self.line * 100.0) as u32, self.weight, self.wraps, self.face as u8) }
}

pub struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    pub alpha: u8,
    bits: *mut u8,
    pub wide: i32,
    pub tall: i32,
    target: ID2D1DCRenderTarget,
}

impl Surface {
    pub fn new(gfx: &Gfx, wide: i32, tall: i32) -> Result<Surface> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: wide, biHeight: -tall, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let before = SelectObject(dc, bitmap);
            let target = gfx.factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            })?;
            Ok(Surface { dc, bitmap, before, alpha: 255, bits: bits as *mut u8, wide, tall, target })
        }
    }

    pub fn pixels(&mut self) -> &mut [u8] { unsafe { std::slice::from_raw_parts_mut(self.bits, (self.wide * self.tall * 4) as usize) } }

    pub fn mirror(&mut self) {
        let stride = (self.wide * 4) as usize;
        for row in self.pixels().chunks_exact_mut(stride) { let (mut a, mut b) = (0, stride - 4); while a < b { for k in 0..4 { row.swap(a + k, b + k); } a += 4; b -= 4; } }
    }

    pub fn copy_from(&mut self, other: &mut Surface, part: (i32, i32, i32, i32)) {
        let stride = (self.wide * 4) as usize;
        let (x0, y0, x1, y1) = (part.0.max(0) as usize, part.1.max(0) as usize, part.2.min(self.wide) as usize, part.3.min(self.tall) as usize);
        if x0 >= x1 { return; }
        let from = other.pixels();
        let to = self.pixels();
        for y in y0..y1 { to[y * stride + x0 * 4..y * stride + x1 * 4].copy_from_slice(&from[y * stride + x0 * 4..y * stride + x1 * 4]); }
    }

    pub fn paint(&mut self, gfx: &Gfx, zoom: f32, clear: bool, draw: impl FnOnce(&Painter)) -> Result<()> {
        unsafe {
            self.target.BindDC(self.dc, &RECT { left: 0, top: 0, right: self.wide, bottom: self.tall })?;
            self.target.BeginDraw();
            if clear { self.target.Clear(Some(&D2D1_COLOR_F::default())); }
            self.target.SetTransform(&Matrix3x2 { M11: zoom, M12: 0.0, M21: 0.0, M22: zoom, M31: 0.0, M32: 0.0 });
            self.target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            draw(&Painter { gfx, rt: self.target.cast()? });
            self.target.EndDraw(None, None)?;
            let _ = GdiFlush();
        }
        Ok(())
    }

    pub fn show(&self, window: Window, x: i32, y: i32, dirty: Option<(i32, i32, i32, i32)>) {
        let part = dirty.map(|d| RECT { left: d.0.max(0), top: d.1.max(0), right: d.2.min(self.wide), bottom: d.3.min(self.tall) });
        let (place, size, zero) = (POINT { x, y }, SIZE { cx: self.wide, cy: self.tall }, POINT::default());
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: self.alpha, AlphaFormat: AC_SRC_ALPHA as u8 };
        let info = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            pptDst: &place,
            psize: &size,
            hdcSrc: self.dc,
            pptSrc: &zero,
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: part.as_ref().map(|p| p as *const RECT).unwrap_or(std::ptr::null()),
            ..Default::default()
        };
        unsafe { let _ = UpdateLayeredWindowIndirect(window, &info); }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.before);
            let _ = DeleteObject(self.bitmap);
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct Painter<'a> {
    pub gfx: &'a Gfx,
    rt: ID2D1RenderTarget,
}

impl Painter<'_> {
    pub fn solid(&self, argb: u32) -> Brush { unsafe { self.rt.CreateSolidColorBrush(&color(argb), None).unwrap().cast().unwrap() } }

    pub fn stops(&self, from: Vector2, to: Vector2, colors: &[(f32, u32)]) -> Brush {
        unsafe {
            let stops: Vec<_> = colors.iter().map(|c| D2D1_GRADIENT_STOP { position: c.0, color: color(c.1) }).collect();
            let stops = self.rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).unwrap();
            self.rt.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: from, endPoint: to }, None, &stops).unwrap().cast().unwrap()
        }
    }

    pub fn glow(&self, center: Vector2, r: f32, argb: u32) {
        unsafe {
            let stops = [(0.0, argb), (1.0, argb & 0xFFFFFF)].map(|c| D2D1_GRADIENT_STOP { position: c.0, color: color(c.1) });
            let Ok(stops) = self.rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            if let Ok(brush) = self.rt.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center, gradientOriginOffset: at(0.0, 0.0), radiusX: r, radiusY: r }, None, &stops) { self.rt.FillEllipse(&D2D1_ELLIPSE { point: center, radiusX: r, radiusY: r }, &brush); }
        }
    }

    fn round(&self) -> ID2D1StrokeStyle {
        unsafe {
            let round = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, ..Default::default() };
            let factory: ID2D1Factory = self.gfx.factory.cast().unwrap();
            factory.CreateStrokeStyle(&round, None).unwrap()
        }
    }

    pub fn disc(&self, x: f32, y: f32, r: f32, argb: u32) {
        unsafe { self.rt.FillEllipse(&D2D1_ELLIPSE { point: at(x, y), radiusX: r, radiusY: r }, &self.solid(argb)); }
    }

    pub fn ring(&self, x: f32, y: f32, r: f32, thick: f32, argb: u32) {
        unsafe { self.rt.DrawEllipse(&D2D1_ELLIPSE { point: at(x, y), radiusX: r, radiusY: r }, &self.solid(argb), thick, None); }
    }

    pub fn line(&self, a: Vector2, b: Vector2, thick: f32, argb: u32) {
        unsafe { self.rt.DrawLine(a, b, &self.solid(argb), thick, &self.round()); }
    }

    pub fn arc(&self, from: Vector2, to: Vector2, r: f32, thick: f32, argb: u32) {
        unsafe {
            let path = self.gfx.factory.CreatePathGeometry().unwrap();
            let sink = path.Open().unwrap();
            sink.BeginFigure(from, D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddArc(&D2D1_ARC_SEGMENT { point: to, size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0, sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: D2D1_ARC_SIZE_SMALL });
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            sink.Close().unwrap();
            self.rt.DrawGeometry(&path, &self.solid(argb), thick, &self.round());
        }
    }

    pub fn text(&self, x: f32, y: f32, text: &str, font: Font, argb: u32) {
        if let Ok(layout) = self.gfx.layout(text, font, 4000.0, 1000.0) { self.lay(x, y, &layout, argb); }
    }

    pub fn lay(&self, x: f32, y: f32, layout: &Layout, argb: u32) {
        unsafe { self.rt.DrawTextLayout(at(x, y), &layout.0, &self.solid(argb), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT | D2D1_DRAW_TEXT_OPTIONS_CLIP); }
    }

    pub fn shape(&self, steps: &[Step], filled: bool) -> Shape {
        unsafe {
            let path = self.gfx.factory.CreatePathGeometry().unwrap();
            let sink = path.Open().unwrap();
            let mut open = false;
            for step in steps {
                match *step {
                    Step::Move(to) => { if open { sink.EndFigure(D2D1_FIGURE_END_OPEN); } sink.BeginFigure(to, if filled { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW }); open = true; }
                    Step::Line(to) => sink.AddLine(to),
                    Step::Curve(a, b, to) => sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: a, point2: b, point3: to }),
                    Step::Arc { to, r, large, clockwise } => sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: to, size: D2D_SIZE_F { width: r.0, height: r.1 }, rotationAngle: 0.0,
                        sweepDirection: if clockwise { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                        arcSize: if large { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                    }),
                    Step::Close => { if open { sink.EndFigure(D2D1_FIGURE_END_CLOSED); } open = false; }
                }
            }
            if open { sink.EndFigure(D2D1_FIGURE_END_OPEN); }
            sink.Close().unwrap();
            Shape(path.cast().unwrap())
        }
    }

    pub fn paint_shape(&self, shape: &Shape, brush: &Brush) { unsafe { self.rt.FillGeometry(&shape.0, brush, None); } }

    pub fn outline(&self, shape: &Shape, thick: f32, argb: u32, round: bool) {
        let ends = round.then(|| self.round());
        unsafe { self.rt.DrawGeometry(&shape.0, &self.solid(argb), thick, ends.as_ref()); }
    }

    pub fn push_faded(&self, r: Rect, fade: &Brush) {
        let layer = D2D1_LAYER_PARAMETERS { contentBounds: r.raw(), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity: 1.0, opacityBrush: std::mem::ManuallyDrop::new(Some(fade.clone())), ..Default::default() };
        unsafe { self.rt.PushLayer(&layer, None); }
        drop(std::mem::ManuallyDrop::into_inner(layer.opacityBrush));
    }

    pub fn frame(&self, r: Rect, radius: [f32; 4]) -> Shape {
        unsafe {
            let path = self.gfx.factory.CreatePathGeometry().unwrap();
            let sink = path.Open().unwrap();
            let most = r.w.min(r.h) / 2.0;
            let q = radius.map(|v| v.clamp(0.0, most.max(0.0)));
            let arc = |x: f32, y: f32, r: f32| sink.AddArc(&D2D1_ARC_SEGMENT { point: at(x, y), size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0, sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: D2D1_ARC_SIZE_SMALL });
            let (right, bottom) = (r.x + r.w, r.y + r.h);
            sink.BeginFigure(at(r.x + q[0], r.y), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(at(right - q[1], r.y));
            arc(right, r.y + q[1], q[1]);
            sink.AddLine(at(right, bottom - q[2]));
            arc(right - q[2], bottom, q[2]);
            sink.AddLine(at(r.x + q[3], bottom));
            arc(r.x, bottom - q[3], q[3]);
            sink.AddLine(at(r.x, r.y + q[0]));
            arc(r.x + q[0], r.y, q[0]);
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close().unwrap();
            Shape(path.cast().unwrap())
        }
    }

    pub fn fill(&self, r: Rect, radius: [f32; 4], brush: &Brush) {
        if r.w <= 0.0 || r.h <= 0.0 { return; }
        unsafe {
            if radius == [0.0; 4] { self.rt.FillRectangle(&r.raw(), brush); } else if radius.iter().all(|v| *v == radius[0]) {
                let q = radius[0].min(r.w / 2.0).min(r.h / 2.0);
                self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.raw(), radiusX: q, radiusY: q }, brush);
            } else { self.rt.FillGeometry(&self.frame(r, radius).0, brush, None); }
        }
    }

    pub fn edge(&self, r: Rect, radius: [f32; 4], thick: f32, argb: u32) {
        let inner = Rect { x: r.x + thick / 2.0, y: r.y + thick / 2.0, w: r.w - thick, h: r.h - thick };
        if inner.w <= 0.0 || inner.h <= 0.0 { return; }
        unsafe { self.rt.DrawGeometry(&self.frame(inner, radius.map(|v| (v - thick / 2.0).max(0.0))).0, &self.solid(argb), thick, None); }
    }

    pub fn clip(&self, r: Rect) { unsafe { self.rt.PushAxisAlignedClip(&r.raw(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); } }

    pub fn unclip(&self) { unsafe { self.rt.PopAxisAlignedClip(); } }

    pub fn push(&self, r: Rect, shape: Option<&Shape>, opacity: f32) {
        let layer = D2D1_LAYER_PARAMETERS { contentBounds: r.raw(), geometricMask: std::mem::ManuallyDrop::new(shape.map(|s| s.0.clone())), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity, ..Default::default() };
        unsafe { self.rt.PushLayer(&layer, None); }
        drop(std::mem::ManuallyDrop::into_inner(layer.geometricMask));
    }

    pub fn pop(&self) { unsafe { self.rt.PopLayer(); } }

    pub fn picture(&self, pixels: &[u8], w: u32, h: u32, to: Rect) {
        let mut m = Matrix3x2::default();
        unsafe { self.rt.GetTransform(&mut m); }
        let zoom = m.M11;
        let (wide, tall) = ((to.w * zoom).round().max(1.0), (to.h * zoom).round().max(1.0));
        let same = |a: f32, b: u32| (a - b as f32).abs() <= 1.0;
        if same(wide, w) && same(tall, h) {
            let at = |v: f32| (v * zoom).round() / zoom;
            return self.stamp(pixels, w, h, Rect { x: at(to.x), y: at(to.y), w: w as f32 / zoom, h: h as f32 / zoom });
        }
        if wide < w as f32 && w <= 512 { return self.picture(&crate::sprites::shrink(pixels, w as usize, h as usize, wide as usize, tall as usize), wide as u32, tall as u32, to); }
        self.stamp(pixels, w, h, to);
    }

    fn stamp(&self, pixels: &[u8], w: u32, h: u32, to: Rect) {
        unsafe {
            let props = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
            if let Ok(image) = self.rt.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(pixels.as_ptr() as *const _), w * 4, &props) {
                self.rt.DrawBitmap(&image, Some(&to.raw()), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl Rect {
    fn raw(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h } }

    pub fn has(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }

    pub fn meet(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        Rect { x, y, w: ((self.x + self.w).min(o.x + o.w) - x).max(0.0), h: ((self.y + self.h).min(o.y + o.h) - y).max(0.0) }
    }

    pub fn grown(&self, by: f32) -> Rect { Rect { x: self.x - by, y: self.y - by, w: self.w + 2.0 * by, h: self.h + 2.0 * by } }
}

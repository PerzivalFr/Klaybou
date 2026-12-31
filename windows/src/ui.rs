use crate::gfx::{at, Font, Gfx, Painter, Rect};
use crate::icons;
use crate::look::Look;
use crate::sessions::State;
use crate::editor::Editor;
use crate::feed::Shared;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use windows::core::Interface;
use windows::Win32::Graphics::Direct2D::ID2D1Brush;
use windows::Win32::Graphics::DirectWrite::IDWriteTextLayout;

pub struct Picture { pub pixels: Vec<u8>, pub w: u32, pub h: u32 }

#[derive(Clone, PartialEq, Debug)]
pub enum Paint {
    None,
    Solid(u32),
    Down(Vec<(f32, u32)>),
    Across(Vec<(f32, u32)>),
}

impl From<u32> for Paint { fn from(c: u32) -> Paint { if c >> 24 == 0 { Paint::None } else { Paint::Solid(c) } } }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place { Start, Middle, End, Fill }

#[derive(Clone)]
pub enum Kind {
    Column,
    Row,
    Wrap,
    Layer,
    Text { text: String, font: Font, color: u32, most: f32 },
    Icon { name: &'static str, size: f32, color: u32 },
    Mark(State),
    Picture(Option<Arc<Picture>>),
    Mascot,
    Scroll { id: &'static str, most: f32 },
    Slide { id: &'static str, value: f32, paint: Paint },
    Field { id: &'static str, text: String, color: u32 },
    #[allow(clippy::type_complexity)]
    Draw(Rc<dyn Fn(&Painter, Rect)>),
    Edit(Rc<RefCell<Editor>>),
    Shot(Arc<Shared>),
    Wave,
}

#[derive(Clone)]
pub struct El<A> {
    pub kind: Kind,
    pub kids: Vec<El<A>>,
    pub w: Option<f32>,
    pub h: Option<f32>,
    pub min_h: f32,
    pub min_w: f32,
    pub most_w: f32,
    pub gives: bool,
    pub margin: [f32; 4],
    pub pad: [f32; 4],
    pub bg: Paint,
    pub hover: Option<Paint>,
    pub radius: [f32; 4],
    pub border: Option<(f32, u32)>,
    pub line_top: Option<u32>,
    pub grow: f32,
    pub across: Place,
    pub down: Place,
    pub opacity: f32,
    pub act: Option<A>,
    pub hint: Option<A>,
    pub tip: Option<String>,
    pub rect: Rect,
    pub text: Option<IDWriteTextLayout>,
    pub size: (f32, f32),
}

impl<A: Clone> El<A> {
    pub fn new(kind: Kind) -> El<A> {
        El {
            kind, kids: Vec::new(), w: None, h: None, min_h: 0.0, min_w: 0.0, most_w: 0.0, gives: false, margin: [0.0; 4], pad: [0.0; 4], bg: Paint::None, hover: None, radius: [0.0; 4], border: None, line_top: None, grow: 0.0,
            across: Place::Fill, down: Place::Fill, opacity: 1.0, act: None, hint: None, tip: None, rect: Rect::default(), text: None, size: (0.0, 0.0),
        }
    }

    pub fn column(kids: Vec<El<A>>) -> El<A> { El { kids, ..El::new(Kind::Column) } }
    pub fn row(kids: Vec<El<A>>) -> El<A> { El { kids, ..El::new(Kind::Row) } }
    pub fn wrap(kids: Vec<El<A>>) -> El<A> { El { kids, ..El::new(Kind::Wrap) } }
    pub fn layer(kids: Vec<El<A>>) -> El<A> { El { kids, ..El::new(Kind::Layer) } }
    pub fn text(text: impl Into<String>, font: Font, color: u32) -> El<A> { El { down: Place::Middle, ..El::new(Kind::Text { text: text.into(), font, color, most: 0.0 }) } }
    pub fn icon(name: &'static str, size: f32, color: u32) -> El<A> { El { down: Place::Middle, across: Place::Middle, w: Some(size), h: Some(size), ..El::new(Kind::Icon { name, size, color }) } }
    pub fn mark(state: State) -> El<A> { El { down: Place::Middle, w: Some(14.0), h: Some(14.0), ..El::new(Kind::Mark(state)) } }
    pub fn picture(picture: Option<Arc<Picture>>, size: f32) -> El<A> { El { down: Place::Middle, across: Place::Middle, w: Some(size), h: Some(size), ..El::new(Kind::Picture(picture)) } }
    pub fn scroll(id: &'static str, most: f32, inside: El<A>) -> El<A> { El { kids: vec![inside], ..El::new(Kind::Scroll { id, most }) } }
    pub fn space(w: f32, h: f32) -> El<A> { El { w: Some(w), h: Some(h), ..El::column(vec![]) } }
    pub fn filler() -> El<A> { El { grow: 1.0, ..El::column(vec![]) } }

    pub fn wide(mut self, w: f32) -> Self { self.w = Some(w); self }
    pub fn tall(mut self, h: f32) -> Self { self.h = Some(h); self }
    pub fn least(mut self, h: f32) -> Self { self.min_h = h; self }
    pub fn at_most(mut self, w: f32) -> Self { self.most_w = w; self }
    pub fn gives(mut self) -> Self { self.gives = true; self }
    pub fn margin(mut self, left: f32, top: f32, right: f32, bottom: f32) -> Self { self.margin = [left, top, right, bottom]; self }
    pub fn pad(mut self, left: f32, top: f32, right: f32, bottom: f32) -> Self { self.pad = [left, top, right, bottom]; self }
    pub fn bg(mut self, paint: impl Into<Paint>) -> Self { self.bg = paint.into(); self }
    pub fn round(mut self, r: f32) -> Self { self.radius = [r; 4]; self }
    pub fn rounds(mut self, r: [f32; 4]) -> Self { self.radius = r; self }
    pub fn border(mut self, thick: f32, color: u32) -> Self { self.border = Some((thick, color)); self }
    pub fn line(mut self, color: u32) -> Self { self.line_top = Some(color); self }
    pub fn grow(mut self) -> Self { self.grow = 1.0; self }
    pub fn share(mut self, part: f32) -> Self { self.grow = part; self }
    pub fn across(mut self, place: Place) -> Self { self.across = place; self }
    pub fn down(mut self, place: Place) -> Self { self.down = place; self }
    pub fn fade(mut self, opacity: f32) -> Self { self.opacity = opacity; self }
    pub fn act(mut self, act: A) -> Self { self.act = Some(act); self }
    pub fn press(mut self, normal: impl Into<Paint>, hover: impl Into<Paint>, act: A) -> Self { self.bg = normal.into(); self.hover = Some(hover.into()); self.act = Some(act); self }
    pub fn hint(mut self, act: A) -> Self { self.hint = Some(act); self }
    pub fn tip(mut self, tip: impl Into<String>) -> Self { self.tip = Some(tip.into()); self }
    pub fn most(mut self, tall: f32) -> Self { if let Kind::Text { most, .. } = &mut self.kind { *most = tall; } self }

    fn outer(&self) -> (f32, f32) { (self.size.0 + self.margin[0] + self.margin[2], self.size.1 + self.margin[1] + self.margin[3]) }

    pub fn measure(&mut self, gfx: &Gfx, room: f32) -> (f32, f32) {
        let mut room = (self.w.unwrap_or(room - self.margin[0] - self.margin[2])).max(0.0);
        if self.most_w > 0.0 { room = room.min(self.most_w); }
        let edge = self.border.map(|b| b.0).unwrap_or(0.0);
        let inner = (room - self.pad[0] - self.pad[2] - 2.0 * edge).max(0.0);
        let (mut w, mut h) = (0.0f32, 0.0f32);
        match &self.kind {
            Kind::Text { text, font, most, .. } => {
                let wide = if font.wraps { inner } else { inner.max(1.0) };
                if let Ok(layout) = gfx.layout(text, *font, wide.max(1.0), if *most > 0.0 { *most } else { 4000.0 }) {
                    (w, h) = gfx.size(&layout);
                    w = w.min(wide).ceil();
                    if *most > 0.0 { h = h.min(*most); }
                    self.text = Some(layout);
                }
            }
            Kind::Row => {
                let mut left = inner;
                let mut parts = 0.0;
                for gives in [false, true] {
                    for kid in self.kids.iter_mut().filter(|k| k.gives == gives) {
                        if kid.grow > 0.0 { parts += kid.grow; continue; }
                        let (a, b) = kid.measure(gfx, left.max(0.0));
                        left -= a;
                        w += a;
                        h = h.max(b);
                    }
                }
                for kid in self.kids.iter_mut().filter(|k| k.grow > 0.0) {
                    let (a, b) = kid.measure(gfx, (left.max(0.0)) * kid.grow / parts);
                    w += a;
                    h = h.max(b);
                }
            }
            Kind::Wrap => {
                let (mut x, mut tallest) = (0.0f32, 0.0f32);
                for kid in &mut self.kids {
                    let (a, b) = kid.measure(gfx, inner);
                    if x > 0.0 && x + a > inner + 0.5 { h += tallest; x = 0.0; tallest = 0.0; }
                    x += a;
                    tallest = tallest.max(b);
                    w = w.max(x);
                }
                h += tallest;
            }
            Kind::Column | Kind::Layer | Kind::Scroll { .. } => {
                let stacked = matches!(self.kind, Kind::Column);
                for kid in &mut self.kids {
                    let (a, b) = kid.measure(gfx, inner);
                    w = w.max(a);
                    h = if stacked { h + b } else { h.max(b) };
                }
                if let Kind::Scroll { most, .. } = self.kind { if most > 0.0 { h = h.min(most); } }
            }
            Kind::Edit(editor) => { w = inner; h = editor.borrow_mut().fit(gfx, inner); }
            _ => {}
        }
        self.size = (self.w.unwrap_or(w + self.pad[0] + self.pad[2] + 2.0 * edge).max(self.min_w), self.h.unwrap_or(h + self.pad[1] + self.pad[3] + 2.0 * edge).max(self.min_h));
        self.outer()
    }

    pub fn place(&mut self, gfx: &Gfx, room: Rect, scrolls: &mut HashMap<&'static str, (f32, f32)>) {
        let free = Rect { x: room.x + self.margin[0], y: room.y + self.margin[1], w: room.w - self.margin[0] - self.margin[2], h: room.h - self.margin[1] - self.margin[3] };
        let fit = |place: Place, fixed: Option<f32>, size: f32, start: f32, length: f32| {
            let size = if place == Place::Fill && fixed.is_none() { length } else { size };
            (start + match place { Place::Middle => (length - size) / 2.0, Place::End => length - size, Place::Fill if fixed.is_some() => (length - size) / 2.0, _ => 0.0 }, size)
        };
        let (x, w) = fit(self.across, self.w, self.size.0, free.x, free.w);
        let (y, h) = fit(self.down, self.h, self.size.1, free.y, free.h);
        self.rect = Rect { x, y, w, h };
        let edge = self.border.map(|b| b.0).unwrap_or(0.0);
        let inner = Rect { x: x + self.pad[0] + edge, y: y + self.pad[1] + edge, w: w - self.pad[0] - self.pad[2] - 2.0 * edge, h: h - self.pad[1] - self.pad[3] - 2.0 * edge };
        match self.kind {
            Kind::Column => {
                let taken: f32 = self.kids.iter().map(|k| k.outer().1).sum();
                let parts: f32 = self.kids.iter().map(|k| k.grow).sum();
                let spare = (inner.h - taken).max(0.0);
                let shrinks = parts > 0.0 && inner.h < taken;
                let mut at = inner.y;
                for kid in &mut self.kids {
                    let mut tall = kid.outer().1;
                    if kid.grow > 0.0 { tall = if shrinks { (inner.h - taken + tall).max(0.0) } else { tall + spare * kid.grow / parts }; }
                    kid.place(gfx, Rect { x: inner.x, y: at, w: inner.w, h: tall }, scrolls);
                    at += tall;
                }
            }
            Kind::Row => {
                let fixed: f32 = self.kids.iter().filter(|k| k.grow == 0.0).map(|k| k.outer().0).sum();
                let parts: f32 = self.kids.iter().map(|k| k.grow).sum();
                let mut at = inner.x;
                for kid in &mut self.kids {
                    let wide = if kid.grow > 0.0 { (inner.w - fixed).max(0.0) * kid.grow / parts } else { kid.outer().0 };
                    if kid.grow > 0.0 { kid.measure(gfx, wide); }
                    kid.place(gfx, Rect { x: at, y: inner.y, w: wide, h: inner.h }, scrolls);
                    at += wide;
                }
            }
            Kind::Wrap => {
                let (mut dx, mut dy, mut tallest) = (0.0f32, 0.0f32, 0.0f32);
                for kid in &mut self.kids {
                    let (a, b) = kid.outer();
                    if dx > 0.0 && dx + a > inner.w + 0.5 { dy += tallest; dx = 0.0; tallest = 0.0; }
                    kid.place(gfx, Rect { x: inner.x + dx, y: inner.y + dy, w: a, h: b }, scrolls);
                    dx += a;
                    tallest = tallest.max(b);
                }
            }
            Kind::Layer => for kid in &mut self.kids { kid.place(gfx, inner, scrolls); },
            Kind::Scroll { id, .. } => {
                let kid = &mut self.kids[0];
                let tall = kid.outer().1.max(inner.h);
                let slot = scrolls.entry(id).or_insert((0.0, 0.0));
                slot.1 = (tall - inner.h).max(0.0);
                slot.0 = slot.0.clamp(0.0, slot.1);
                let back = slot.0;
                kid.place(gfx, Rect { x: inner.x, y: inner.y - back, w: inner.w, h: tall }, scrolls);
            }
            Kind::Text { font, .. } => {
                if let Some(layout) = &self.text { unsafe { let _ = layout.SetMaxWidth(if font.wraps { inner.w.max(1.0) } else { inner.w.max(1.0) + 0.5 }); let _ = layout.SetMaxHeight(inner.h.max(1.0) + 1.0); } }
            }
            _ => {}
        }
    }

    pub fn paint(&self, g: &Painter, look: &Look, seen: Rect, over: Option<(f32, f32)>, scrolls: &HashMap<&'static str, (f32, f32)>, focus: &str) {
        let r = self.rect;
        if r.meet(&seen.grown(30.0)).h <= 0.0 { return; }
        if self.opacity < 1.0 { g.push(r, None, self.opacity); }
        let hovered = self.hover.is_some() && over.is_some_and(|(x, y)| r.has(x, y) && seen.has(x, y));
        if let Some(brush) = brush(g, if hovered { self.hover.as_ref().unwrap() } else { &self.bg }, r) { g.fill(r, self.radius, &brush); }
        if let Some((thick, color)) = self.border { if color >> 24 > 0 { g.edge(r, self.radius, thick, color); } }
        if let Some(color) = self.line_top { g.fill(Rect { h: 1.0, ..r }, [0.0; 4], &g.solid(color).cast().unwrap()); }
        match &self.kind {
            Kind::Text { color, .. } => if let Some(layout) = &self.text { g.lay(r.x + self.pad[0], r.y + self.pad[1], layout, *color); },
            Kind::Icon { name, size, color } => icons::draw(g, name, r.x, r.y, *size, *color),
            Kind::Picture(Some(p)) if self.radius[0] > 0.0 => {
                let shape = g.frame(r, self.radius).cast().unwrap();
                g.push(r, Some(&shape), 1.0);
                g.picture(&p.pixels, p.w, p.h, r);
                g.pop();
            }
            Kind::Picture(Some(p)) => g.picture(&p.pixels, p.w, p.h, r),
            Kind::Draw(draw) => draw(g, r),
            Kind::Edit(editor) => editor.borrow().paint(g, look, r),
            Kind::Shot(item) => if let Some(p) = item.shown() {
                let shape = g.frame(r, [look.corner(12.0).min(12.0); 4]).cast().unwrap();
                g.push(r, Some(&shape), 1.0);
                g.picture(&p.pixels, p.w, p.h, r);
                g.pop();
            },
            Kind::Slide { value, paint, .. } => {
                let track = Rect { x: r.x, y: r.y + 7.0, w: r.w, h: 12.0 };
                if let Some(b) = brush(g, paint, track) { g.fill(track, [6.0; 4], &b); }
                let x = r.x + value * (r.w - 18.0) + 9.0;
                g.disc(x, r.y + 13.0, 9.0, 0xFFFFFFFF);
                g.ring(x, r.y + 13.0, 8.5, 1.0, 0x55000000);
            }
            Kind::Field { id, text, color } => {
                let font = Font::text(14.0);
                let (w, h) = g.gfx.measure(text, font);
                let y = r.y + (r.h - h) / 2.0;
                g.clip(r);
                let back = (w + 4.0 - r.w).max(0.0);
                g.text(r.x - back, y, text, font, *color);
                if focus == *id { g.fill(Rect { x: r.x - back + w + 1.0, y, w: 1.5, h }, [0.0; 4], &g.solid(*color).cast().unwrap()); }
                g.unclip();
            }
            Kind::Scroll { id, .. } => {
                let inside = r.meet(&seen);
                g.clip(r);
                for kid in &self.kids { kid.paint(g, look, inside, over, scrolls, focus); }
                g.unclip();
                if let Some((at, most)) = scrolls.get(id).filter(|s| s.1 > 0.5) {
                    let tall = (r.h * r.h / (r.h + most)).max(28.0);
                    let y = r.y + (r.h - tall) * at / most;
                    g.fill(Rect { x: r.x + r.w - 7.0, y, w: 5.0, h: tall }, [2.5; 4], &g.solid(crate::look::veil(look.text, 0x40)).cast().unwrap());
                }
            }
            _ => {}
        }
        if !matches!(self.kind, Kind::Scroll { .. }) { for kid in &self.kids { kid.paint(g, look, seen, over, scrolls, focus); } }
        if self.opacity < 1.0 { g.pop(); }
    }

    pub fn find<'a, T>(&'a self, x: f32, y: f32, ask: &dyn Fn(&'a El<A>) -> Option<T>) -> Option<T> {
        if matches!(self.kind, Kind::Scroll { .. }) && !self.rect.has(x, y) { return None; }
        for kid in self.kids.iter().rev() { if let Some(found) = kid.find(x, y, ask) { return Some(found); } }
        if self.rect.has(x, y) { ask(self) } else { None }
    }

    pub fn each<'a>(&'a self, seen: Rect, visit: &mut dyn FnMut(&'a El<A>, Rect)) {
        visit(self, seen);
        let seen = if matches!(self.kind, Kind::Scroll { .. }) { seen.meet(&self.rect) } else { seen };
        for kid in &self.kids { kid.each(seen, visit); }
    }
}

pub fn brush(g: &Painter, paint: &Paint, r: Rect) -> Option<ID2D1Brush> {
    match paint {
        Paint::None => None,
        Paint::Solid(c) => g.solid(*c).cast().ok(),
        Paint::Down(stops) => g.stops(at(0.0, r.y), at(0.0, r.y + r.h), stops).cast().ok(),
        Paint::Across(stops) => g.stops(at(r.x, 0.0), at(r.x + r.w, 0.0), stops).cast().ok(),
    }
}

pub struct Kit<'a> { pub look: &'a Look }

impl Kit<'_> {
    #[allow(clippy::too_many_arguments)]
    pub fn button<A: Clone>(&self, icon: Option<&'static str>, text: &str, ink: u32, normal: u32, hover: u32, act: A) -> El<A> {
        let mut row = Vec::new();
        if let Some(name) = icon { row.push(El::icon(name, 17.0, ink).margin(0.0, 0.0, 8.0, 0.0)); }
        row.push(El::text(text, Font::bold(13.5), ink));
        El::row(row).tall(36.0).round(self.look.corner(10.0)).pad(15.0, 0.0, 15.0, 1.0).down(Place::Middle).across(Place::Start).press(normal, hover, act)
    }

    pub fn cap<A: Clone>(&self, mut button: El<A>, key: &str) -> El<A> {
        if key.is_empty() { return button; }
        let ink = button.kids.iter().rev().find_map(|k| if let Kind::Text { color, .. } = k.kind { Some(color) } else { None }).unwrap_or(self.look.text);
        let mut cap = El::row(vec![El::filler(), El::text(key, Font::bold(11.5), ink), El::filler()]).pad(4.0, 0.0, 4.0, 0.0).border(1.0, ink).round(self.look.corner(5.0)).margin(9.0, 1.0, -4.0, 0.0).down(Place::Middle).fade(0.75);
        cap.min_w = 19.0;
        button.kids.push(cap);
        button
    }

    pub fn plain<A: Clone>(&self, icon: Option<&'static str>, text: &str, act: A) -> El<A> { self.button(icon, text, self.look.text, self.look.glass, self.look.glass_hover, act) }

    pub fn main<A: Clone>(&self, icon: Option<&'static str>, text: &str, act: A) -> El<A> { self.button(icon, text, self.look.ink, self.look.clay_fill, self.look.clay_hover, act) }

    pub fn quiet<A: Clone>(&self, text: &str, act: A) -> El<A> { self.button(None, text, self.look.soft, 0, self.look.glass, act).pad(10.0, 0.0, 10.0, 1.0) }

    pub fn tool<A: Clone>(&self, icon: &'static str, tip: &str, filled: bool, act: A) -> El<A> {
        El::layer(vec![El::icon(icon, 18.0, if filled { self.look.text } else { self.look.soft })]).wide(36.0).tall(36.0).round(self.look.corner(10.0)).down(Place::Middle)
            .press(if filled { self.look.glass } else { 0 }, if filled { self.look.glass_hover } else { self.look.glass }, act).tip(tip)
    }

    pub fn chip<A: Clone>(&self, text: &str, chosen: bool, act: A) -> El<A> {
        El::row(vec![El::text(text, Font::text(13.0), if chosen { self.look.surface } else { self.look.text })]).tall(32.0).round(self.look.corner(9.0)).pad(13.0, 0.0, 13.0, 1.0).margin(0.0, 0.0, 6.0, 6.0)
            .press(if chosen { self.look.text } else { self.look.glass }, if chosen { self.look.text } else { self.look.glass_hover }, act)
    }

    pub fn segment<A: Clone>(&self, choices: Vec<(String, bool, A)>) -> El<A> {
        El::row(choices.into_iter().map(|(name, on, act)| {
            El::row(vec![El::text(name, Font::bold(13.0), if on { self.look.text } else { self.look.soft })]).tall(30.0).round(self.look.corner(8.0)).pad(13.0, 0.0, 13.0, 1.0)
                .press(if on { self.look.chosen } else { 0 }, if on { self.look.chosen } else { self.look.glass }, act)
        }).collect()).tall(34.0).pad(2.0, 2.0, 2.0, 2.0).round(self.look.corner(10.0)).bg(self.look.glass).down(Place::Middle).across(Place::Start)
    }

    pub fn toggle<A: Clone>(&self, on: bool, act: A) -> El<A> {
        let knob = El::space(18.0, 18.0).round(self.look.corner(9.0)).bg(if on { self.look.ink } else { 0xFFFFFFFF }).across(if on { Place::End } else { Place::Start }).down(Place::Middle).margin(3.0, 0.0, 3.0, 0.0);
        El::layer(vec![knob]).wide(40.0).tall(24.0).round(self.look.corner(12.0)).down(Place::Middle).press(if on { self.look.clay_fill } else { self.look.idle }, if on { self.look.clay_hover } else { self.look.muted }, act)
    }
}

use crate::act::{Act, Context};
use crate::gfx::{Gfx, Painter, Rect, Surface};
use crate::sprites::{Gallery, Sprites};
use crate::ui::{El, Kind};
use crate::view::Mascot;
use crate::{pages, prompt, tokens};
use std::collections::HashMap;
use windows::core::Interface;
use windows::Win32::Foundation::HWND;

pub const MARGIN: f32 = 20.0;
pub const LEAST: (f32, f32) = (960.0, 672.0);

pub enum Page { Settings(pages::State), Tokens(tokens::State), Prompt(prompt::State) }

pub struct Dialog {
    pub window: HWND,
    pub page: Page,
    pub size: (f32, f32),
    pub at: (i32, i32),
    zoom: f32,
    base: Surface,
    front: Surface,
    pub tree: El<Act>,
    pub scrolls: HashMap<&'static str, (f32, f32)>,
    pub over: Option<(f32, f32)>,
    pub focus: &'static str,
    pub sliding: Option<(&'static str, Rect)>,
    pub grabbed: Option<(i32, i32, i32, i32, usize)>,
    pub sprites: Sprites,
    pub hero: Mascot,
    pub gallery: Gallery,
    pub stale: bool,
}

impl Dialog {
    #[allow(clippy::too_many_arguments)]
    pub fn new(gfx: &Gfx, window: HWND, page: Page, size: (f32, f32), at: (i32, i32), zoom: f32, sprites: Sprites, flat: bool, gallery: Gallery) -> windows::core::Result<Dialog> {
        let clip = match &page { Page::Settings(_) => "wave", Page::Tokens(_) => crate::levels::SEARCHING, Page::Prompt(p) => match p.kind { prompt::Asked::Install => "wave", prompt::Asked::Tell => "work", _ => "talk" } };
        let (base, front) = surfaces(gfx, size, zoom)?;
        Ok(Dialog { window, page, size, at, zoom, base, front, tree: El::row(vec![]), scrolls: HashMap::new(), over: None, focus: "", sliding: None, grabbed: None, sprites, hero: Mascot::new(flat, clip), gallery, stale: true })
    }

    pub fn front(&self) -> &Surface { &self.front }
    pub fn pixels(&mut self) -> &[u8] { self.front.pixels() }

    pub fn resize(&mut self, gfx: &Gfx, size: (f32, f32)) {
        let size = (size.0.max(LEAST.0 + 2.0 * MARGIN), size.1.max(LEAST.1 + 2.0 * MARGIN));
        if size == self.size { return; }
        if let Ok((a, b)) = surfaces(gfx, size, self.zoom) { (self.base, self.front, self.size) = (a, b, size); }
    }

    fn inner(&self) -> Rect { Rect { x: MARGIN, y: MARGIN, w: self.size.0 - 2.0 * MARGIN, h: self.size.1 - 2.0 * MARGIN } }

    pub fn build(&mut self, c: &mut Context) {
        let r = self.inner();
        let mut c = Context { settings: c.settings, look: c.look, say: c.say, gfx: c.gfx, zoom: c.zoom, logos: c.logos, gallery: Some(&mut self.gallery), hears: c.hears, newer: c.newer };
        self.tree = match &self.page { Page::Settings(s) => pages::build(s, &mut c), Page::Tokens(s) => tokens::build(s, &mut c, r.w, r.h), Page::Prompt(s) => prompt::build(s, &c) };
        if matches!(self.page, Page::Prompt(_)) {
            let (w, h) = self.tree.measure(c.gfx, 900.0);
            let size = (w + 2.0 * MARGIN, h + 2.0 * MARGIN);
            if size != self.size { if let Ok((a, b)) = surfaces(c.gfx, size, self.zoom) { let old = (self.front.wide, self.front.tall); (self.base, self.front, self.size) = (a, b, size); self.at = (self.at.0 + (old.0 - self.front.wide) / 2, self.at.1 + (old.1 - self.front.tall) / 2); } }
        }
        let r = Rect { x: MARGIN, y: MARGIN, w: self.size.0 - 2.0 * MARGIN, h: self.size.1 - 2.0 * MARGIN };
        self.tree.measure(c.gfx, r.w);
        self.tree.place(c.gfx, r, &mut self.scrolls);
        self.stale = true;
    }

    fn hero_place(&self) -> Option<(Rect, Rect)> {
        let mut found = None;
        self.tree.each(self.inner(), &mut |e, seen| if matches!(e.kind, Kind::Mascot) { found = Some((e.rect, seen)); });
        found
    }

    pub fn on_hero(&self, x: f32, y: f32) -> bool { matches!(self.page, Page::Settings(_)) && self.hero_place().is_some_and(|(r, seen)| r.meet(&seen).grown(-18.0).has(x, y)) }

    pub fn moves(&self) -> bool { self.hero_place().is_some_and(|(r, seen)| r.meet(&seen).h > 0.0) }

    pub fn tick(&mut self, seconds: f64, c: &Context) -> Option<Option<(i32, i32, i32, i32)>> {
        let place = self.hero_place().filter(|(r, seen)| r.meet(seen).h > 0.0);
        let fresh = place.is_some() && self.hero.tick(&mut self.sprites, seconds);
        if !self.stale && !fresh { return None; }
        let whole = self.stale;
        if whole { self.stale = false; self.draw(c); }
        let z = self.zoom;
        let mut dirty = (0, 0, self.front.wide, self.front.tall);
        if let (false, Some((r, _))) = (whole, place) { dirty = ((r.x * z).floor() as i32, (r.y * z).floor() as i32, ((r.x + r.w) * z).ceil() as i32, ((r.y + r.h) * z).ceil() as i32); }
        self.front.copy_from(&mut self.base, dirty);
        if let Some((r, seen)) = place { let r = Rect { x: (r.x * z).round() / z, y: (r.y * z).round() / z, ..r }; self.hero.draw(r, z, r.meet(&seen), &mut self.front); }
        Some(if whole { None } else { Some(dirty) })
    }

    fn draw(&mut self, c: &Context) {
        let r = self.inner();
        let (tree, over, scrolls, focus) = (&self.tree, self.over, &self.scrolls, self.focus);
        let round = [c.look.corner(18.0); 4];
        let _ = self.base.paint(c.gfx, self.zoom, true, |g: &Painter| {
            for i in 0..14 {
                let by = (14 - i) as f32 * 1.25;
                g.fill(Rect { y: r.y + 3.0, ..r }.grown(by), [round[0] + by; 4], &g.solid((3 + i / 4) << 24).cast().unwrap());
            }
            g.fill(r, round, &g.solid(c.look.surface).cast().unwrap());
            let shape = g.frame(r, round).cast().unwrap();
            g.push(r, Some(&shape), 1.0);
            tree.paint(g, c.look, r, over, scrolls, focus);
            g.pop();
            g.edge(r, round, 1.0, c.look.rim);
        });
    }

    pub fn inside(&self, x: f32, y: f32) -> bool { self.inner().has(x, y) }

    pub fn edge(&self, x: f32, y: f32) -> usize {
        let r = self.inner();
        let near = |a: f32, b: f32| (a - b).abs() < 5.0;
        if !r.grown(5.0).has(x, y) || matches!(self.page, Page::Prompt(_)) { return 0; }
        near(x, r.x) as usize | (near(x, r.x + r.w) as usize) << 1 | (near(y, r.y) as usize) << 2 | (near(y, r.y + r.h) as usize) << 3
    }

    pub fn hover(&mut self, over: Option<(f32, f32)>) -> Option<Act> {
        let spot = |t: &El<Act>, p: Option<(f32, f32)>| p.and_then(|(x, y)| t.find(x, y, &|e| e.hover.is_some().then_some(e.rect)));
        let (before, after) = (spot(&self.tree, self.over), spot(&self.tree, over));
        self.over = over;
        if before != after { self.stale = true; }
        over.and_then(|(x, y)| self.tree.find(x, y, &|e| e.hint.clone()))
    }

    pub fn wheel(&mut self, x: f32, y: f32, by: f32, c: &Context) {
        let id = self.tree.find(x, y, &|e| if let Kind::Scroll { id, .. } = e.kind { Some(id) } else { None });
        if let Some(slot) = id.and_then(|id| self.scrolls.get_mut(id)) {
            slot.0 = (slot.0 - by).clamp(0.0, slot.1);
            let r = self.inner();
            self.tree.place(c.gfx, r, &mut self.scrolls);
            self.stale = true;
        }
    }

    pub fn slide(&self, x: f32, y: f32) -> Option<(&'static str, Rect)> { self.tree.find(x, y, &|e| if let Kind::Slide { id, .. } = e.kind { Some((id, e.rect)) } else { None }) }

    pub fn slide_value(&self, wanted: &str) -> f32 {
        let mut found = 0.0;
        self.tree.each(self.inner(), &mut |e, _| if let Kind::Slide { id, value, .. } = &e.kind { if *id == wanted { found = *value; } });
        found
    }
}

fn surfaces(gfx: &Gfx, size: (f32, f32), zoom: f32) -> windows::core::Result<(Surface, Surface)> {
    let (w, h) = ((size.0 * zoom).ceil() as i32, (size.1 * zoom).ceil() as i32);
    Ok((Surface::new(gfx, w, h)?, Surface::new(gfx, w, h)?))
}

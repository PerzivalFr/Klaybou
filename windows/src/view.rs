use crate::act::{Act, Context};
use crate::actor::Actor;
use crate::cards::{self, Card, Room, What, STRIP};
use crate::editor::Editor;
use crate::gfx::{at, Font, Gfx, Painter, Rect, Surface};
use crate::gauges;
use crate::limits::Limit;
use crate::look::Look;
use crate::sessions::{now, Session, State};
use crate::settings::{Settings, Spot};
use crate::sprites::{Sprites, Strip};
use crate::ui::{El, Kind, Kit, Place};
use crate::usage::{money, short, Today};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use windows::core::Interface;
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;

const FULL: (f32, f32) = (1040.0, 920.0);
const SMALL: (f32, f32) = (640.0, 82.0);
const FOLDED: f32 = 50.0;
const BAR: f32 = 46.0;
const TALL_BAR: f32 = 92.0;
const STAGE: f32 = 150.0;
const ROW: f32 = 50.0;
const EAR: f32 = 12.0;
const SHADE: f32 = 32.0;
const CORNER_GAP: f32 = 24.0;
const ROOM: [f32; 3] = [14.0, 36.0, 150.0];
const GAP: [f32; 3] = [8.0, 18.0, 34.0];
const CARD_WIDE: [f32; 3] = [680.0, 800.0, 960.0];
const FREE_WIDE: [f32; 3] = [560.0, 640.0, 760.0];
const FLOAT_GAP: f32 = 18.0;
const BARS: usize = 25;
const SPLIT_WIDE: [f32; 3] = [720.0, 800.0, 960.0];
const LIST_WIDE: [f32; 3] = [460.0, 540.0, 680.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edge { Top, Bottom, Left, Right, Float }

pub fn edge_of(spot: Spot) -> Edge {
    match spot { Spot::Free => Edge::Float, Spot::Left => Edge::Left, Spot::Right => Edge::Right, Spot::BottomLeft | Spot::Bottom | Spot::BottomRight => Edge::Bottom, _ => Edge::Top }
}

pub struct Spring { pub value: f32, pub target: f32, speed: f32 }

impl Spring {
    fn new(value: f32) -> Spring { Spring { value, target: value, speed: 0.0 } }

    fn resting(&self) -> bool { (self.value - self.target).abs() < 0.2 && self.speed.abs() < 2.0 }

    fn tick(&mut self, seconds: f64, flat: bool) {
        let mut left = seconds as f32;
        while left > 0.0 && !flat {
            let step = left.min(0.004);
            self.speed += ((self.target - self.value) * 300.0 - self.speed * 27.0) * step;
            self.value += self.speed * step;
            left -= 0.004;
        }
        if flat || self.resting() { self.value = self.target; self.speed = 0.0; }
    }
}

pub struct Mascot {
    clips: Vec<String>,
    clip: usize,
    time: f64,
    frame: Option<(Arc<Strip>, usize)>,
    flat: bool,
}

impl Mascot {
    pub fn new(flat: bool, clip: &str) -> Mascot { Mascot { clips: vec![clip.into()], clip: 0, time: 0.0, frame: None, flat } }

    pub fn rate(&self) -> f64 {
        let clip = self.clips[self.clip].as_str();
        let level = crate::levels::has(clip);
        if self.flat { return if clip == "walk" { 5.0 } else if level || ["work", "wave", "talk"].contains(&clip) { 2.0 } else { 0.0 }; }
        if clip == "sleep" { 12.0 } else if level { 30.0 } else { 24.0 }
    }

    pub fn settled(&self) -> bool { self.clip == self.clips.len() - 1 }

    pub fn play(&mut self, sprites: &mut Sprites, next: &[&str]) {
        self.clips = if self.flat { vec![next[next.len() - 1].into()] } else { next.iter().map(|n| n.to_string()).collect() };
        self.clip = 0;
        self.time = 0.0;
        for later in self.clips.iter().skip(1) { sprites.ready(later); }
        self.tick(sprites, 0.0);
    }

    pub fn tick(&mut self, sprites: &mut Sprites, seconds: f64) -> bool {
        let Some(mut strip) = sprites.ready(&self.clips[self.clip]) else { return false };
        self.time += seconds;
        while !self.settled() && (self.time * self.rate() + 0.001) as usize >= strip.len() {
            self.time -= strip.len() as f64 / self.rate();
            self.clip += 1;
            match sprites.ready(&self.clips[self.clip]) { Some(s) => strip = s, None => return false }
        }
        let index = (self.time * self.rate() + 0.001) as usize % strip.len();
        let same = self.frame.as_ref().is_some_and(|(s, i)| Arc::ptr_eq(s, &strip) && *i == index);
        self.frame = Some((strip, index));
        !same
    }

    pub fn seen(&self) -> bool { self.frame.is_some() }

    pub fn draw(&self, r: Rect, zoom: f32, clip: Rect, onto: &mut Surface) {
        let Some((strip, index)) = &self.frame else { return };
        let (stride, tall) = (onto.wide as usize, onto.tall);
        let cut = (((clip.x * zoom).ceil() as i32).max(0), ((clip.y * zoom).ceil() as i32).max(0), (((clip.x + clip.w) * zoom).floor() as i32).min(onto.wide), (((clip.y + clip.h) * zoom).floor() as i32).min(tall));
        strip.draw(*index, r.x * zoom, r.y * zoom, r.w * zoom, onto.pixels(), stride, cut);
    }
}

fn settled(r: Rect, side: f32, zoom: f32) -> Rect {
    if (r.w * zoom - side).abs() > 1.5 { return r; }
    Rect { x: (r.x * zoom).round() / zoom, y: (r.y * zoom).round() / zoom, w: side / zoom, h: side / zoom }
}

pub struct Scene { sprites: Sprites, found: Option<Arc<Strip>> }

impl Scene {
    pub fn of(s: &Settings, side: f32) -> Option<Scene> { crate::sprites::Wardrobe::backdrop(s).map(|w| Scene { sprites: Sprites::new(w, side.ceil() as usize), found: None }) }

    pub fn arrives(&mut self) -> bool { if self.found.is_some() { return false; } self.found = self.sprites.ready("decor"); self.found.is_some() }

    pub fn draw(&self, hero: Rect, zoom: f32, clip: Rect, onto: &mut Surface) { if let Some(strip) = &self.found { Mascot { clips: Vec::new(), clip: 0, time: 0.0, frame: Some((strip.clone(), 0)), flat: true }.draw(settled(crate::sprites::around(hero), strip.side(), zoom), zoom, clip, onto); } }
}

struct Wave { levels: [f32; BARS], by_app: [bool; BARS], current: f32, clock: f32, time: f32 }

impl Wave {
    fn tick(&mut self, seconds: f32, level: f32, by_app: bool) {
        self.time += seconds;
        self.clock += seconds;
        self.current += (level - self.current) * (seconds * 14.0).min(1.0);
        while self.clock > 0.05 {
            self.clock -= 0.05;
            self.levels.rotate_left(1);
            self.by_app.rotate_left(1);
            self.levels[BARS - 1] = self.current * (0.62 + 0.38 * (self.time * 23.0).sin());
            self.by_app[BARS - 1] = by_app;
        }
    }

    fn draw(&self, g: &Painter, look: &Look, r: Rect) {
        for i in 0..BARS {
            let h = 3.0 + (r.h - 3.0) * self.levels[i].clamp(0.0, 1.0);
            let ink = if self.by_app[i] { look.clay } else { look.text };
            let strength = (255.0 * (0.35 + 0.65 * i as f32 / (BARS - 1) as f32)) as u32;
            g.fill(Rect { x: r.x + i as f32 * 6.0, y: r.y + (r.h - h) / 2.0, w: 3.0, h }, [1.5; 4], &g.solid(strength << 24 | ink & 0xFFFFFF).cast().unwrap());
        }
    }
}

pub struct View {
    zoom: f32,
    base: Surface,
    front: Surface,
    room: (f32, f32),
    width: Spring,
    height: Spring,
    head: Spring,
    radius: Spring,
    hero_x: Spring,
    hero_y: Spring,
    hero_size: Spring,
    actor: Actor,
    scene: Option<Scene>,
    staged: bool,
    header: El<Act>,
    body: Option<El<Act>>,
    body_size: (f32, f32),
    fade: f32,
    leaving: f32,
    scrolls: HashMap<&'static str, (f32, f32)>,
    over: Option<(f32, f32)>,
    pub expanded: bool,
    pub touched: f64,
    card: Option<Card>,
    newest: String,
    sessions: Vec<Session>,
    today: Today,
    limits: Vec<Limit>,
    pub editor: Rc<RefCell<Editor>>,
    wave: Option<Wave>,
    pub floats: (bool, f32),
    pub music: bool,
    reel: u64,
    key: String,
    shape: String,
    time: f64,
    stale: bool,
}

impl View {
    pub fn new(gfx: &Gfx, zoom: f32, flat: bool) -> windows::core::Result<View> {
        let make = || Surface::new(gfx, (SMALL.0 * zoom).ceil() as i32, (SMALL.1 * zoom).ceil() as i32);
        Ok(View {
            zoom, base: make()?, front: make()?, room: SMALL, width: Spring::new(180.0), height: Spring::new(FOLDED), head: Spring::new(FOLDED), radius: Spring::new(18.0), hero_x: Spring::new(16.0), hero_y: Spring::new(-3.0), hero_size: Spring::new(50.0),
            actor: Actor::new(flat), scene: None, staged: false, header: El::row(vec![]), body: None, body_size: (0.0, 0.0), fade: 1.0, leaving: 0.0, scrolls: HashMap::new(), over: None, expanded: false, touched: 0.0, card: None, newest: String::new(), sessions: Vec::new(), today: Today::default(), limits: Vec::new(), editor: Rc::default(), wave: None, floats: (false, 1.0), music: false, reel: 0,
            key: "?".into(), shape: String::new(), time: 0.0, stale: true,
        })
    }

    pub fn follow(&mut self, before: &View) {
        self.expanded = before.expanded;
        self.touched = before.touched;
        self.newest = before.newest.clone();
        self.editor = before.editor.clone();
        self.floats = before.floats;
        self.music = before.music;
    }

    pub fn furnish(&mut self, s: &Settings) { self.scene = if s.big() { Scene::of(s, STAGE * self.zoom) } else { None }; self.key.clear(); }

    pub fn level(&mut self, level: f32, by_app: bool) { if let Some(k) = &mut self.card { k.level = level; k.by_app = by_app; } }

    pub fn hidden(&self, s: &Settings) -> bool { s.free() && !self.open() && self.leaving <= 0.0 }

    pub fn card(&self) -> Option<&Card> { self.card.as_ref() }

    pub fn blink(&mut self) { if self.card.as_ref().is_some_and(|k| k.what == What::Write) { let mut e = self.editor.borrow_mut(); e.lit = !e.lit; self.stale = true; } }

    pub fn refresh(&mut self) { self.key.clear(); }

    pub fn refresh_field(&mut self) { self.stale = true; }

    pub fn field(&self) -> Option<Rect> { let mut found = None; if let Some(b) = &self.body { b.each(Rect { x: 0.0, y: 0.0, w: self.room.0, h: self.room.1 }, &mut |e, _| if matches!(e.kind, Kind::Edit(_)) { found = Some(e.rect); }); } found }

    pub fn front(&self) -> &Surface { &self.front }
    pub fn pixels(&mut self) -> &[u8] { self.front.pixels() }
    pub fn moving(&self) -> bool { self.leaving > 0.0 || self.fade < 1.0 || [&self.width, &self.height, &self.head, &self.radius, &self.hero_x, &self.hero_y, &self.hero_size].iter().any(|s| !s.resting()) }
    fn open(&self) -> bool { !self.shape.is_empty() }
    fn bare(&self, s: &Settings) -> bool { !self.open() && s.yes("quiet") }

    pub fn rate(&self, s: &Settings) -> f64 {
        if self.wave.is_some() { return if s.flat { 10.0 } else { 30.0 }; }
        if s.free() && !self.open() { return 0.0; }
        let filmed = self.card.as_ref().and_then(|k| k.item.as_ref()).is_some_and(|i| i.film.is_some());
        let turning = !s.flat && self.sessions.iter().any(|x| matches!(x.shown(), State::Working | State::Waiting));
        let hero = if s.has_hero() { self.actor.hero.rate() } else { 0.0 };
        hero.max(if turning { 12.0 } else { 0.0 }).max(if filmed { 25.0 } else { 0.0 })
    }

    pub fn corner(&self, s: &Settings, screen: (i32, i32), work: (i32, i32, i32, i32), beside: Option<(i32, i32, i32, i32)>) -> (i32, i32) {
        let (w, h) = (self.front.wide, self.front.tall);
        if let Some(m) = beside {
            let overlap = (6.0 * self.zoom) as i32;
            return (if self.floats.0 { m.2 - overlap } else { m.0 - w + overlap }, if self.floats.1 == 0.0 { m.1 } else if self.floats.1 == 1.0 { m.3 - h } else { m.1 + (m.3 - m.1 - h) / 2 });
        }
        let floor = if s.on_taskbar { screen.1 } else { work.3 };
        match s.place() {
            Spot::TopLeft => (work.0, work.1),
            Spot::TopRight => (work.2 - w, work.1),
            Spot::Left => (work.0, work.1 + (work.3 - work.1 - h) / 2),
            Spot::Right => (work.2 - w, work.1 + (work.3 - work.1 - h) / 2),
            Spot::BottomLeft => (work.0, floor - h),
            Spot::Bottom => ((screen.0 - w) / 2, floor - h),
            Spot::BottomRight => (work.2 - w, floor - h),
            _ => ((screen.0 - w) / 2, work.1),
        }
    }

    fn panel(&self, s: &Settings) -> Rect {
        let (w, h) = (self.width.value, self.height.value);
        let x = match s.place() {
            Spot::Left => 0.0,
            Spot::Right => self.room.0 - w,
            Spot::Free => if self.floats.0 { FLOAT_GAP } else { self.room.0 - FLOAT_GAP - w },
            Spot::TopLeft | Spot::BottomLeft => CORNER_GAP,
            Spot::TopRight | Spot::BottomRight => self.room.0 - CORNER_GAP - w,
            _ => (self.room.0 - w) / 2.0,
        };
        let y = match edge_of(s.place()) { Edge::Top => 0.0, Edge::Bottom => self.room.1 - h, Edge::Float if self.floats.1 == 0.0 => FLOAT_GAP, Edge::Float if self.floats.1 == 1.0 => self.room.1 - FLOAT_GAP - h, _ => (self.room.1 - h) / 2.0 };
        Rect { x, y, w, h }
    }

    fn needed(&self, moving: bool) -> (f32, f32) {
        if !self.open() && self.height.value <= FOLDED + 1.0 && self.width.value <= SMALL.0 - 2.0 * SHADE { return SMALL; }
        let step = |v: f32| (v / 40.0).ceil() * 40.0;
        let wide = step(self.width.target.max(if moving { self.width.value } else { 0.0 }) + 2.0 * SHADE).min(FULL.0).max(SMALL.0);
        let tall = step(self.height.target.max(if moving { self.height.value } else { 0.0 }) + 2.0 * SHADE).min(FULL.1);
        if moving { (wide.max(self.room.0), tall.max(self.room.1)) } else { (wide, tall) }
    }

    fn count(&self, state: State) -> usize { self.sessions.iter().filter(|s| s.shown() == state).count() }
    fn has(&self, brand: u8) -> bool { self.sessions.iter().any(|s| s.brand() == brand) }
    fn both(&self) -> bool { (0..4).filter(|b| self.has(*b)).count() > 1 }
    fn split(&self, s: &Settings) -> bool { !s.free() && s.columns && self.has(0) && self.has(1) }
    fn wide(&self, s: &Settings) -> f32 { (if self.card.is_some() { if s.free() { FREE_WIDE } else { CARD_WIDE } } else if self.split(s) { SPLIT_WIDE } else { LIST_WIDE })[s.breadth as usize] }

    pub fn update(&mut self, sessions: Vec<Session>, card: Option<Card>, today: &Today, limits: Vec<Limit>, c: &mut Context, sprites: &mut Sprites) {
        let newest = card.as_ref().filter(|k| k.what == What::Waiting).map(|k| k.session.id.clone()).unwrap_or_default();
        let waits_anew = !newest.is_empty() && newest != self.newest;
        self.newest = newest;
        if waits_anew { self.expanded = false; }
        if self.expanded && now() - self.touched > 15.0 && self.over.is_none() { self.expanded = false; }
        self.sessions = sessions;
        self.today = today.clone();
        self.limits = limits;
        let pill = gauges::pill(&self.limits, c).map(|p| format!("{}{}", p.0, p.1)).unwrap_or_default();
        if c.settings.has_hero() { let (working, waiting) = (self.count(State::Working), self.count(State::Waiting)); self.actor.mood(card.as_ref(), working, waiting, self.music, c.settings, sprites); }
        self.card = if self.expanded { card.filter(|k| k.item.is_some() || !matches!(k.what, What::Waiting | What::Done | What::Limit)) } else { card };
        match &self.card { Some(k) if k.what == What::Call && !k.ended => { if self.wave.is_none() { self.wave = Some(Wave { levels: [0.0; BARS], by_app: [false; BARS], current: 0.0, clock: 0.0, time: 0.0 }); } } _ => self.wave = None }
        let shape = match &self.card { Some(k) => format!("{}#{}", k.main_key(), self.expanded), None if self.expanded => "liste".into(), None => String::new() };
        let minute = if self.expanded { (now() / 60.0) as i64 } else { 0 };
        let counts = [State::Waiting, State::Working, State::Done].map(|s| self.count(s));
        let key = format!("{shape}|{counts:?}|{minute}|{pill}|{}", if shape.is_empty() { String::new() } else { format!("{}{:?}{:?}{:?}{}", self.card.as_ref().map(Card::key).unwrap_or_default(), if self.expanded { &self.sessions[..] } else { &[] }, if self.expanded { Some(&self.today) } else { None }, if self.expanded { &self.limits[..] } else { &[] }, format!("{}{:?}", c.newer, crate::update::phase())) });
        if key == self.key { return; }
        self.key = key;
        if shape != self.shape {
            self.leaving = if shape.is_empty() && c.settings.free() && !c.settings.flat { 1.0 } else { 0.0 };
            self.front.alpha = 255;
            self.fade = 0.0;
            self.scrolls.clear();
        }
        self.shape = shape;
        self.build(c);
        self.stale = true;
    }

    pub fn restyle(&mut self) { self.key = "?".into(); self.actor.forget(); }

    fn build(&mut self, c: &mut Context) {
        let s = c.settings;
        let open = self.open();
        let guest = !s.mascot_id.is_empty();
        let (big, tight) = (s.big(), !open && (s.folded_breadth as usize == 0 || self.bare(s)));
        let tall = match &self.card { _ if !open => FOLDED, None if big && self.scene.is_some() => STAGE, None if big => TALL_BAR, Some(k) if k.headless() => 0.0, _ => BAR };

        let wide = self.wide(s);
        let mut row = self.counts(c, open || s.words && !self.bare(s), tight);
        let mut row_wide = row.measure(c.gfx, 4000.0).0;
        if open && row_wide > wide - 2.0 * if s.has_hero() && self.card.is_none() && big { if self.scene.is_some() { 166.0 } else { 122.0 } } else { 92.0 } {
            row = self.counts(c, false, tight);
            row_wide = row.measure(c.gfx, 4000.0).0;
        }
        let target = if open { wide } else { (row_wide.ceil() + ROOM[if self.bare(s) { 0 } else { s.folded_breadth as usize }]).min(SMALL.0 - 44.0) };
        let mut parts = vec![row.across(Place::Middle).down(Place::Middle)];
        if open && !s.free() || self.expanded {
            let kit = Kit { look: c.look };
            let mut tools = Vec::new();
            let quiet = s.yes("quiet");
            let mut bell = kit.tool(if quiet { "mute" } else { "bell" }, c.say.it(if quiet { "Réactiver les alertes" } else { "Couper les alertes" }), quiet, Act::Quiet(!quiet));
            if let (true, Kind::Icon { color, .. }) = (quiet, &mut bell.kids[0].kind) { *color = c.look.clay; }
            tools.push(bell);
            if s.tokens || c.priced() { tools.push(kit.tool("bars", c.say.it("Voir mes tokens"), false, Act::Tokens)); }
            tools.push(kit.tool("settings", c.say.it("Paramètres"), false, Act::Customize));
            parts.push(El::row(tools).across(Place::End).down(Place::Middle).margin(0.0, 0.0, 10.0, 0.0));
        }
        self.header = El::layer(parts).act(Act::Header);
        self.header.measure(c.gfx, target);

        self.body = if let Some(card) = self.card.clone() { Some(cards::build(&card, &Room { big, hero: s.has_hero(), narrow: wide < 800.0, wide }, &self.editor, c)) } else if self.expanded { Some(self.build_list(c)) } else { None };
        self.body_size = self.body.as_mut().map(|b| b.measure(c.gfx, wide)).unwrap_or_default();
        let inside = self.body_size.1.ceil().min(FULL.1 - tall - 2.0 * SHADE);
        self.body_size.1 = inside;
        let bottom = edge_of(s.place()) == Edge::Bottom;
        self.width.target = target;
        self.head.target = tall;
        self.height.target = if open { tall + inside + if bottom && tall > 0.0 { 12.0 } else { 0.0 } } else { FOLDED };
        self.radius.target = c.look.corner(if open { 26.0 } else { 20.0 });

        let mut size = if big { if guest { FOLDED + 6.0 } else { 68.0 } } else { 48.0 } - if tight { if guest { 4.0 } else { 10.0 } } else { 0.0 };
        let mut x = (target - row_wide) / 2.0 - if tight { 4.0 } else { 7.0 };
        let mut y = (FOLDED - size) / 2.0;
        let mut in_body = false;
        if open && self.card.is_none() && big { (x, y, size) = if guest { (16.0, -6.0, 106.0) } else { (12.0, -11.0, 114.0) }; }
        else if let Some(k) = self.card.as_ref().filter(|k| open && (big || k.headless())) {
            in_body = true;
            (x, y, size) = match k.what {
                What::Call => { let size = if big && k.item.is_none() { 140.0 } else { 80.0 }; (12.0, (cards::call_tall(big, k) - size) / 2.0, size) }
                What::Share => (12.0, 5.0, 44.0),
                _ => (13.0, (STRIP - 138.0) / 2.0, 138.0),
            };
        }
        else if open { (x, y, size) = (11.0, 2.0, 42.0); }
        let stage = match &self.card {
            _ if !open || !big || self.scene.is_none() => None,
            None => Some(Rect { x: 8.0, y: 0.0, w: STAGE, h: STAGE }),
            Some(k) if k.what == What::Call && k.item.is_none() => Some(Rect { x: 2.0, y: (cards::call_tall(big, k) - STAGE) / 2.0, w: STAGE, h: STAGE }),
            Some(k) if matches!(k.what, What::Call | What::Share) => None,
            Some(_) => Some(Rect { x: 4.0, y: (STRIP - STAGE) / 2.0 - 4.0, w: STAGE, h: STAGE }),
        };
        self.staged = stage.is_some();
        if let Some(r) = stage { let hero = crate::sprites::inside(r); (x, y, size) = (hero.x, hero.y, hero.w); }
        if bottom { y += self.height.target - tall - if in_body { inside } else { 0.0 }; } else if in_body { y += tall; }
        (self.hero_x.target, self.hero_y.target, self.hero_size.target) = (x, y, size);
    }

    fn counts(&self, c: &mut Context, words: bool, tight: bool) -> El<Act> {
        let s = c.settings;
        let open = self.open();
        let mut row = Vec::new();
        let bare = self.bare(s);
        if s.has_hero() && !open { row.push(El::space(if s.big() { 60.0 } else { 44.0 } - if tight { 7.0 } else { 0.0 }, 1.0)); }
        if bare { row.push(El::layer(vec![El::icon("mute", 16.0, c.look.muted)]).wide(20.0).tall(24.0).round(c.look.corner(7.0)).down(Place::Middle).press(0, c.look.glass, Act::Quiet(false)).tip(c.say.it("Réactiver les alertes")).margin(-3.0, 0.0, 6.0, 0.0)); }
        let before = row.len();
        for state in [State::Waiting, State::Working, State::Done] {
            let n = self.count(state);
            if n == 0 { continue; }
            let label = match (state, n > 1) { (State::Waiting, true) => "t'attendent", (State::Waiting, false) => "t'attend", (State::Working, _) => "en cours", (_, true) => "finies", _ => "finie" };
            let mut item = vec![El::mark(state).margin(0.0, 1.0, if tight { 4.0 } else { 7.0 }, 0.0), El::text(n.to_string(), Font::bold(13.0), c.look.text).margin(0.0, 0.0, 4.0, 0.0)];
            if words { item.push(El::text(c.say.it(label), Font::text(13.0), c.look.soft)); }
            row.push(El::row(item).margin(if row.len() == before { 0.0 } else if open { 18.0 } else { GAP[s.folded_breadth as usize] }, 0.0, 0.0, 0.0));
        }
        if let Some((brand, text, color)) = gauges::pill(&self.limits, c).filter(|_| !open) {
            row.push(El::row(vec![El::picture(c.logo(brand, 16.0), 16.0).margin(0.0, 0.0, 6.0, 0.0), El::text(text, Font::bold(13.0), color)]).margin(if row.len() == before { 0.0 } else { GAP[s.folded_breadth as usize] }, 0.0, 0.0, 0.0));
        }
        if row.len() == before && !bare { row.push(El::text(c.say.with("{0} dort", &[&s.name]), Font::text(13.0), c.look.muted)); }
        El::row(row)
    }

    fn build_list(&self, c: &mut Context) -> El<Act> {
        let s = c.settings;
        let columns = if self.split(s) { vec![Some(0), Some(1)] } else if self.both() { vec![None] } else { vec![Some(self.sessions.first().map_or(0, |x| x.brand()))] };
        let columns: Vec<El<Act>> = columns.into_iter().map(|source| self.build_source(source, c).grow()).collect();
        let mut stack = vec![El::row(columns).margin(7.0, 0.0, 7.0, 0.0)];
        if self.split(s) {
            let more: Vec<El<Act>> = [2, 3].into_iter().filter(|b| self.has(*b)).map(|b| self.build_source(Some(b), c).grow()).collect();
            if !more.is_empty() { stack.push(El::row(more).margin(7.0, 8.0, 7.0, 0.0)); }
        }
        let headed = |b: u8| if self.split(s) { b < 2 || self.has(b) } else { !self.both() && self.sessions.first().map_or(0, |x| x.brand()) == b };
        let others: Vec<El<Act>> = self.limits.iter().filter(|l| !headed(l.brand)).filter_map(|l| gauges::row(l, true, self.wide(s) < 500.0, c)).collect();
        if !others.is_empty() { stack.push(El::column(others).bg(c.look.card).round(c.look.corner(14.0)).margin(12.0, 8.0, 12.0, 0.0).pad(10.0, 8.0, 10.0, 8.0)); }
        if !c.newer.is_empty() {
            let kit = Kit { look: c.look };
            let (words, act) = match crate::update::phase() {
                crate::update::Phase::Rest => (c.say.it("Mettre à jour").to_string(), Act::GetUpdate),
                crate::update::Phase::Coming(now) => (c.say.with("{0} %", &[&now.to_string()]), Act::GetUpdate),
                crate::update::Phase::Trying | crate::update::Phase::Ready => (c.say.it("Je vérifie…").to_string(), Act::Header),
                crate::update::Phase::Missed(_) => (c.say.it("Réessayer").to_string(), Act::GetUpdate),
            };
            stack.push(El::row(vec![El::text(c.say.with("Klaybou {0} est sorti", &[c.newer]), Font::text(13.0), c.look.text).margin(0.0, 0.0, 12.0, 0.0), kit.chip(&words, false, act).margin(0.0, 0.0, 0.0, 0.0)]).margin(22.0, 12.0, 22.0, 0.0));
        }
        let all = self.today.all();
        let priced = c.priced() && all.all() > 0;
        let counted = s.tokens && all.fresh() > 0;
        if !counted && !priced { return El::column(stack).pad(0.0, 0.0, 0.0, 12.0); }
        let tongue = c.say.tongue;
        let total = if counted { c.say.with(if self.today.codex.fresh() > 0 { "{0} tokens aujourd'hui, dont {1} écrits" } else { "{0} tokens aujourd'hui, dont {1} écrits par Claude" }, &[&short(all.fresh(), tongue), &short(all.written, tongue)]) } else { c.say.it("Aujourd'hui").into() };
        let mut sum = vec![El::text(total, Font::text(13.0), c.look.soft).grow()];
        if priced { sum.push(El::text(money(all.cost, c.currency(), tongue), Font::text(13.0), c.look.soft)); }
        let tip = if all.cached > 0 { c.say.with("Sans compter {0} relus depuis le cache.", &[&short(all.cached, tongue)]) } else { c.say.it("Voir mes tokens").into() };
        stack.push(El::row(sum).tall(42.0).pad(22.0, 0.0, 22.0, 1.0).margin(0.0, 12.0, 0.0, 0.0).line(c.look.line).press(0, c.look.row_hover, Act::Tokens).tip(tip));
        El::column(stack)
    }

    fn build_source(&self, source: Option<u8>, c: &mut Context) -> El<Act> {
        let s = c.settings;
        let mine: Vec<&Session> = self.sessions.iter().filter(|x| source.is_none_or(|b| x.brand() == b)).collect();
        let shown: Vec<&Session> = mine.iter().filter(|x| x.shown() != State::Idle || !s.hides_idle).copied().collect();
        let mut all = Vec::new();
        if let Some(brand) = source {
            let mut top = vec![El::picture(c.logo(brand, 20.0), 20.0).margin(0.0, 0.0, 9.0, 0.0), El::text(["Claude Code", "Codex", "Gemini", "Vibe"][brand as usize], Font::bold(14.0), c.look.text).grow()];
            let spent = match brand { 0 => self.today.claude.fresh(), 1 => self.today.codex.fresh(), _ => 0 };
            if s.tokens && spent > 0 { top.push(El::text(format!("{} tokens", short(spent, c.say.tongue)), Font::text(13.0), c.look.muted)); }
            let limit = self.limits.iter().find(|l| l.brand == brand).and_then(|l| gauges::row(l, false, self.wide(s) < 500.0 || self.split(s) && self.wide(s) < 900.0, c));
            all.push(El::row(top).margin(10.0, 0.0, 9.0, if limit.is_some() { 3.0 } else { 7.0 }));
            if let Some(l) = limit { all.push(l.margin(4.0, 0.0, 3.0, 5.0)); }
        }
        let rows = shown.iter().map(|x| self.build_row(x, c)).collect();
        all.push(El::scroll(match source { None => "tous", Some(0) => "claude", Some(1) => "codex", Some(2) => "gemini", Some(_) => "mistral" }, s.rows as f32 * ROW, El::column(rows)));
        if mine.len() > shown.len() { all.push(El::text(format!("{}{}", mine.len() - shown.len(), c.say.it(" au repos")), Font::text(12.5), c.look.muted).margin(35.0, 5.0, 10.0, 6.0)); }
        El::column(all).bg(c.look.card).round(c.look.corner(14.0)).margin(5.0, 0.0, 5.0, 0.0).pad(6.0, 11.0, 6.0, 6.0)
    }

    fn build_row(&self, x: &Session, c: &mut Context) -> El<Act> {
        let s = c.settings;
        let (split, waits) = (self.split(s), x.state == State::Waiting);
        let narrow = split && self.wide(s) < 800.0;
        let after = x.shown() != x.state;
        let state = if after { "Travaille en arrière-plan" } else { match x.state { State::Waiting => "T'attend", State::Working => "En cours", State::Done => "Finie", State::Idle => "Au repos" } };
        let detail = if x.detail.is_empty() || waits || after { c.say.it(state).to_string() } else { x.detail.replace('\n', " ") };
        let texts = El::column(vec![El::text(&x.name, Font::bold(14.0), c.look.text), El::text(detail, Font::text(12.5), if waits { c.look.clay } else { c.look.muted })]).down(Place::Middle).grow();
        let minutes = ((now() - x.since) / 60.0) as i64;
        let age = if minutes < 1 { c.say.it("à l'instant").to_string() } else if minutes < 60 { format!("{minutes} min") } else { format!("{} h", minutes / 60) };
        let used = self.today.sessions.get(&x.id);
        let cost = used.filter(|u| u.cost > 0.0 && c.priced()).map(|u| money(u.cost, c.currency(), c.say.tongue)).unwrap_or_default();
        let mut side = vec![El::text(if cost.is_empty() { age } else if narrow { cost } else { format!("{age}   {cost}") }, Font::text(12.5), c.look.muted).across(Place::End)];
        if let Some(u) = used.filter(|u| u.fresh() > 0 && s.tokens) { side.push(El::text(format!("{}{}", short(u.fresh(), c.say.tongue), if narrow { "" } else { " tokens" }), Font::text(12.5), c.look.text).across(Place::End)); }
        let mut row = vec![El::mark(x.shown()).margin(0.0, 0.0, 12.0, 0.0)];
        if !split && self.both() { row.push(El::picture(c.logo(x.brand(), 18.0), 18.0).margin(0.0, 0.0, 10.0, 0.0)); }
        row.push(texts);
        row.push(El::column(side).down(Place::Middle).margin(12.0, 0.0, 6.0, 0.0));
        let kit = Kit { look: c.look };
        let mut small = |icon: &'static str, tip: &str, act: Act| {
            let mut b = kit.tool(icon, tip, true, act).wide(32.0).tall(32.0).margin(5.0, 0.0, 0.0, 0.0);
            if let Kind::Icon { color, .. } = &mut b.kids[0].kind { *color = c.look.soft; }
            row.push(b);
        };
        if x.can_call(s) { small("mic", c.say.it(if x.codex { "Parler à Codex" } else { "Parler à Claude" }), Act::Talk(x.id.clone())); }
        if x.can_write(s) { small("pen", c.say.it(if x.codex { "Écrire à Codex" } else { "Écrire à Claude" }), Act::Write(x.id.clone())); }
        El::row(row).tall(ROW).pad(10.0, 0.0, 5.0, 1.0).round(c.look.corner(10.0)).press(0, c.look.row_hover, if waits { Act::Recall(x.id.clone()) } else { Act::Open(x.id.clone()) })
    }

    pub fn hover(&mut self, over: Option<(f32, f32)>) {
        if self.over == over { return; }
        let spot = |v: &View, p: Option<(f32, f32)>| p.and_then(|(x, y)| v.look_at(x, y, &|e| e.hover.is_some().then_some(e.rect)));
        let (before, after) = (spot(self, self.over), spot(self, over));
        self.over = over;
        if over.is_some() { self.touched = now(); }
        if before != after { self.stale = true; }
    }

    fn look_at<'a, T>(&'a self, x: f32, y: f32, ask: &dyn Fn(&'a El<Act>) -> Option<T>) -> Option<T> { (self.head.target > 1.0).then(|| self.header.find(x, y, ask)).flatten().or_else(|| self.body.as_ref().and_then(|b| b.find(x, y, ask))) }

    pub fn press(&self, x: f32, y: f32) -> Option<Act> { self.look_at(x, y, &|e| e.act.clone()) }

    pub fn edits(&self, x: f32, y: f32) -> Option<Rect> { self.look_at(x, y, &|e| matches!(e.kind, Kind::Edit(_)).then_some(e.rect)) }

    pub fn tip(&self, x: f32, y: f32) -> Option<(String, Rect)> { self.look_at(x, y, &|e| e.tip.clone().map(|t| (t, e.rect))) }

    pub fn wheel(&mut self, x: f32, y: f32, by: f32) {
        self.touched = now();
        let id = self.look_at(x, y, &|e| if let Kind::Scroll { id, .. } = e.kind { Some(id) } else { None });
        if let Some(slot) = id.and_then(|id| self.scrolls.get_mut(id)) {
            let next = (slot.0 - by).clamp(0.0, slot.1);
            if next != slot.0 { slot.0 = next; self.stale = true; }
        }
    }

    fn resize(&mut self, room: (f32, f32), c: &Context) {
        let size = ((room.0 * self.zoom).ceil() as i32, (room.1 * self.zoom).ceil() as i32);
        if let (Ok(a), Ok(b)) = (Surface::new(c.gfx, size.0, size.1), Surface::new(c.gfx, size.0, size.1)) { (self.base, self.front, self.room) = (a, b, room); }
    }

    fn leave(&mut self, seconds: f64, c: &Context) -> Option<Option<(i32, i32, i32, i32)>> {
        if self.leaving > 0.0 {
            self.leaving -= seconds as f32 / 0.14;
            self.front.alpha = (self.leaving.max(0.0) * 255.0) as u8;
            if self.leaving > 0.0 { return Some(None); }
        }
        if !self.moving() && self.room == SMALL { return None; }
        self.fade = 1.0;
        for spring in [&mut self.width, &mut self.height, &mut self.head, &mut self.radius, &mut self.hero_x, &mut self.hero_y, &mut self.hero_size] { spring.value = spring.target; spring.speed = 0.0; }
        self.resize(SMALL, c);
        Some(None)
    }

    pub fn tick(&mut self, seconds: f64, c: &mut Context, sprites: &mut Sprites) -> Option<Option<(i32, i32, i32, i32)>> {
        let s = c.settings;
        self.time += seconds;
        if s.free() && !self.open() { return self.leave(seconds, c); }
        let fresh = s.has_hero() && self.actor.tick(seconds, s, sprites);
        if self.staged && self.scene.as_mut().is_some_and(Scene::arrives) { self.stale = true; }
        if let (Some(w), Some(k)) = (&mut self.wave, &self.card) { w.tick(seconds as f32, k.level, k.by_app); }
        let reel = self.card.as_ref().and_then(|k| k.item.as_ref()).and_then(|i| i.film.as_ref()).map(|f| f.version()).unwrap_or(0);
        if reel != self.reel { self.reel = reel; self.stale = true; }
        let moving = self.moving();
        if moving {
            self.fade = if s.flat { 1.0 } else { (self.fade + seconds as f32 / 0.32).min(1.0) };
            for spring in [&mut self.width, &mut self.height, &mut self.head, &mut self.radius, &mut self.hero_x, &mut self.hero_y, &mut self.hero_size] { spring.tick(seconds, s.flat); }
        }
        let whole = moving || self.stale || self.needed(false) != self.room;
        if whole {
            self.stale = false;
            let room = self.needed(moving);
            if room != self.room { self.resize(room, c); }
            self.draw_base(c);
        }
        let panel = self.panel(s);
        let mut marks: Vec<(Rect, Rect, State)> = Vec::new();
        let all = Rect { x: 0.0, y: 0.0, w: self.room.0, h: self.room.1 };
        let mut waves: Vec<Rect> = Vec::new();
        let mut note = |e: &El<Act>, seen: Rect| match e.kind { Kind::Mark(state) if e.rect.meet(&seen).h > 0.0 => marks.push((e.rect, seen, state)), Kind::Wave => waves.push(e.rect.meet(&seen)), _ => {} };
        if self.head.value > 1.0 { self.header.each(panel.meet(&all), &mut note); }
        if let Some(body) = &self.body { if self.fade >= 1.0 { body.each(panel.meet(&all), &mut note); } }
        let turns = |state: State| !s.flat && matches!(state, State::Working | State::Waiting);
        if !whole && !fresh && waves.is_empty() && !marks.iter().any(|m| turns(m.2)) { return None; }
        let hero = Rect { x: panel.x + self.hero_x.value, y: panel.y + self.hero_y.value, w: self.hero_size.value, h: self.hero_size.value };
        let z = self.zoom;
        let pixels = |r: Rect| ((r.x * z).floor() as i32, (r.y * z).floor() as i32, ((r.x + r.w) * z).ceil() as i32, ((r.y + r.h) * z).ceil() as i32);
        let mut dirty: Option<Rect> = None;
        let mut add = |r: Rect| dirty = Some(match dirty { None => r, Some(d) => { let (x, y) = (d.x.min(r.x), d.y.min(r.y)); Rect { x, y, w: (d.x + d.w).max(r.x + r.w) - x, h: (d.y + d.h).max(r.y + r.h) - y } } });
        if whole { add(all); } else {
            if fresh && s.has_hero() { add(hero.meet(&panel)); }
            for m in marks.iter().filter(|m| turns(m.2)) { add(m.0.grown(4.0).meet(&m.1)); }
            for w in &waves { add(*w); }
        }
        let area = dirty?;
        let part = pixels(area);
        let exact = Rect { x: (part.0 as f32 - 0.02) / z, y: (part.1 as f32 - 0.02) / z, w: ((part.2 - part.0) as f32 + 0.04) / z, h: ((part.3 - part.1) as f32 + 0.04) / z };
        let redrawn = panel.meet(&exact);
        self.front.copy_from(&mut self.base, part);
        let time = self.time as f32;
        let touched: Vec<_> = marks.iter().filter(|m| m.0.grown(4.0).meet(&area).h > 0.0).collect();
        let wave = self.wave.as_ref();
        if !touched.is_empty() || !waves.is_empty() {
            let _ = self.front.paint(c.gfx, z, false, |g| {
                g.clip(area);
                for (r, seen, state) in &touched { g.clip(*seen); draw_mark(g, c.look, *r, *state, time); g.unclip(); }
                if let Some(w) = wave { for r in &waves { g.clip(*r); w.draw(g, c.look, *r); g.unclip(); } }
                g.unclip();
            });
        }
        if let Some(scene) = self.scene.as_ref().filter(|_| self.staged) { scene.draw(hero, z, redrawn, &mut self.front); }
        if s.has_hero() && hero.meet(&area).h > 0.0 { self.actor.hero.draw(hero, z, redrawn, &mut self.front); }
        Some(if whole { None } else { Some(part) })
    }

    fn draw_base(&mut self, c: &Context) {
        let s = c.settings;
        let panel = self.panel(s);
        let up = edge_of(s.place()) == Edge::Bottom;
        let head = Rect { x: panel.x, y: if up { panel.y + panel.h - self.head.value } else { panel.y }, w: panel.w, h: self.head.value };
        let (wide, tall) = (self.wide(s), self.body_size.1);
        let mut none = HashMap::new();
        self.header.measure(c.gfx, head.w);
        self.header.place(c.gfx, head, &mut none);
        let place = Rect { x: panel.x + (panel.w - wide) / 2.0, y: if up { panel.y + panel.h - self.head.value - tall } else { panel.y + self.head.value }, w: wide, h: tall };
        if let Some(body) = &mut self.body { body.place(c.gfx, place, &mut self.scrolls); }
        let shown = (self.fade * 1.5 - 0.5).max(0.0);
        let body_shown = 1.0 - (1.0 - shown) * (1.0 - shown);
        let head_shown = if self.open() { ((self.width.value - self.width.target + 140.0) / 80.0).clamp(0.0, 1.0) } else { 1.0 };
        let (header, body, over, scrolls, radius, room) = (&self.header, &self.body, self.over, &self.scrolls, self.radius.value, self.room);
        let _ = self.base.paint(c.gfx, self.zoom, true, |g| {
            let outline = island(g, c.look, panel, edge_of(s.place()), radius, room);
            let all = Rect { x: 0.0, y: 0.0, w: room.0, h: room.1 };
            g.push(all, Some(&outline), body_shown);
            if let Some(body) = body { body.paint(g, c.look, panel, over, scrolls, ""); }
            g.pop();
            if head.h > 1.0 {
                g.push(head.meet(&panel), None, head_shown);
                header.paint(g, c.look, panel, over, scrolls, "");
                g.pop();
            }
        });
    }
}

pub fn draw_mark(g: &Painter, look: &Look, r: Rect, state: State, time: f32) {
    let (x, y) = (r.x + 7.0, r.y + 7.0);
    match state {
        State::Working => {
            g.ring(x, y, 5.5, 2.0, 0x40 << 24 | look.blue & 0xFFFFFF);
            let a = time * 5.0;
            let on = |a: f32| at(x + 5.5 * a.cos(), y + 5.5 * a.sin());
            g.arc(on(a), on(a + 1.9), 5.5, 2.0, look.blue);
        }
        State::Waiting => {
            let pulse = time * 0.8 % 1.0;
            g.disc(x, y, 5.0 + 5.0 * pulse, ((90.0 * (1.0 - pulse)) as u32) << 24 | look.clay & 0xFFFFFF);
            g.disc(x, y, 5.0, look.clay);
        }
        State::Done => {
            g.disc(x, y, 7.0, look.green);
            g.line(at(x - 2.8, y + 0.3), at(x - 0.8, y + 2.3), 1.6, look.check);
            g.line(at(x - 0.8, y + 2.3), at(x + 2.9, y - 1.9), 1.6, look.check);
        }
        State::Idle => g.disc(x, y, 3.0, look.muted),
    }
}

fn island(g: &Painter, look: &Look, p: Rect, edge: Edge, radius: f32, room: (f32, f32)) -> ID2D1Geometry {
    unsafe {
        let sideways = matches!(edge, Edge::Left | Edge::Right);
        let (w, h) = if sideways { (p.h, p.w) } else { (p.w, p.h) };
        let r = radius.min(h / 2.0).min(w / 2.0).max(0.0);
        let shape: ID2D1Geometry = if edge == Edge::Float { g.frame(p, [r; 4]).cast().unwrap() } else {
        let path = g.gfx.factory.CreatePathGeometry().unwrap();
        let sink = path.Open().unwrap();
        let line = |x: f32, y: f32| sink.AddLine(at(x, y));
        let arc = |x: f32, y: f32, r: f32, sweep| sink.AddArc(&D2D1_ARC_SEGMENT { point: at(x, y), size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0, sweepDirection: sweep, arcSize: D2D1_ARC_SIZE_SMALL });
        sink.BeginFigure(at(-EAR, -1.0), D2D1_FIGURE_BEGIN_FILLED);
        line(-EAR, 0.0);
        arc(0.0, EAR, EAR, D2D1_SWEEP_DIRECTION_CLOCKWISE);
        line(0.0, h - r);
        arc(r, h, r, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE);
        line(w - r, h);
        arc(w, h - r, r, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE);
        line(w, EAR);
        arc(w + EAR, 0.0, EAR, D2D1_SWEEP_DIRECTION_CLOCKWISE);
        line(w + EAR, -1.0);
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close().unwrap();
        let turn = |a: f32, b: f32, c: f32, d: f32, x: f32, y: f32| Matrix3x2 { M11: a, M12: b, M21: c, M22: d, M31: x, M32: y };
        let turned = match edge {
            Edge::Top | Edge::Float => turn(1.0, 0.0, 0.0, 1.0, p.x, p.y),
            Edge::Bottom => turn(1.0, 0.0, 0.0, -1.0, p.x, p.y + p.h),
            Edge::Left => turn(0.0, 1.0, 1.0, 0.0, p.x, p.y),
            Edge::Right => turn(0.0, 1.0, -1.0, 0.0, p.x + p.w, p.y),
        };
        g.gfx.factory.CreateTransformedGeometry(&path, &turned).unwrap().cast().unwrap()
        };

        let (from, to) = match edge {
            Edge::Top => (at(0.0, p.y), at(0.0, p.y + 36.0)),
            Edge::Float => (at(0.0, p.y - 60.0), at(0.0, p.y - 40.0)),
            Edge::Bottom => (at(0.0, p.y + p.h), at(0.0, p.y + p.h - 36.0)),
            Edge::Left => (at(p.x, 0.0), at(p.x + 36.0, 0.0)),
            Edge::Right => (at(p.x + p.w, 0.0), at(p.x + p.w - 36.0, 0.0)),
        };
        let fade: ID2D1Brush = g.stops(from, to, &[(0.0, 0), (1.0, 0xFF000000)]).cast().unwrap();
        let near = p.grown(30.0);
        let layer = D2D1_LAYER_PARAMETERS {
            contentBounds: near.meet(&Rect { x: 0.0, y: 0.0, w: room.0, h: room.1 }).raw(),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: 1.0,
            opacityBrush: std::mem::ManuallyDrop::new(Some(fade)),
            ..Default::default()
        };
        g.rt.PushLayer(&layer, None);
        for i in 0..9 { g.rt.DrawGeometry(&shape, &g.solid((5 + i) << 24), (9 - i) as f32 * 4.0, None); }
        g.rt.PopLayer();
        drop(std::mem::ManuallyDrop::into_inner(layer.opacityBrush));
        g.rt.FillGeometry(&shape, &g.stops(at(0.0, p.y), at(0.0, p.y + p.h), &[(0.0, look.panel.0), (1.0, look.panel.1)]), None);
        g.rt.DrawGeometry(&shape, &g.solid(look.rim), 1.0, None);
        shape
    }
}

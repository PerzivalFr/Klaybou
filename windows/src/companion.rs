use crate::act::Context;
use crate::actor::Actor;
use crate::cards::Card;
use crate::gfx::{Font, Gfx, Rect, Surface};
use crate::sessions::{Session, State};
use crate::settings::{MascotSize, Settings};
use crate::sprites::{inside, Sprites, Wardrobe};
use crate::view::{draw_mark, Scene};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::Foundation::HWND;

const SIDE: f32 = 170.0;
const TALL: f32 = 200.0;
const STAGE: f32 = 284.0;
const PACE: f64 = 62.0;

const FLICK: Duration = Duration::from_millis(90);

fn flick(trail: &[(Instant, (i32, i32))], most: f64) -> (f64, f64) {
    let (Some(first), Some(last)) = (trail.iter().find(|t| t.0.elapsed() < FLICK), trail.last()) else { return (0.0, 0.0) };
    let time = (last.0 - first.0).as_secs_f64();
    if time < 0.008 { return (0.0, 0.0); }
    let (x, y) = ((last.1 .0 - first.1 .0) as f64 / time, (last.1 .1 - first.1 .1) as f64 / time);
    let part = (most / x.hypot(y).max(1.0)).min(1.0);
    (x * part, y * part)
}

fn staged(s: &Settings) -> bool { !s.yes("roams") && Wardrobe::backdrop(s).is_some() }

pub fn size(s: &Settings) -> (f32, f32) { if staged(s) { (STAGE, STAGE) } else { (SIDE, TALL) } }

#[derive(Default)]
struct Stroll { target: f64, rest: f64, fall: f64, walking: bool, falling: bool, left: bool, drift: f64, thrown: bool }

impl Stroll {
    fn stop(&mut self, chance: f64) { if self.walking { self.walking = false; self.rest = 8.0 + 8.0 * chance; } }

    fn walk(&mut self, x: f64, width: f64, seconds: f64, speed: f64, stepping: bool, mut chance: impl FnMut() -> f64) -> f64 {
        let x = x.clamp(0.0, width.max(0.0));
        if !self.walking {
            self.rest -= seconds;
            if self.rest > 0.0 || width < 80.0 { return x; }
            let far = (width * 0.6).min(160.0 + 700.0 * chance());
            let left = if x < width * 0.1 { false } else if x > width * 0.9 { true } else { chance() < 0.5 };
            self.target = (x + if left { -far } else { far }).clamp(0.0, width);
            self.left = self.target < x;
            self.walking = true;
            return x;
        }
        if !stepping { return x; }
        let step = speed * seconds;
        if (self.target - x).abs() > step { return x + if self.left { -step } else { step }; }
        self.walking = false;
        self.rest = 12.0 + 33.0 * chance();
        self.target
    }

    fn throw(&mut self, speed: (f64, f64)) { (self.drift, self.fall, self.falling, self.thrown) = (speed.0, speed.1, true, true); }

    fn fly(&mut self, x: f64, y: f64, width: f64, ground: f64, seconds: f64) -> (f64, f64) {
        if y >= ground && self.fall == 0.0 && !self.falling { return (x, ground); }
        self.falling = true;
        self.fall += 2600.0 * seconds;
        let (mut x, mut y) = (x + self.drift * seconds, y + self.fall * seconds);
        if x < 0.0 || x > width { x = x.clamp(0.0, width); self.drift *= -0.6; }
        if y < 0.0 { y = 0.0; self.fall = self.fall.abs() * 0.4; }
        if y < ground { return (x, y); }
        let rebound = if self.thrown { 0.45 } else { 0.28 };
        self.fall = if self.fall > 440.0 { -self.fall * rebound } else { 0.0 };
        self.drift *= if self.fall != 0.0 { 0.8 } else { (1.0 - 5.0 * seconds).max(0.0) };
        if self.fall == 0.0 && self.drift.abs() < 40.0 { (self.drift, self.falling, self.thrown) = (0.0, false, false); }
        (x, ground)
    }
}

pub struct Companion { scene: Option<Scene>, room_for: (f32, f32), pub window: HWND, actor: Actor, sprites: Rc<RefCell<Sprites>>, surface: Surface, zoom: f32, at: (f64, f64), shift: i32, room: (i32, i32, i32, i32), counts: [usize; 3], pill: Pill, quiet: bool, grabbed: Option<(i32, i32)>, dragging: bool, busy: bool, pub held: bool, stroll: Stroll, time: f64, stale: bool, moved: bool, soles: f32, extra: bool, own: Option<Rc<Settings>>, trail: Vec<(Instant, (i32, i32))> }

type Pill = Option<(Option<std::sync::Arc<crate::ui::Picture>>, String, u32)>;

pub fn zoom(s: &Settings, dpi: f32) -> f32 { s.size * if s.mascot == MascotSize::Small { 0.7 } else { 1.0 } * dpi }

impl Companion {
    pub fn new(gfx: &Gfx, window: HWND, s: &Settings, dpi: f32, room: (i32, i32, i32, i32), shift: i32) -> windows::core::Result<Companion> {
        let zoom = zoom(s, dpi);
        let room_for = size(s);
        let mut c = Companion {
            scene: Scene::of(s, STAGE * zoom).filter(|_| staged(s)), room_for, window, actor: Actor::new(s.flat), sprites: Rc::new(RefCell::new(Sprites::new(Wardrobe::of(s), (SIDE * zoom).ceil() as usize))), surface: Surface::new(gfx, (room_for.0 * zoom).ceil() as i32, (room_for.1 * zoom).ceil() as i32)?, zoom, at: (0.0, 0.0), shift, room,
            counts: [0; 3], pill: None, quiet: false, grabbed: None, dragging: false, busy: false, held: false, stroll: Stroll { rest: 6.0, ..Default::default() }, time: 0.0, stale: true, moved: true, soles: 0.9, extra: false, own: None, trail: Vec::new(),
        };
        let free = |key: &str, usual: f64| s.raw(key).parse::<f64>().unwrap_or(usual).clamp(0.0, 1.0);
        c.at.0 = room.0 as f64 + free("x", 0.97) * c.spare().0;
        c.at.1 = if s.yes("roams") { c.ground() } else { room.1 as f64 + free("y", 0.94) * c.spare().1 };
        Ok(c)
    }

    pub fn twin(&self, gfx: &Gfx, window: HWND, s: &Settings, middle: (f64, f64), spread: f64) -> windows::core::Result<Companion> {
        let (wide, tall) = (self.surface.wide, self.surface.tall);
        let mut sprites = Sprites::new(Wardrobe::of(s), (SIDE * self.zoom).ceil() as usize);
        sprites.most = 4 << 20;
        let mut twin = Companion {
            scene: None, room_for: self.room_for, window, actor: Actor::new(s.flat), sprites: Rc::new(RefCell::new(sprites)), surface: Surface::new(gfx, wide, tall)?, zoom: self.zoom, at: (0.0, 0.0), shift: self.shift, room: self.room,
            counts: [0; 3], pill: None, quiet: false, grabbed: None, dragging: false, busy: false, held: false, stroll: Stroll { falling: true, ..Default::default() }, time: 0.0, stale: true, moved: true, soles: self.soles, extra: true, own: Some(Rc::new(s.with(&[]))), trail: Vec::new(),
        };
        let spare = twin.spare();
        twin.stroll.rest = 1.0 + 4.0 * twin.actor.random();
        let aside = (twin.actor.random() * 2.0 - 1.0) * spread * self.zoom as f64;
        let (left, top) = (self.room.0 as f64, self.room.1 as f64);
        twin.at = ((middle.0 + aside - wide as f64 / 2.0).clamp(left, left + spare.0), (middle.1 - tall as f64 / 2.0).clamp(top, twin.ground().max(top)));
        Ok(twin)
    }

    pub fn mingle(&mut self, working: usize, music: bool) {
        let Some(own) = self.own.clone() else { return };
        self.actor.mood(None, working.max(1), (self.time < 2.5 && !self.stroll.walking) as usize, music, &own, &mut self.sprites.borrow_mut());
    }

    pub fn sink(&mut self, from: (f64, f64), to: (f64, f64), part: f64) {
        let goal = (to.0 - self.surface.wide as f64 / 2.0, to.1 - self.surface.tall as f64 / 2.0);
        self.at = (from.0 + (goal.0 - from.0) * part.min(1.0), from.1 + (goal.1 - from.1) * part * part);
        self.surface.alpha = (255.0 * (2.0 - 2.0 * part).clamp(0.0, 1.0)) as u8;
        self.dragging = true;
        self.moved = true;
    }

    pub fn place(&self) -> (f64, f64) { self.at }
    pub fn middle(&self) -> (f64, f64) { (self.at.0 + self.surface.wide as f64 / 2.0, self.at.1 + self.surface.tall as f64 / 2.0) }
    pub fn calm(&self) -> bool { !self.dragging && !self.stroll.falling && self.grabbed.is_none() }
    pub fn dragged(&self) -> bool { self.dragging }
    pub fn room(&self) -> (i32, i32, i32, i32) { self.room }
    pub fn zoom(&self) -> f32 { self.zoom }
    pub fn shift(&self) -> i32 { self.shift }

    fn spare(&self) -> (f64, f64) { (((self.room.2 - self.room.0 - self.surface.wide) as f64).max(0.0), ((self.room.3 - self.room.1 - self.surface.tall) as f64).max(0.0)) }

    fn ground(&self) -> f64 { self.room.3 as f64 - self.surface.tall as f64 + (SIDE * self.zoom * (1.0 - self.soles)) as f64 }

    pub fn spot(&self) -> (i32, i32, i32, i32) { let (x, y) = (self.at.0.round() as i32, self.at.1.round() as i32); (x, y, x + self.surface.wide, y + self.surface.tall) }

    pub fn floats(&self, screen: (i32, i32)) -> (bool, f32) {
        let s = self.spot();
        let (x, y) = ((s.0 + s.2) / 2, (s.1 + s.3) / 2);
        (x < screen.0 / 2, if y < screen.1 / 3 { 0.0 } else if y > screen.1 * 2 / 3 { 1.0 } else { 0.5 })
    }

    pub fn places(&self) -> [(&'static str, String); 2] {
        let spare = self.spare();
        let part = |v: f64, from: i32, room: f64| format!("{:.4}", ((v - from as f64) / room.max(1.0)).clamp(0.0, 1.0));
        [("x", part(self.at.0, self.room.0, spare.0)), ("y", part(self.at.1, self.room.1, spare.1))]
    }

    pub fn update(&mut self, sessions: &[Session], card: Option<&Card>, music: bool, pill: Pill, s: &Settings) {
        let quiet = s.yes("quiet");
        if quiet != self.quiet { self.quiet = quiet; self.stale = true; }
        if pill.as_ref().map(|p| (&p.1, p.2)) != self.pill.as_ref().map(|p| (&p.1, p.2)) { self.pill = pill; self.stale = true; }
        let counts = [State::Waiting, State::Working, State::Done].map(|x| sessions.iter().filter(|y| y.shown() == x).count());
        if counts != self.counts { self.counts = counts; self.stale = true; }
        self.busy = card.is_some() || counts[0] > 0;
        self.actor.mood(card, counts[1], counts[0], music, s, &mut self.sprites.borrow_mut());
    }

    pub fn rate(&self, s: &Settings) -> f64 {
        if self.dragging || self.stroll.falling { return 60.0; }
        let walk = if s.yes("roams") && (self.stroll.walking || self.stroll.falling) { 30.0 } else { 0.0 };
        self.actor.hero.rate().max(walk).max(if self.counts[0] + self.counts[1] > 0 && !s.flat { 12.0 } else { 0.0 })
    }

    fn settle(&mut self) { let chance = self.actor.random(); self.stroll.stop(chance); self.actor.walk(false); self.stale = true; }

    fn wander(&mut self, seconds: f64) {
        if let Some(low) = self.sprites.borrow_mut().ready("walk").map(|w| w.soles()) { self.soles = low; }
        let ground = self.ground();
        if self.extra && !self.actor.hero.seen() { return; }
        if self.at.1 < ground - 1.0 || self.stroll.falling {
            let (left, top) = (self.room.0 as f64, self.room.1 as f64);
            let (x, y) = self.stroll.fly(self.at.0 - left, self.at.1 - top, self.spare().0, ground - top, seconds);
            self.at = (left + x, top + y);
            self.moved = true;
            return;
        }
        if (self.at.1 - ground).abs() > 0.5 { self.at.1 = ground; self.moved = true; }
        if self.busy || self.held { if self.stroll.walking { self.settle(); } return; }
        let (walked, from, width) = (self.stroll.walking, self.at.0 - self.room.0 as f64, self.spare().0);
        let (stepping, speed) = (self.actor.walking(), PACE * self.zoom as f64);
        let actor = &mut self.actor;
        let x = self.stroll.walk(from, width, seconds, speed, stepping, || actor.random());
        if x != from { self.at.0 = self.room.0 as f64 + x; self.moved = true; }
        if walked && !self.stroll.walking { self.settle(); if self.extra { self.stroll.rest *= 0.3; } } else if !walked && self.stroll.walking { self.actor.walk(true); self.stale = true; }
    }

    pub fn image(&mut self) -> Vec<u8> { [&self.surface.wide.to_le_bytes()[..], &self.surface.tall.to_le_bytes()[..], self.surface.pixels()].concat() }

    pub fn press(&mut self, at: (i32, i32)) { self.grabbed = Some(at); self.dragging = false; self.trail = vec![(Instant::now(), at)]; (self.stroll.fall, self.stroll.drift, self.stroll.falling, self.stroll.thrown) = (0.0, 0.0, false, false); }

    pub fn drag(&mut self, at: (i32, i32), s: &Settings) {
        let Some(from) = self.grabbed else { return };
        self.trail.retain(|t| t.0.elapsed() < FLICK);
        self.trail.push((Instant::now(), at));
        let (x, y) = ((at.0 - from.0) as f64, (at.1 - from.1) as f64);
        if !self.dragging && x * x + y * y < 25.0 { return; }
        if !self.dragging && s.yes("roams") { self.settle(); }
        self.dragging = true;
        self.grabbed = Some(at);
        let (left, top) = (self.room.0 as f64, self.room.1 as f64);
        let low = if s.yes("roams") { self.ground() } else { top + self.spare().1 };
        self.at = ((self.at.0 + x).clamp(left, left + self.spare().0), (self.at.1 + y).clamp(top, low.max(top)));
        self.moved = true;
    }

    pub fn drop(&mut self) -> bool {
        let clicked = self.grabbed.take().is_some() && !self.dragging;
        if std::mem::take(&mut self.dragging) { let speed = flick(&self.trail, 5200.0 * self.zoom as f64); self.stroll.throw(speed); }
        clicked
    }

    pub fn hurl(&mut self, speed: (f64, f64)) { self.stroll.throw(speed); }

    pub fn falls(&self) -> Option<(f64, f64)> { (self.stroll.thrown && self.stroll.falling).then_some((self.stroll.drift, self.stroll.fall)) }

    pub fn tick(&mut self, seconds: f64, c: &Context) -> bool {
        let own = self.own.clone();
        let s = own.as_deref().unwrap_or(c.settings);
        self.time += seconds;
        let roams = s.yes("roams");
        if roams && !self.dragging { self.wander(seconds.min(0.1)); }
        let fresh = self.actor.tick(seconds, s, &mut self.sprites.borrow_mut());
        if self.scene.as_mut().is_some_and(Scene::arrives) { self.stale = true; }
        let turns = !s.flat && self.counts[0] + self.counts[1] > 0;
        let moved = std::mem::take(&mut self.moved);
        if fresh || turns || std::mem::take(&mut self.stale) { self.draw(c, roams); }
        else if !moved { return false; }
        let at = self.spot();
        self.surface.show(self.window, at.0 + self.shift, at.1, None);
        moved
    }

    fn draw(&mut self, c: &Context, roams: bool) {
        let look = c.look;
        let shown = self.counts.iter().any(|n| *n > 0) || self.pill.is_some() || self.quiet;
        let (across, down) = self.room_for;
        let hero = if self.scene.is_some() { let r = inside(Rect { x: 0.0, y: 0.0, w: across, h: down }); let side = (SIDE * self.zoom).ceil() / self.zoom; Rect { x: (r.x * self.zoom).round() / self.zoom, y: (r.y * self.zoom).round() / self.zoom, w: side, h: side } } else { Rect { x: 0.0, y: if roams || !shown { TALL - SIDE } else { TALL - SIDE - 2.0 }, w: SIDE, h: SIDE } };
        let badge_top = if self.scene.is_some() { down - 34.0 } else if !roams { hero.y + SIDE - 26.0 } else if c.settings.mascot_id.is_empty() { hero.y + 24.0 } else { hero.y - 22.0 };
        let mut row = Vec::new();
        for (state, n) in [State::Waiting, State::Working, State::Done].into_iter().zip(self.counts).filter(|x| x.1 > 0) { row.push((state, n.to_string(), c.gfx.measure(&n.to_string(), Font::bold(13.0)))); }
        let pill = self.pill.as_ref().map(|(logo, text, color)| (logo.clone(), text.clone(), *color, c.gfx.measure(text, Font::bold(13.0))));
        let wide = 26.0 + row.iter().map(|r| 20.0 + r.2 .0).chain(pill.iter().map(|p| 22.0 + p.3 .0)).sum::<f32>() + 12.0 * (row.len() + pill.iter().len()).saturating_sub(1) as f32;
        let quiet = if self.quiet { 24.0 - if row.is_empty() && pill.is_none() { 6.0 } else { 0.0 } } else { 0.0 };
        let wide = wide + quiet;
        let (time, mirrored) = (self.time as f32, self.stroll.walking && self.stroll.left);
        let paint = |surface: &mut Surface, clear: bool| {
            let _ = surface.paint(c.gfx, self.zoom, clear, |g| {
                if !shown { return; }
                let r = Rect { x: (across - wide) / 2.0, y: badge_top, w: wide, h: 28.0 };
                g.fill(r, [14.0; 4], &g.stops(crate::gfx::at(0.0, r.y), crate::gfx::at(0.0, r.y + r.h), &[(0.0, look.panel.0), (1.0, look.panel.1)]).cast().unwrap());
                g.edge(r, [14.0; 4], 1.0, look.rim);
                let mut x = r.x + 13.0;
                if quiet > 0.0 { crate::icons::draw(g, "mute", x, r.y + 6.0, 16.0, look.muted); x += quiet; }
                for (state, text, size) in &row {
                    draw_mark(g, look, Rect { x, y: r.y + 7.0, w: 14.0, h: 14.0 }, *state, time);
                    g.text(x + 20.0, r.y + (27.0 - size.1) / 2.0, text, Font::bold(13.0), look.text);
                    x += 32.0 + size.0;
                }
                if let Some((logo, text, color, size)) = &pill {
                    if let Some(p) = logo { g.picture(&p.pixels, p.w, p.h, Rect { x, y: r.y + 6.0, w: 16.0, h: 16.0 }); }
                    g.text(x + 22.0, r.y + (27.0 - size.1) / 2.0, text, Font::bold(13.0), *color);
                }
            });
        };
        paint(&mut self.surface, true);
        if !roams { self.surface.pixels().fill(0); }
        let all = Rect { x: 0.0, y: 0.0, w: across, h: down };
        if mirrored { self.surface.mirror(); }
        if let Some(scene) = &self.scene { scene.draw(hero, self.zoom, all, &mut self.surface); }
        self.actor.hero.draw(hero, self.zoom, all, &mut self.surface);
        if mirrored { self.surface.mirror(); }
        if !roams { paint(&mut self.surface, false); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land(stroll: &mut Stroll, mut at: (f64, f64)) -> (f64, f64) {
        for _ in 0..900 { at = stroll.fly(at.0, at.1, 4000.0, 1000.0, 1.0 / 60.0); if !stroll.falling { break; } }
        at
    }

    #[test]
    fn keeps_the_speed_of_the_hand() {
        let mut still = Stroll::default();
        assert_eq!(land(&mut still, (500.0, 100.0)), (500.0, 1000.0));
        let mut thrown = Stroll::default();
        thrown.throw((1800.0, -900.0));
        let at = land(&mut thrown, (500.0, 700.0));
        assert!(at.0 > 1500.0 && at.1 == 1000.0 && !thrown.thrown, "{at:?}");
        let mut wall = Stroll::default();
        wall.throw((-5000.0, -400.0));
        let at = land(&mut wall, (300.0, 700.0));
        assert!(at.0 > 300.0 && at.0 < 4000.0, "{at:?}");
    }

    #[test]
    fn a_pause_before_letting_go_is_no_throw() {
        let now = Instant::now();
        let ago = |ms: u64| now - Duration::from_millis(ms);
        assert_eq!(flick(&[(ago(400), (0, 0)), (ago(300), (900, 0))], 5000.0), (0.0, 0.0));
        let fast = flick(&[(ago(60), (0, 0)), (ago(10), (100, -50))], 5000.0);
        assert!((fast.0 - 2000.0).abs() < 1.0 && (fast.1 + 1000.0).abs() < 1.0);
        assert!(flick(&[(ago(60), (0, 0)), (ago(10), (9000, 0))], 5000.0).0 <= 5000.1);
    }
}

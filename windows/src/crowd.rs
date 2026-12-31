use crate::act::Context;
use crate::companion::Companion;
use crate::gfx::{Gfx, Surface};
use crate::settings::Settings;
use crate::sprites::{Sprites, Wardrobe};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE};

pub const MOST: usize = 24;
const SIDE: f32 = 170.0;
const HOP: f32 = 14.0;
const SINK: f64 = 0.26;
const GULP: f64 = 0.4;

pub type Looks = Vec<(&'static str, String)>;

struct Extra { body: Companion, looks: Looks, late: f64, sinks: Option<(f64, (f64, f64))> }

struct Bin { window: HWND, surface: Surface, sprites: Sprites, zoom: f32, at: (i32, i32), shift: i32, open: bool, awaits: bool, lid: f64, gulp: f64, seen: f64, drawn: Option<(usize, i32, u8)> }

#[derive(Default)]
pub struct Crowd { clicks: usize, last: Option<Instant>, members: Vec<Extra>, bin: Option<Bin> }

fn drop_window(window: HWND) { unsafe { let _ = DestroyWindow(window); } }

fn lift(window: HWND) { unsafe { let _ = SetWindowPos(window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }

impl Bin {
    fn size(zoom: f32) -> (i32, i32) { ((SIDE * zoom).ceil() as i32, ((SIDE + HOP) * zoom).ceil() as i32) }

    fn new(gfx: &Gfx, window: HWND, s: &Settings, zoom: f32, room: (i32, i32, i32, i32), left: bool, shift: i32) -> Option<Bin> {
        let (wide, tall) = Bin::size(zoom);
        let edge = (24.0 * zoom) as i32;
        let at = (if left { room.0 - edge } else { room.2 - wide + edge }, room.3 - tall + (3.0 * zoom) as i32);
        Some(Bin { window, surface: Surface::new(gfx, wide, tall).ok()?, sprites: Sprites::new(Wardrobe::host(s).wearing(vec![]), wide as usize), zoom, at, shift, open: false, awaits: false, lid: 0.0, gulp: 0.0, seen: 0.0, drawn: None })
    }

    fn mouth(&self) -> (f64, f64) { (self.at.0 as f64 + self.surface.wide as f64 * 0.5, self.at.1 as f64 + self.surface.tall as f64 * 0.62) }

    fn takes(&self, spot: (i32, i32, i32, i32)) -> bool {
        let (x, y) = ((spot.0 + spot.2) / 2, (spot.1 + spot.3) / 2);
        let near = self.surface.wide / 8;
        x > self.at.0 - near && x < self.at.0 + self.surface.wide + near && y > self.at.1 - near
    }

    fn near(&self, middle: (f64, f64)) -> bool { let mouth = self.mouth(); (middle.0 - mouth.0).abs() < self.surface.wide as f64 * 2.5 && middle.1 < mouth.1 + 20.0 }

    fn swallows(&self, middle: (f64, f64), speed: (f64, f64)) -> bool {
        let (mouth, wide) = (self.mouth(), self.surface.wide as f64);
        speed.1 > 0.0 && (middle.0 - mouth.0).abs() < wide * 0.4 && (middle.1 - mouth.1 + wide * 0.3).abs() < wide * 0.35
    }

    fn tick(&mut self, seconds: f64, wanted: bool) {
        let toward = |now: f64, goal: f64, pace: f64| if now < goal { (now + pace).min(goal) } else { (now - pace).max(goal) };
        self.seen = toward(self.seen, if wanted || self.gulp > 0.0 { 1.0 } else { 0.0 }, seconds / 0.35);
        self.lid = toward(self.lid, if self.open || self.awaits || self.gulp > GULP * 0.6 { 1.0 } else { 0.0 }, seconds / 0.2);
        self.gulp = (self.gulp - seconds).max(0.0);
        let Some(strip) = self.sprites.ready("bin") else { return };
        let hop = if self.gulp > 0.0 && self.gulp < GULP * 0.6 { (std::f64::consts::PI * self.gulp / (GULP * 0.6)).sin() * (HOP * self.zoom) as f64 } else { 0.0 };
        let next = ((self.lid * (strip.len() - 1) as f64).round() as usize, hop.round() as i32, (self.seen * 255.0) as u8);
        if self.drawn == Some(next) { return; }
        self.drawn = Some(next);
        let (wide, tall) = (self.surface.wide, self.surface.tall);
        self.surface.pixels().fill(0);
        strip.draw(next.0, 0.0, (HOP * self.zoom).round() - next.1 as f32, wide as f32, self.surface.pixels(), wide as usize, (0, 0, wide, tall));
        self.surface.alpha = next.2;
        self.surface.show(self.window, self.at.0 + self.shift, self.at.1, None);
    }
}

impl Crowd {
    pub fn poked(&mut self) -> bool {
        if self.last.is_none_or(|l| l.elapsed() > Duration::from_millis(1200)) { self.clicks = 0; }
        self.last = Some(Instant::now());
        self.clicks += 1;
        self.clicks >= 5 && self.members.len() < MOST
    }

    pub fn welcome(&mut self, body: Companion, looks: Looks) { self.members.push(Extra { body, looks, late: 0.0, sinks: None }); }

    pub fn wants_bin(&self) -> bool { self.bin.is_none() && !self.members.is_empty() }

    pub fn bin_size(zoom: f32) -> (i32, i32) { Bin::size(zoom) }

    pub fn install(&mut self, gfx: &Gfx, window: HWND, s: &Settings, beside: &Companion) {
        let (room, spot) = (beside.room(), beside.spot());
        let left = (spot.0 + spot.2) / 2 > room.0 + (room.2 - room.0) * 3 / 4;
        match Bin::new(gfx, window, s, beside.zoom(), room, left, beside.shift()) { Some(b) => { self.bin = Some(b); lift(window); } None => drop_window(window) }
    }

    pub fn find(&self, window: HWND) -> Option<usize> { self.members.iter().position(|m| m.body.window == window) }

    pub fn window(&self, k: usize) -> HWND { self.members[k].body.window }

    pub fn way(&self, k: usize) -> Option<((i32, i32), (i32, i32))> { let (from, to) = (self.members.get(k)?.body.middle(), self.bin.as_ref()?.mouth()); Some(((from.0 as i32, from.1 as i32), (to.0 as i32, to.1 as i32 - 60))) }

    pub fn owns_bin(&self, window: HWND) -> bool { self.bin.as_ref().is_some_and(|b| b.window == window) }

    pub fn press(&mut self, k: usize, at: (i32, i32)) { let m = &mut self.members[k]; if m.sinks.is_none() { m.body.press(at); lift(m.body.window); if let Some(b) = &self.bin { lift(b.window); } } }

    pub fn drag(&mut self, k: usize, at: (i32, i32), s: &Settings) {
        let m = &mut self.members[k];
        if m.sinks.is_some() { return; }
        m.body.drag(at, s);
        if let Some(b) = &mut self.bin { b.open = m.body.dragged() && b.takes(m.body.spot()); }
    }

    pub fn release(&mut self, k: usize) {
        let m = &mut self.members[k];
        if m.sinks.is_some() { return; }
        let dragged = m.body.dragged();
        m.body.drop();
        let Some(b) = &mut self.bin else { return };
        b.open = false;
        if !dragged || !b.takes(m.body.spot()) { return; }
        m.sinks = Some((0.0, m.body.place()));
        b.gulp = GULP + SINK;
    }

    pub fn update(&mut self, working: usize, music: bool) {
        for m in &mut self.members { m.body.mingle(working, music); }
    }

    pub fn tick(&mut self, seconds: f64, c: &Context) {
        let mouth = self.bin.as_ref().map(Bin::mouth);
        let pace = if self.members.len() > 8 { 1.0 / 13.0 } else { 0.0 };
        for m in &mut self.members {
            if let (Some((time, from)), Some(to)) = (&mut m.sinks, mouth) {
                *time += seconds;
                let part = (*time / SINK).min(1.0);
                m.body.sink(*from, to, part);
            }
            m.late += seconds;
            if m.late < pace && m.body.calm() { continue; }
            m.body.tick(std::mem::take(&mut m.late), c);
        }
        if let Some(b) = &mut self.bin {
            b.awaits = false;
            for m in self.members.iter_mut().filter(|m| m.sinks.is_none()) {
                let Some(speed) = m.body.falls() else { continue };
                let middle = m.body.middle();
                b.awaits |= b.near(middle);
                if b.swallows(middle, speed) { m.sinks = Some((0.0, m.body.place())); b.gulp = GULP + SINK; }
            }
        }
        self.members.retain(|m| { let gone = m.sinks.is_some_and(|s| s.0 >= SINK); if gone { drop_window(m.body.window); } !gone });
        let wanted = !self.members.is_empty();
        if let Some(b) = &mut self.bin { b.tick(seconds, wanted); }
        if self.bin.as_ref().is_some_and(|b| !wanted && b.seen <= 0.0 && b.drawn.is_some()) { drop_window(self.bin.take().unwrap().window); }
    }

    pub fn rate(&self, s: &Settings) -> f64 {
        let bin = self.bin.as_ref().is_some_and(|b| b.gulp > 0.0 || b.drawn.is_none() || b.lid > 0.0 || b.open || b.awaits || b.seen < 1.0);
        self.members.iter().map(|m| m.body.rate(s)).fold(if bin { 60.0 } else { 0.0 }, f64::max)
    }

    pub fn show(&self, on: bool) {
        for w in self.members.iter().map(|m| m.body.window).chain(self.bin.iter().map(|b| b.window)) { unsafe { let _ = ShowWindow(w, if on { SW_SHOWNOACTIVATE } else { SW_HIDE }); } }
    }

    pub fn lift(&self) { for w in self.members.iter().map(|m| m.body.window).chain(self.bin.iter().map(|b| b.window)) { lift(w); } }

    pub fn clear(&mut self) -> Vec<((f64, f64), Looks)> {
        let places = self.members.iter().filter(|m| m.sinks.is_none()).map(|m| (m.body.middle(), m.looks.clone())).collect();
        for m in self.members.drain(..) { drop_window(m.body.window); }
        if let Some(b) = self.bin.take() { drop_window(b.window); }
        places
    }

    pub fn hurl(&mut self, k: usize, speed: (f64, f64)) { if let Some(m) = self.members.get_mut(k) { m.body.hurl(speed); } }

    pub fn tell(&self) -> String { format!("{} mascottes {:?} {:?}, poubelle {:?}", self.members.len(), self.members.iter().map(|m| m.body.spot()).map(|s| (s.0, s.1)).collect::<Vec<_>>(), self.members.iter().map(|m| m.looks.iter().find(|l| l.0 == "mascot-id").map(|l| l.1.as_str()).unwrap_or("")).collect::<Vec<_>>(), self.bin.as_ref().map(|b| (b.at, b.surface.wide, b.surface.tall, b.open, b.drawn))) }

    pub fn image(&mut self, k: usize) -> Vec<u8> { if let Some(m) = self.members.get_mut(k) { m.body.image() } else if let Some(b) = &mut self.bin { [&b.surface.wide.to_le_bytes()[..], &b.surface.tall.to_le_bytes()[..], b.surface.pixels()].concat() } else { Vec::new() } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_from_the_fifth_quick_click() {
        let mut crowd = Crowd::default();
        let told: Vec<bool> = (0..7).map(|_| crowd.poked()).collect();
        assert_eq!(told, [false, false, false, false, true, true, true]);
        crowd.last = Some(Instant::now() - Duration::from_secs(2));
        assert!(!crowd.poked());
    }
}

use crate::gfx::{at, Font, Gfx, Painter, Rect};
use crate::look::{veil, Look};
use windows::core::Interface;
use windows::Win32::Foundation::BOOL;
use windows::Win32::Graphics::DirectWrite::*;

const FONT: Font = Font { wraps: true, ..Font::text(14.5) };
const TALLEST: f32 = 140.0;
const MOST: usize = 8000;

#[derive(Default)]
pub struct Editor { chars: Vec<char>, caret: usize, anchor: usize, back: f32, tall: f32, layout: Option<IDWriteTextLayout>, pub lit: bool, pub locked: bool, undone: Vec<(Vec<char>, usize)>, half: Option<u16> }

impl Editor {
    pub fn text(&self) -> String { self.chars.iter().collect() }

    pub fn clear(&mut self) { *self = Editor { lit: true, ..Default::default() }; }

    fn place16(&self, index: usize) -> u32 { self.chars[..index].iter().map(|c| c.len_utf16() as u32).sum() }

    fn index_of(&self, place: u32) -> usize { let mut seen = 0; self.chars.iter().position(|c| { let here = seen >= place; seen += c.len_utf16() as u32; here }).unwrap_or(self.chars.len()) }

    pub fn fit(&mut self, gfx: &Gfx, wide: f32) -> f32 {
        self.layout = gfx.layout(&self.text(), FONT, wide.max(1.0), 100_000.0).ok();
        self.tall = self.layout.as_ref().map(|l| gfx.size(l).1).unwrap_or(20.0).max(20.0);
        let shown = self.tall.min(TALLEST);
        let (_, y, h) = self.spot(self.caret);
        if y < self.back { self.back = y; } else if y + h > self.back + shown { self.back = y + h - shown; }
        self.back = self.back.clamp(0.0, (self.tall - shown).max(0.0));
        shown.max(24.0)
    }

    fn spot(&self, index: usize) -> (f32, f32, f32) {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        if let Some(l) = &self.layout { unsafe { let _ = l.HitTestTextPosition(self.place16(index), false, &mut x, &mut y, &mut m); } }
        (x, y, if m.height > 0.0 { m.height } else { 19.0 })
    }

    fn under(&self, x: f32, y: f32) -> usize {
        let (mut after, mut inside, mut m) = (BOOL(0), BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        let Some(l) = &self.layout else { return 0 };
        unsafe { let _ = l.HitTestPoint(x, y + self.back, &mut after, &mut inside, &mut m); }
        self.index_of(m.textPosition + if after.as_bool() { m.length } else { 0 })
    }

    pub fn paint(&self, g: &Painter, look: &Look, r: Rect) {
        let top = r.y + (r.h - self.tall).max(0.0) / 2.0 - self.back;
        g.clip(r);
        if let Some(l) = &self.layout {
            let (from, to) = self.span();
            if from < to {
                let (start, length) = (self.place16(from), self.place16(to) - self.place16(from));
                let mut runs = vec![DWRITE_HIT_TEST_METRICS::default(); 400];
                let mut count = 0;
                if unsafe { l.HitTestTextRange(start, length, 0.0, 0.0, Some(&mut runs), &mut count) }.is_ok() {
                    for m in runs.iter().take(count as usize) { g.fill(Rect { x: r.x + m.left, y: top + m.top, w: m.width.max(4.0), h: m.height }, [0.0; 4], &g.solid(veil(look.clay, 0x70)).cast().unwrap()); }
                }
            }
            g.lay(r.x, top, l, if self.locked { look.muted } else { look.text });
        }
        if self.lit && !self.locked {
            let (x, y, h) = self.spot(self.caret);
            g.line(at(r.x + x + 0.75, top + y + 1.0), at(r.x + x + 0.75, top + y + h - 1.0), 1.5, look.text);
        }
        g.unclip();
    }

    fn span(&self) -> (usize, usize) { (self.caret.min(self.anchor), self.caret.max(self.anchor)) }

    fn keep(&mut self) { if self.undone.last().is_none_or(|u| u.0 != self.chars) { self.undone.push((self.chars.clone(), self.caret)); if self.undone.len() > 200 { self.undone.remove(0); } } }

    pub fn put(&mut self, text: &str) {
        self.keep();
        let (from, to) = self.span();
        let fresh: Vec<char> = text.chars().filter(|c| !c.is_control()).take(MOST.saturating_sub(self.chars.len() - (to - from))).collect();
        self.caret = from + fresh.len();
        self.anchor = self.caret;
        self.chars.splice(from..to, fresh);
    }

    pub fn unit(&mut self, unit: u16) {
        if self.locked { return; }
        match unit {
            0xD800..=0xDBFF => self.half = Some(unit),
            0xDC00..=0xDFFF => if let Some(high) = self.half.take() { self.put(&String::from_utf16_lossy(&[high, unit])); },
            32.. if unit != 127 => self.put(&String::from_utf16_lossy(&[unit])),
            _ => {}
        }
    }

    fn word(&self, forward: bool) -> usize {
        let mut i = self.caret;
        if forward {
            while i < self.chars.len() && !self.chars[i].is_whitespace() { i += 1; }
            while i < self.chars.len() && self.chars[i].is_whitespace() { i += 1; }
        } else {
            while i > 0 && self.chars[i - 1].is_whitespace() { i -= 1; }
            while i > 0 && !self.chars[i - 1].is_whitespace() { i -= 1; }
        }
        i
    }

    fn go(&mut self, to: usize, extend: bool) { self.caret = to.min(self.chars.len()); if !extend { self.anchor = self.caret; } }

    pub fn point(&mut self, x: f32, y: f32, extend: bool) { let to = self.under(x, y); self.go(to, extend); self.lit = true; }

    pub fn key(&mut self, key: u16, ctrl: bool, shift: bool) -> Option<String> {
        self.lit = true;
        let (from, to) = self.span();
        let picked: String = self.chars[from..to].iter().collect();
        match key {
            0x25 => { let next = if ctrl { self.word(false) } else if from < to && !shift { from } else { self.caret.saturating_sub(1) }; self.go(next, shift); }
            0x27 => { let next = if ctrl { self.word(true) } else if from < to && !shift { to } else { self.caret + 1 }; self.go(next, shift); }
            0x26 | 0x28 => { let (x, y, h) = self.spot(self.caret); let next = self.under(x, y - self.back + if key == 0x26 { -h * 0.5 } else { h * 1.5 }); self.go(next, shift); }
            0x24 | 0x23 if ctrl => self.go(if key == 0x24 { 0 } else { self.chars.len() }, shift),
            0x24 | 0x23 => { let (_, y, h) = self.spot(self.caret); let next = self.under(if key == 0x24 { -1.0 } else { 100_000.0 }, y - self.back + h / 2.0); self.go(next, shift); }
            0x41 if ctrl => { self.anchor = 0; self.caret = self.chars.len(); }
            0x43 if ctrl && from < to => return Some(picked),
            _ if self.locked => {}
            0x58 if ctrl && from < to => { self.put(""); return Some(picked); }
            0x5A if ctrl => if let Some((chars, caret)) = self.undone.pop() { self.chars = chars; self.go(caret, false); },
            0x08 | 0x2E => { if from == to { self.anchor = match (key, ctrl) { (0x08, true) => self.word(false), (0x08, _) => self.caret.saturating_sub(1), (_, true) => self.word(true), _ => (self.caret + 1).min(self.chars.len()) }; } self.put(""); }
            _ => {}
        }
        None
    }
}

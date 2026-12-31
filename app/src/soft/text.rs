use super::{Face, Font, Rect};
use cosmic_text::fontdb::{Database, FaceInfo, Family, Stretch, Style, Weight, ID};
use cosmic_text::{Align, Attrs, AttrsList, CacheKey, CacheKeyFlags, FontSystem, Hinting, LayoutGlyph, ShapeLine, Shaping, SwashCache, SwashContent, Wrap};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::thread::JoinHandle;

const TITLE: &[&str] = &["SF Pro Display", "Inter Display"];
const TEXT: &[&str] = &["Segoe UI Variable", ".SF NS", "System Font", ".SF NS Text", "SF Pro Text", "SF Pro", "Helvetica Neue", "Inter", "Inter Variable", "Adwaita Sans", "Noto Sans", "Cantarell", "Ubuntu", "Ubuntu Sans", "Open Sans", "Roboto", "DejaVu Sans", "Liberation Sans", "Helvetica", "Arial", "FreeSans"];
const CODE: &[&str] = &["Cascadia Mono", "SF Mono", ".SF NS Mono", "Menlo", "JetBrains Mono", "DejaVu Sans Mono", "Noto Sans Mono", "Adwaita Mono", "Ubuntu Mono", "Ubuntu Sans Mono", "Fira Mono", "Hack", "Liberation Mono", "Consolas", "FreeMono"];
const HINDI: &[&str] = &["Kohinoor Devanagari", "Devanagari Sangam MN", "Devanagari MT", "Noto Sans Devanagari", "Noto Sans Devanagari UI", "Lohit Devanagari", "Nirmala UI", "Mangal", "FreeSans"];
const JAPANESE: &[&str] = &["Hiragino Sans", "Hiragino Kaku Gothic ProN", "Noto Sans CJK JP", "Noto Sans JP", "Source Han Sans", "Source Han Sans JP", "IPAPGothic", "IPAGothic", "TakaoPGothic", "VL PGothic", "Yu Gothic UI", "Yu Gothic"];
const KOREAN: &[&str] = &["Apple SD Gothic Neo", "Noto Sans CJK KR", "Noto Sans KR", "Source Han Sans K", "Source Han Sans KR", "NanumGothic", "Nanum Gothic", "UnDotum", "Baekmuk Gulim", "Malgun Gothic"];
const CHINESE: &[&str] = &["PingFang SC", "Hiragino Sans GB", "Heiti SC", "Noto Sans CJK SC", "Noto Sans SC", "Source Han Sans SC", "Source Han Sans CN", "WenQuanYi Micro Hei", "WenQuanYi Zen Hei", "Droid Sans Fallback", "Microsoft YaHei UI", "Microsoft YaHei"];
const EMOJI: &[&str] = &["Apple Color Emoji", "Noto Color Emoji", "Twemoji", "Twitter Color Emoji", "JoyPixels", "Segoe UI Emoji", "Noto Emoji", "Symbola"];
const SYMBOLS: &[&str] = &["Apple Symbols", "Noto Sans Symbols", "Noto Sans Symbols2", "Noto Sans Symbols 2", "Noto Sans Math", "Segoe UI Symbol", "Symbola"];
const SHARP: CacheKeyFlags = if cfg!(target_os = "macos") { CacheKeyFlags::DISABLE_HINTING } else { CacheKeyFlags::empty() };
const WGHT: u32 = u32::from_be_bytes(*b"wght");
const MOST_FAILED_HUNTS: u32 = 60;
const KEPT_TEXTS: usize = 1500;
const KEPT_TILES: usize = 6000;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum East { China, Japan, Korea }

struct Kin { name: String, faces: Vec<(u16, ID)>, spread: Option<(f32, f32)> }

impl Kin {
    fn weight(&self, wanted: u16) -> u16 {
        if let Some((least, most)) = self.spread { return (wanted as f32).clamp(least, most) as u16; }
        self.faces.iter().map(|f| f.0).min_by_key(|w| (w.abs_diff(wanted), u16::MAX - w)).unwrap_or(wanted)
    }

    fn plain(&self) -> Option<(u16, ID)> { self.faces.iter().copied().min_by_key(|f| f.0.abs_diff(400)) }

    fn attrs(&self, wanted: u16, flags: CacheKeyFlags) -> Attrs<'_> { Attrs::new().family(Family::Name(&self.name)).weight(Weight(self.weight(wanted))).cache_key_flags(flags) }
}

struct Paragraph { text: String, start: u32, line: ShapeLine }

struct Tail { dots: Vec<LayoutGlyph>, wide: f32, space: f32 }

pub struct Shaped { font: Font, pitch: f32, base: f32, paragraphs: Vec<Paragraph>, tail: Rc<Tail>, natural: OnceCell<Rc<Laid>>, recent: RefCell<Vec<(u32, u32, Rc<Laid>)>> }

struct Line { glyphs: Vec<LayoutGlyph>, paragraph: usize, from: usize, to: usize, w: f32, hang: f32 }

struct Laid { lines: Vec<Line>, w: f32 }

#[derive(Clone)]
pub struct Layout { shaped: Rc<Shaped>, laid: RefCell<Rc<Laid>> }

pub struct Tile { pub left: i32, pub top: i32, pub wide: usize, pub tall: usize, pub colored: bool, pub data: Vec<u8> }

type Texts = HashMap<(u32, u32, u8, bool, u8), HashMap<Box<str>, Rc<Shaped>>>;

pub struct Type { fonts: RefCell<Fonts>, fresh: RefCell<(Texts, usize)>, stale: RefCell<Texts>, tiles: RefCell<HashMap<CacheKey, Option<Rc<Tile>>>> }

struct Fonts {
    scan: Option<JoinHandle<Database>>,
    all: Database,
    system: FontSystem,
    ink: SwashCache,
    kins: HashMap<String, Option<Rc<Kin>>>,
    mains: HashMap<u8, Option<Rc<Kin>>>,
    picks: HashMap<(char, u8, bool, East), Option<Rc<Kin>>>,
    tails: HashMap<(u32, u32, u8, bool, u8), Rc<Tail>>,
    extras: Vec<Rc<Kin>>,
    leaning: East,
    failed_hunts: u32,
}

fn scan() -> Database {
    let mut all = Database::new();
    all.load_system_fonts();
    for folder in std::env::var("XDG_DATA_DIRS").unwrap_or_default().split(':').filter(|f| f.starts_with('/') && !f.starts_with("/usr/share") && !f.starts_with("/usr/local/share")) { all.load_fonts_dir(std::path::Path::new(folder).join("fonts")); }
    all
}

fn within(c: char, blocks: &[(u32, u32)]) -> bool { blocks.iter().any(|b| (b.0..=b.1).contains(&(c as u32))) }

fn colorful(c: char) -> bool {
    within(c, &[(0x1F000, 0x1FAFF), (0x231A, 0x231B), (0x23E9, 0x23EC), (0x23F0, 0x23F0), (0x23F3, 0x23F3), (0x25FD, 0x25FE), (0x2614, 0x2615), (0x2648, 0x2653), (0x267F, 0x267F), (0x2693, 0x2693), (0x26A1, 0x26A1), (0x26AA, 0x26AB), (0x26BD, 0x26BE), (0x26C4, 0x26C5), (0x26CE, 0x26CE), (0x26D4, 0x26D4),
        (0x26EA, 0x26EA), (0x26F2, 0x26F3), (0x26F5, 0x26F5), (0x26FA, 0x26FA), (0x26FD, 0x26FD), (0x2705, 0x2705), (0x270A, 0x270B), (0x2728, 0x2728), (0x274C, 0x274C), (0x274E, 0x274E), (0x2753, 0x2755), (0x2757, 0x2757), (0x2795, 0x2797), (0x27B0, 0x27B0), (0x27BF, 0x27BF), (0x2B1B, 0x2B1C), (0x2B50, 0x2B50), (0x2B55, 0x2B55)])
}

fn joins(c: char) -> bool { within(c, &[(0x300, 0x36F), (0x200B, 0x200F), (0x2060, 0x2064), (0x20D0, 0x20FF), (0xFE00, 0xFE0F), (0xFEFF, 0xFEFF), (0x1F3FB, 0x1F3FF), (0xE0020, 0xE007F)]) }

fn hindi(c: char) -> bool { within(c, &[(0x900, 0x97F), (0x1CD0, 0x1CFF), (0xA8E0, 0xA8FF)]) }
fn kana(c: char) -> bool { within(c, &[(0x3040, 0x30FF), (0x31F0, 0x31FF), (0xFF66, 0xFF9F)]) }
fn hangul(c: char) -> bool { within(c, &[(0x1100, 0x11FF), (0x3130, 0x318F), (0xA960, 0xA97F), (0xAC00, 0xD7FF)]) }
fn eastern(c: char) -> bool { within(c, &[(0x2E80, 0xA4CF), (0xF900, 0xFAFF), (0xFE30, 0xFE4F), (0xFF00, 0xFFEF), (0x20000, 0x3FFFF)]) }

fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\r' if chars.peek() == Some(&'\n') => '\u{200B}',
            '\r' | '\u{B}' | '\u{C}' | '\u{85}' | '\u{2028}' | '\u{2029}' => '\n',
            '\n' | '\t' => c,
            _ if c.is_control() => ' ',
            _ => c,
        });
    }
    out
}

impl Fonts {
    fn new() -> Fonts {
        let tongue = crate::clock::language();
        Fonts {
            scan: std::thread::Builder::new().spawn(scan).ok(), all: Database::new(), system: FontSystem::new_with_locale_and_db("en-US".into(), Database::new()), ink: SwashCache::new(),
            kins: HashMap::new(), mains: HashMap::new(), picks: HashMap::new(), tails: HashMap::new(), extras: Vec::new(), failed_hunts: 0,
            leaning: if tongue.starts_with("ja") { East::Japan } else if tongue.starts_with("ko") { East::Korea } else { East::China },
        }
    }

    fn open(&mut self, name: &str) -> Option<Rc<Kin>> {
        if let Some(known) = self.kins.get(name) { return known.clone(); }
        let upright: Vec<FaceInfo> = self.all.faces().filter(|f| f.style == Style::Normal && f.families.iter().any(|(n, _)| n == name)).cloned().collect();
        let normal = upright.iter().any(|f| f.stretch == Stretch::Normal);
        let mut kin = Kin { name: name.into(), faces: Vec::new(), spread: None };
        for info in upright.into_iter().filter(|f| !normal || f.stretch == Stretch::Normal) {
            let weight = info.weight;
            let id = self.system.db_mut().push_face_info(info);
            let Some(font) = self.system.get_font(id, weight) else { self.system.db_mut().remove_face(id); continue };
            if let Some(axis) = font.as_swash().variations().find_by_tag(WGHT) { kin.spread = Some((axis.min_value(), axis.max_value())); }
            kin.faces.push((weight.0, id));
        }
        let found = (!kin.faces.is_empty()).then(|| Rc::new(kin));
        self.kins.insert(name.into(), found.clone());
        found
    }

    fn covers(&mut self, kin: &Kin, c: char) -> bool {
        let Some((weight, id)) = kin.plain() else { return false };
        let Some(font) = self.system.get_font(id, Weight(weight)) else { return false };
        let glyph = font.as_swash().charmap().map(c);
        if glyph == 0 || c.is_whitespace() { return glyph != 0; }
        let key = CacheKey::new(id, glyph, 16.0, (0.0, 0.0), Weight(weight), SHARP).0;
        self.ink.get_image_uncached(&mut self.system, key).is_some_and(|i| i.placement.width > 0 && !i.data.is_empty())
    }

    fn first(&mut self, names: &[&str], c: char) -> Option<Rc<Kin>> { names.iter().find_map(|name| self.open(name).filter(|kin| self.covers(kin, c))) }

    fn hunt(&mut self, c: char, wanted: impl Fn(&FaceInfo) -> bool) -> Option<Rc<Kin>> {
        let mut names: Vec<(u16, String)> = Vec::new();
        for face in self.all.faces().filter(|f| f.style == Style::Normal && wanted(f)) {
            let Some((name, _)) = face.families.first() else { continue };
            if names.iter().any(|n| n.1 == *name) { continue; }
            let has = self.all.with_face_data(face.id, |data, index| swash::FontRef::from_index(data, index as usize).is_some_and(|f| f.charmap().map(c) != 0));
            if has == Some(true) { names.push((face.weight.0.abs_diff(400), name.clone())); }
        }
        names.sort();
        names.iter().find_map(|(_, name)| self.open(name).filter(|kin| self.covers(kin, c)))
    }

    fn main(&mut self, face: Face) -> Option<Rc<Kin>> {
        if let Some(known) = self.mains.get(&(face as u8)) { return known.clone(); }
        if let Some(all) = self.scan.take().and_then(|s| s.join().ok()) { self.all = all; }
        let found = match face {
            Face::Title => self.first(TITLE, 'a').or_else(|| self.main(Face::Text)),
            Face::Text => self.first(TEXT, 'a').or_else(|| self.hunt('a', |f| !f.monospaced)).or_else(|| self.hunt('a', |_| true)),
            Face::Code => self.first(CODE, 'a').or_else(|| self.hunt('a', |f| f.monospaced)).or_else(|| self.main(Face::Text)),
        };
        self.mains.insert(face as u8, found.clone());
        found
    }

    fn pick(&mut self, c: char, face: Face, vivid: bool) -> Option<Rc<Kin>> {
        let key = (c, face as u8, vivid, self.leaning);
        if let Some(known) = self.picks.get(&key) { return known.clone(); }
        let main = self.main(face);
        let found = if vivid { self.first(EMOJI, c) } else { None }.or_else(|| main.clone().filter(|m| self.covers(m, c))).or_else(|| self.borrow(c)).or(main);
        self.picks.insert(key, found.clone());
        found
    }

    fn borrow(&mut self, c: char) -> Option<Rc<Kin>> {
        let own: &[&[&str]] = match self.leaning {
            _ if hindi(c) => &[HINDI],
            _ if kana(c) => &[JAPANESE, CHINESE, KOREAN],
            _ if hangul(c) => &[KOREAN, CHINESE, JAPANESE],
            _ if !eastern(c) => &[],
            East::China => &[CHINESE, JAPANESE, KOREAN],
            East::Japan => &[JAPANESE, CHINESE, KOREAN],
            East::Korea => &[KOREAN, CHINESE, JAPANESE],
        };
        for names in own.iter().chain(&[SYMBOLS, TEXT, CODE, EMOJI]) { if let Some(kin) = self.first(names, c) { return Some(kin); } }
        for kin in self.extras.clone() { if self.covers(&kin, c) { return Some(kin); } }
        if self.failed_hunts >= MOST_FAILED_HUNTS { return None; }
        let found = self.hunt(c, |_| true);
        match &found { Some(kin) => self.extras.push(kin.clone()), None => self.failed_hunts += 1 }
        found
    }

    fn lean(&mut self, text: &str) {
        let (mut plain, mut kanas, mut hanguls) = (0, 0, 0);
        for c in text.chars().filter(|c| *c as u32 >= 0x1100) { if kana(c) { kanas += 1; } else if hangul(c) { hanguls += 1; } else if eastern(c) && c.is_alphabetic() { plain += 1; } }
        if hanguls > 0 { self.leaning = East::Korea; } else if kanas > 0 { self.leaning = East::Japan; } else if plain > 5 { self.leaning = East::China; }
    }

    fn line(&mut self, text: &str, font: Font, main: &Rc<Kin>) -> ShapeLine {
        let weight = match font.weight { 0 => 400, 1 => 600, _ => 700 };
        let mut attrs = AttrsList::new(&main.attrs(weight, SHARP));
        if !text.is_ascii() {
            let mut run: Option<(Range<usize>, Rc<Kin>)> = None;
            let mut chars = text.char_indices().peekable();
            while let Some((at, c)) = chars.next() {
                let to = at + c.len_utf8();
                let vivid = match chars.peek() { Some((_, '\u{FE0E}')) => false, Some((_, '\u{FE0F}' | '\u{20E3}')) => true, _ => colorful(c) };
                let kin = match &run {
                    Some((r, k)) if joins(c) && r.end == at => k.clone(),
                    _ if c.is_ascii() && !vivid => main.clone(),
                    _ => self.pick(c, font.face, vivid).unwrap_or_else(|| main.clone()),
                };
                if let Some((r, k)) = &mut run { if Rc::ptr_eq(k, &kin) { r.end = to; continue; } }
                if let Some((r, k)) = run.replace((at..to, kin)) { if !Rc::ptr_eq(&k, main) { attrs.add_span(r, &k.attrs(weight, CacheKeyFlags::DISABLE_HINTING)); } }
            }
            if let Some((r, k)) = run { if !Rc::ptr_eq(&k, main) { attrs.add_span(r, &k.attrs(weight, CacheKeyFlags::DISABLE_HINTING)); } }
        }
        ShapeLine::new(&mut self.system, text, &attrs, Shaping::Advanced, 4)
    }

    fn tail(&mut self, font: Font, main: &Rc<Kin>) -> Rc<Tail> {
        if let Some(known) = self.tails.get(&font.key()) { return known.clone(); }
        let measured = |line: ShapeLine| line.layout(font.size, None, Wrap::None, Some(Align::Left), None, Hinting::Disabled).into_iter().next().map(|l| (l.glyphs, l.w)).unwrap_or_default();
        let (dots, wide) = measured(self.line("…", font, main));
        let space = measured(self.line("a a", font, main)).1 - measured(self.line("aa", font, main)).1;
        let tail = Rc::new(Tail { dots, wide, space: space.max(0.0) });
        self.tails.insert(font.key(), tail.clone());
        tail
    }

    fn shape(&mut self, text: &str, font: Font) -> Shaped {
        let (pitch, base) = if font.line > 0.0 { (font.line, font.line * 0.5 + font.size * 0.36) } else { (font.size * 1.33, font.size * 1.079) };
        let mut paragraphs = Vec::new();
        let mut tail = Rc::new(Tail { dots: Vec::new(), wide: 0.0, space: 0.0 });
        if let Some(main) = self.main(font.face) {
            if !text.is_ascii() { self.lean(text); }
            tail = self.tail(font, &main);
            let mut start = 0;
            for part in clean(text).split('\n') {
                paragraphs.push(Paragraph { line: self.line(part, font, &main), text: part.into(), start });
                start += part.encode_utf16().count() as u32 + 1;
            }
        }
        Shaped { font, pitch, base, paragraphs, tail, natural: OnceCell::new(), recent: RefCell::default() }
    }
}

impl Shaped {
    fn build(&self, wide: Option<f32>) -> Laid {
        let mut lines: Vec<Line> = Vec::new();
        let wrap = if self.font.wraps && wide.is_some() { Wrap::WordOrGlyph } else { Wrap::None };
        for (paragraph, p) in self.paragraphs.iter().enumerate() {
            let first = lines.len();
            for l in p.line.layout(self.font.size, wide.filter(|_| wrap != Wrap::None), wrap, Some(Align::Left), None, Hinting::Disabled) {
                let before = if lines.len() > first { lines[lines.len() - 1].to } else { 0 };
                let from = l.glyphs.iter().map(|g| g.start).min().unwrap_or(before);
                let to = l.glyphs.iter().map(|g| g.end).max().unwrap_or(from);
                lines.push(Line { glyphs: l.glyphs, paragraph, from, to, w: l.w, hang: 0.0 });
            }
            if lines.len() == first { lines.push(Line { glyphs: Vec::new(), paragraph, from: 0, to: 0, w: 0.0, hang: 0.0 }); }
            for i in first..lines.len() {
                let next = if i + 1 < lines.len() { lines[i + 1].from } else { p.text.len() };
                let lost = p.text.get(lines[i].to..next).map(|t| t.chars().count()).unwrap_or(0);
                lines[i].hang = lost as f32 * self.tail.space;
            }
        }
        if lines.is_empty() { lines.push(Line { glyphs: Vec::new(), paragraph: 0, from: 0, to: 0, w: 0.0, hang: 0.0 }); }
        let w = lines.iter().map(|l| l.w + l.hang).fold(0.0, f32::max);
        Laid { lines, w }
    }

    fn flow(&self, wide: f32, tall: f32) -> Rc<Laid> {
        let natural = self.natural.get_or_init(|| Rc::new(self.build(None)));
        let most = ((tall + 0.05) / self.pitch).floor().max(1.0) as usize;
        if natural.w <= wide + 0.05 && natural.lines.len() <= most { return natural.clone(); }
        let key = (wide.to_bits(), tall.to_bits());
        if let Some(known) = self.recent.borrow().iter().find(|r| (r.0, r.1) == key) { return known.2.clone(); }
        let mut laid = self.build(Some(wide));
        let cut = laid.lines.len() > most;
        laid.lines.truncate(most);
        let last = laid.lines.len() - 1;
        for (i, line) in laid.lines.iter_mut().enumerate() {
            let text = &self.paragraphs.get(line.paragraph).map(|p| p.text.as_str()).unwrap_or("");
            let inked = line.glyphs.iter().rev().find(|g| text.get(g.start..g.end).is_some_and(|t| !t.trim().is_empty())).map(|g| g.x + g.w).unwrap_or(0.0);
            if (cut && i == last) || (!self.font.wraps && inked > wide + 0.05) { self.trim(line, wide); }
        }
        laid.w = laid.lines.iter().map(|l| l.w + l.hang).fold(0.0, f32::max);
        let laid = Rc::new(laid);
        let mut recent = self.recent.borrow_mut();
        if recent.len() > 3 { recent.remove(0); }
        recent.push((key.0, key.1, laid.clone()));
        laid
    }

    fn trim(&self, line: &mut Line, wide: f32) {
        let mut end = line.glyphs.last().map(|g| g.x + g.w).unwrap_or(0.0);
        while end + self.tail.wide > wide {
            let Some(start) = line.glyphs.last().map(|g| g.start) else { break };
            while line.glyphs.last().is_some_and(|g| g.start == start) { if let Some(g) = line.glyphs.pop() { end = g.x; } }
        }
        line.to = line.glyphs.iter().map(|g| g.end).max().unwrap_or(line.from);
        line.glyphs.extend(self.tail.dots.iter().map(|g| LayoutGlyph { x: g.x + end, start: line.to, end: line.to, ..g.clone() }));
        line.w = end + self.tail.wide;
        line.hang = 0.0;
    }

    fn place(&self, place: u32) -> (usize, usize) {
        let i = self.paragraphs.iter().rposition(|p| p.start <= place).unwrap_or(0);
        let Some(p) = self.paragraphs.get(i) else { return (0, 0) };
        let mut left = place - p.start;
        (i, p.text.char_indices().find(|(_, c)| { let here = left == 0; left = left.saturating_sub(c.len_utf16() as u32); here }).map(|c| c.0).unwrap_or(p.text.len()))
    }

    fn unit(&self, paragraph: usize, at: usize) -> u32 { self.paragraphs.get(paragraph).map(|p| p.start + p.text.get(..at).unwrap_or(&p.text).encode_utf16().count() as u32).unwrap_or(0) }
}

impl Line {
    fn end(&self) -> f32 { self.glyphs.last().map(|g| g.x + g.w).unwrap_or(0.0) }

    fn edge(&self, at: usize) -> f32 {
        if let Some(g) = self.glyphs.iter().find(|g| (g.start..g.end).contains(&at)) {
            let (left, right) = self.glyphs.iter().filter(|o| o.start == g.start).fold((g.x, g.x + g.w), |(a, b), o| (a.min(o.x), b.max(o.x + o.w)));
            return if g.level.is_rtl() { right } else { left };
        }
        if at > self.to { self.end() + self.hang } else { self.end() }
    }
}

impl Layout {
    pub fn resize(&self, wide: f32, tall: f32) { *self.laid.borrow_mut() = self.shaped.flow(wide, tall); }

    pub fn size(&self) -> (f32, f32) { let laid = self.laid.borrow(); (laid.w, laid.lines.len() as f32 * self.shaped.pitch) }

    fn spot(&self, laid: &Laid, place: u32) -> (usize, f32) {
        let (paragraph, at) = self.shaped.place(place);
        let line = laid.lines.iter().rposition(|l| (l.paragraph, l.from) <= (paragraph, at)).unwrap_or(0);
        (line, laid.lines[line].edge(at))
    }

    pub fn caret(&self, place: u32) -> (f32, f32, f32) {
        let (line, x) = self.spot(&self.laid.borrow(), place);
        (x, line as f32 * self.shaped.pitch, self.shaped.pitch)
    }

    pub fn under(&self, x: f32, y: f32) -> u32 {
        let laid = self.laid.borrow();
        let line = &laid.lines[((y / self.shaped.pitch).floor().max(0.0) as usize).min(laid.lines.len() - 1)];
        let at = match line.glyphs.iter().find(|g| g.w > 0.0 && x < g.x + g.w) {
            Some(g) => if (x > g.x + g.w / 2.0) != g.level.is_rtl() { g.end } else { g.start },
            None => line.to,
        };
        self.shaped.unit(line.paragraph, at)
    }

    pub fn runs(&self, start: u32, length: u32) -> Vec<Rect> {
        let laid = self.laid.borrow();
        let ((first, from), (last, to)) = (self.spot(&laid, start), self.spot(&laid, start + length));
        (first..=last).filter(|i| *i < last || to > 0.0 || first == last).map(|i| {
            let line = &laid.lines[i];
            let (a, b) = (if i == first { from } else { 0.0 }, if i == last { to } else { line.end() + line.hang });
            Rect { x: a.min(b), y: i as f32 * self.shaped.pitch, w: (b - a).abs(), h: self.shaped.pitch }
        }).collect()
    }

    pub fn each(&self, mut draw: impl FnMut(&LayoutGlyph, f32)) {
        for (i, line) in self.laid.borrow().lines.iter().enumerate() {
            let base = i as f32 * self.shaped.pitch + self.shaped.base;
            for g in &line.glyphs { draw(g, base); }
        }
    }
}

impl Type {
    pub fn new() -> Type { Type { fonts: RefCell::new(Fonts::new()), fresh: RefCell::default(), stale: RefCell::default(), tiles: RefCell::default() } }

    pub fn layout(&self, text: &str, font: Font, wide: f32, tall: f32) -> Layout {
        let shaped = self.shaped(text, font);
        Layout { laid: RefCell::new(shaped.flow(wide, tall)), shaped }
    }

    fn shaped(&self, text: &str, font: Font) -> Rc<Shaped> {
        let key = font.key();
        let (fresh, count) = &mut *self.fresh.borrow_mut();
        if let Some(known) = fresh.get(&key).and_then(|t| t.get(text)) { return known.clone(); }
        if *count >= KEPT_TEXTS { *self.stale.borrow_mut() = std::mem::take(fresh); *count = 0; }
        let old = self.stale.borrow_mut().get_mut(&key).and_then(|t| t.remove(text));
        let shaped = old.unwrap_or_else(|| Rc::new(self.fonts.borrow_mut().shape(text, font)));
        fresh.entry(key).or_default().insert(text.into(), shaped.clone());
        *count += 1;
        shaped
    }

    pub fn tile(&self, glyph: &LayoutGlyph, x: f32, y: f32, zoom: f32) -> Option<(Rc<Tile>, i32, i32)> {
        let left = x + (glyph.x + glyph.font_size * glyph.x_offset) * zoom;
        let top = y + (glyph.y - glyph.font_size * glyph.y_offset) * zoom;
        let (key, x, y) = CacheKey::new(glyph.font_id, glyph.glyph_id, glyph.font_size * zoom, (left, top), glyph.font_weight, glyph.cache_key_flags);
        let mut tiles = self.tiles.borrow_mut();
        if tiles.len() > KEPT_TILES { tiles.clear(); }
        let tile = tiles.entry(key).or_insert_with(|| {
            let fonts = &mut *self.fonts.borrow_mut();
            let image = fonts.ink.get_image_uncached(&mut fonts.system, key)?;
            let (wide, tall) = (image.placement.width as usize, image.placement.height as usize);
            let colored = image.content == SwashContent::Color;
            if image.data.len() < wide * tall * if colored { 4 } else { 1 } || wide * tall == 0 { return None; }
            Some(Rc::new(Tile { left: image.placement.left, top: image.placement.top, wide, tall, colored, data: image.data }))
        }).clone()?;
        Some((tile, x, y))
    }
}

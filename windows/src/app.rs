use crate::act::Act;
use crate::archive::{self, Books};
use crate::dialog::{Dialog, Page, LEAST, MARGIN};
use crate::gfx::{Font, Gfx, Rect, Surface};
use crate::look::{self, Look};
use crate::say::Say;
use crate::sessions::{now, Reader, Session, State};
use crate::settings::{folder, Settings};
use crate::sprites::{Gallery, Sprites, Wardrobe};
use crate::ui::Picture;
use crate::usage::{Counter, Today};
use crate::cards::Card;
use crate::catalogue::{self, Offer, Reading, Shop};
use crate::companion::Companion;
use crate::crowd::Crowd;
use crate::flow::{Message, Moments, Toast};
use crate::view::View;
use crate::{audio, claude_app, codex_app, ear, ext, gate, keys, levels, option, pages, prompt, setup, share, tokens, tray, update, win};
use std::sync::Mutex;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use windows::core::{w, Interface, Result, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{GetDC, GetDeviceCaps, ReleaseDC, VREFRESH};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

type Dirty = Option<(i32, i32, i32, i32)>;

macro_rules! context { ($a:expr, $zoom:expr, $newer:expr) => { $crate::act::Context { settings: &$a.settings, look: &$a.look, say: &$a.say, gfx: &$a.gfx, zoom: $zoom, logos: &mut $a.logos, gallery: None, hears: $a.hears, newer: $newer } } }
pub(crate) use context;

thread_local! { static EVENTS: RefCell<Vec<(HWND, u32, usize, isize)>> = const { RefCell::new(Vec::new()) }; }

extern "system" fn answer(window: HWND, message: u32, wide: WPARAM, long: LPARAM) -> LRESULT {
    unsafe {
        if matches!(message, WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_MOUSEWHEEL | 0x02A3 | WM_CHAR | WM_HOTKEY | tray::CALLED | WM_KILLFOCUS | WM_CLOSE | WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_CAPTURECHANGED) {
            EVENTS.with(|e| e.borrow_mut().push((window, message, wide.0, long.0)));
            if message == WM_CLOSE { return LRESULT(0); }
        }
        if message >= 0xC000 { EVENTS.with(|e| e.borrow_mut().push((window, message, 0, 0))); }
        if matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN) { EVENTS.with(|e| e.borrow_mut().push((window, WM_KEYDOWN, wide.0 | (keys::held_now() as usize) << 16, long.0))); if keys::held_now() & 1 > 0 { return LRESULT(0); } }
        if message == WM_INPUT { if let Some((key, down)) = keys::heard(long) { EVENTS.with(|e| e.borrow_mut().push((window, message, key as usize, down as isize))); } }
        if message == WM_MOUSEACTIVATE && GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_NOACTIVATE.0 != 0 { return LRESULT(MA_NOACTIVATE as isize); }
        DefWindowProcW(window, message, wide, long)
    }
}

pub enum News { RecapStep(u32), Recaps(Vec<crate::recap::Recap>), Limits(Vec<crate::limits::Limit>, Vec<crate::limits::Notice>), Catalogue(Option<Vec<Offer>>), Step(String, u32), Arrived(String, String, std::result::Result<(), &'static str>), Render, Saved(bool, Option<std::path::PathBuf>), Picked, Items(String, Vec<Arc<crate::feed::Shared>>), Music(bool), Open(bool), Hears(bool), Trust(String), Sessions(Vec<Session>), Today(Today), Percent(u32), Books(Box<Books>), Extensions(Vec<ext::Extension>), Certified(Vec<String>), Picture }

pub struct App {
    pub gfx: Gfx,
    pub settings: Settings,
    shared: Arc<RwLock<Settings>>,
    pub look: Look,
    pub say: Say,
    pub zoom: f32,
    dpi: f32,
    pub logos: HashMap<(u8, u32), Option<Arc<Picture>>>,
    pub window: HWND,
    pub view: View,
    pub sprites: Sprites,
    place: (i32, i32),
    shift: i32,
    dialogs: Vec<Dialog>,
    tip: Option<Tip>,
    waiting_tip: Option<(String, (i32, i32), Instant)>,
    pub live: Vec<Session>,
    pub today: Today,
    pub previous: HashMap<String, State>,
    pub toast: Option<Toast>,
    pub limits: Vec<crate::limits::Limit>,
    pub notices: Vec<crate::limits::Notice>,
    pub noticed: Option<Instant>,
    recaps: Vec<crate::recap::Recap>,
    books: Option<Books>,
    ready: bool,
    born: Instant,
    recapping: Arc<AtomicBool>,
    pub hidden: HashSet<String>,
    pub seen: HashSet<String>,
    pub wanted: String,
    pub tell: Sender<News>,
    pub bell: usize,
    busy: Arc<AtomicBool>,
    slid: Instant,
    quits: bool,
    frozen: bool,
    recounted: Instant,
    extensions: Vec<ext::Extension>,
    shop: Shop,
    certified: Vec<String>,
    screen_rate: f64,
    pub hears: bool,
    pub call: Option<crate::call::Call>,
    pub call_ended: Option<Instant>,
    pub message: Option<Message>,
    pub awaited: Moments,
    pub began: Moments,
    pub feed: Arc<Mutex<Option<crate::feed::Feed>>>,
    pub feed_end: f64,
    pub items: Vec<Arc<crate::feed::Shared>>,
    pub shown_item: usize,
    pub exchange: Option<Session>,
    pub ask: Option<crate::ask::Ask>,
    pub permit: Option<crate::ask::Permit>,
    pub bell_sound: audio::Bell,
    pub door: Option<ear::Door>,
    pub keys: keys::Keys,
    pub companion: Option<Companion>,
    pub crowd: Crowd,
    pub demo: Option<Instant>,
    pub shown: Option<Card>,
    claude_open: bool,
    revealed: bool,
    front: (isize, bool),
    trusting: Arc<AtomicBool>,
    pressing: bool,
    tray: Option<tray::Tray>,
    asked: Option<prompt::Asked>,
    free_gate: Option<HANDLE>,
    failed: bool,
}

struct Tip { window: HWND, text: String }

pub fn ring(bell: usize) { unsafe { let _ = SetEvent(HANDLE(bell as *mut _)); } }

use crate::win::browse;

fn create(style: WINDOW_EX_STYLE, title: &str, size: (i32, i32), at: (i32, i32)) -> Result<HWND> {
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        CreateWindowExW(WS_EX_LAYERED | style, w!("KlaybouRust"), &HSTRING::from(title), WS_POPUP, at.0, at.1, size.0, size.1, None, None, instance, None)
    }
}

fn enlarged() -> Option<f32> { if win::tested() { crate::option("--echelle")?.parse().ok() } else { None } }

fn work() -> (i32, i32, i32, i32) {
    if enlarged().is_some() { return (0, 0, 8000, 8000); }
    let mut r = RECT::default();
    unsafe { let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    (r.left, r.top, r.right, r.bottom)
}

fn refresh_rate() -> f64 {
    unsafe {
        let dc = GetDC(None);
        let rate = GetDeviceCaps(dc, VREFRESH);
        ReleaseDC(None, dc);
        (rate as f64).clamp(60.0, 142.0)
    }
}

fn screen() -> (i32, i32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } }

impl App {
    pub fn viewed(&mut self) -> String {
        unsafe {
            let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
            if GetLastInputInfo(&mut last).as_bool() && windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(last.dwTime) > 120_000 { return String::new(); }
            let front = win::front();
            if self.live.iter().any(|s| s.other == 2) && crate::gemini::in_front() { return "gemini".into(); }
            if let Some(s) = self.live.iter().filter(|s| s.other == 3).max_by(|a, b| a.since.total_cmp(&b.since)) { if crate::vibe::in_front() { return s.id.clone(); } }
            if front != self.front.0 { self.front = (front, win::pids("claude").contains(&win::owner(front))); }
            if !self.front.1 { return String::new(); }
            let title = win::title(front);
            let mut seen = self.live.iter().filter(|s| !s.codex && !s.name.is_empty() && title.strip_prefix(s.name.as_str()).is_some_and(|r| { let r = r.trim_start(); r.chars().next().is_some_and(|c| "-–—|·".contains(c)) && r.chars().skip(1).collect::<String>().trim_start().starts_with("Claude") }));
            match (seen.next(), seen.next()) { (Some(s), None) => s.id.clone(), _ => String::new() }
        }
    }

    pub fn reveal(&mut self) {
        let settings_open = self.dialogs.iter().any(|d| matches!(d.page, Page::Settings(_)));
        let held = matches!(self.asked, Some(prompt::Asked::Install | prompt::Asked::Replace | prompt::Asked::Older));
        let awake = !held && (self.settings.raw("launch") != "Claude" || self.claude_open || self.demo.is_some() || settings_open || self.call.is_some() || self.message.is_some());
        let shown = awake && !self.view.hidden(&self.settings);
        if shown != self.revealed { self.revealed = shown; unsafe { let _ = ShowWindow(self.window, if shown { SW_SHOWNOACTIVATE } else { SW_HIDE }); } }
        if let Some(m) = &self.companion { unsafe { let _ = ShowWindow(m.window, if awake { SW_SHOWNOACTIVATE } else { SW_HIDE }); } }
        self.crowd.show(awake);
    }

    fn spawn(&mut self, middle: (f64, f64), spread: f64, looks: crate::crowd::Looks) {
        let Some(m) = self.companion.as_ref().filter(|_| self.settings.free() && self.settings.yes("roams")) else { return };
        let spot = m.spot();
        let own = self.settings.with(&looks);
        let make = |size: (i32, i32)| create(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, "Klaybou", size, (0, -10000));
        let Ok(window) = make((spot.2 - spot.0, spot.3 - spot.1)) else { return };
        match m.twin(&self.gfx, window, &own, middle, spread) { Ok(twin) => self.crowd.welcome(twin, looks), Err(_) => { unsafe { let _ = DestroyWindow(window); } return; } }
        if self.crowd.wants_bin() { if let Ok(window) = make(Crowd::bin_size(m.zoom())) { self.crowd.install(&self.gfx, window, &self.settings, m); } }
        self.crowd.show(true);
        self.crowd.lift();
    }

    fn herd(&mut self, k: usize, message: u32) {
        let mut at = POINT::default();
        unsafe { let _ = GetCursorPos(&mut at); }
        match message {
            WM_LBUTTONDOWN => { unsafe { SetCapture(self.crowd.window(k)); } self.crowd.press(k, (at.x, at.y)); }
            WM_MOUSEMOVE => self.crowd.drag(k, (at.x, at.y), &self.settings),
            WM_LBUTTONUP => { self.crowd.release(k); unsafe { let _ = ReleaseCapture(); } }
            _ => {}
        }
    }

    fn lean(&mut self) {
        let Some(m) = &self.companion else { return };
        let floats = m.floats(screen());
        if self.view.floats != floats { self.view.floats = floats; self.view.restyle(); }
    }

    fn free(&mut self) {
        if let Some(old) = self.companion.take() { unsafe { let _ = DestroyWindow(old.window); } }
        let others = self.crowd.clear();
        if !self.settings.free() { return; }
        let (side, room) = (crate::companion::zoom(&self.settings, self.dpi), crate::companion::size(&self.settings));
        let Ok(window) = create(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, "Klaybou", ((room.0 * side).ceil() as i32, (room.1 * side).ceil() as i32), (0, -10000)) else { return };
        self.companion = Companion::new(&self.gfx, window, &self.settings, self.dpi, work(), self.shift).ok();
        self.lean();
        for (middle, looks) in others { self.spawn(middle, 0.0, looks); }
    }

    fn apply(&mut self, changes: &[(&str, String)]) {
        let next = self.settings.with(changes);
        self.adopt(next);
    }

    fn remember(&mut self) { if let Some(m) = &self.companion { let next = self.settings.with(&m.places()); next.save(); self.settings = next; } }

    fn survey(&self) {
        let (tell, bell) = (self.tell.clone(), self.bell);
        std::thread::spawn(move || { let all = ext::all(); let _ = tell.send(News::Extensions(all.clone())); ring(bell); let _ = tell.send(News::Certified(all.iter().filter(|e| ext::certified(e)).map(|e| e.id.clone()).collect())); ring(bell); });
    }

    fn show_shop(&mut self) {
        for d in &mut self.dialogs { if let Page::Settings(p) = &mut d.page { p.shop = self.shop.clone(); } }
        self.rebuild();
    }

    fn browse_shop(&mut self) {
        if matches!(self.shop.reading, Reading::Now | Reading::Done) { return; }
        self.shop.reading = Reading::Now;
        let (tell, bell, side) = (self.tell.clone(), self.bell, (124.0 * self.dpi).ceil() as usize);
        std::thread::spawn(move || { let _ = tell.send(News::Catalogue(catalogue::read(side))); ring(bell); });
        self.show_shop();
    }

    fn fetch(&mut self, id: &str, wanted: bool) {
        if !wanted { if let Some(c) = self.shop.coming.iter().find(|c| c.0 == id) { c.2.store(true, Ordering::SeqCst); } return; }
        if self.shop.step(id).is_some() { return; }
        let Some(offer) = self.shop.offers.iter().find(|o| o.id == id).cloned() else { return };
        let stop = Arc::new(AtomicBool::new(false));
        self.shop.coming.push((id.into(), 0, stop.clone()));
        self.shop.missed = None;
        let (tell, bell, name) = (self.tell.clone(), self.bell, ext::named(&offer.names, self.say.tongue, id));
        std::thread::spawn(move || {
            let done = catalogue::install(&offer, &stop, |now| { let _ = tell.send(News::Step(offer.id.clone(), now)); ring(bell); });
            let _ = tell.send(News::Arrived(offer.id.clone(), name, done));
            ring(bell);
        });
        self.show_shop();
    }

    fn remove(&mut self, id: &str) {
        let Some(gone) = self.extensions.iter().find(|e| e.id == id).cloned() else { return };
        if self.settings.mascot_id == id { self.apply(&["mascot-id", "mascot-worn", "mascot-coat", "mascot-color"].map(|k| (k, String::new()))); }
        if self.settings.decor == id { self.apply(&[("decor", String::new())]); }
        let done = ext::remove(&gone.folder);
        if done { self.extensions.retain(|e| e.id != id); }
        for d in &mut self.dialogs { if let Page::Settings(p) = &mut d.page {
            p.removing.clear();
            p.kept = (!done).then(|| gone.title(&self.settings.language));
            p.extensions = self.extensions.clone();
        } }
        self.rebuild();
        self.render();
    }

    fn adopt(&mut self, next: Settings) { next.save(); self.wear_all(next, false); }

    fn wear_all(&mut self, next: Settings, renewed: bool) {
        let worn = |s: &Settings| (s.mascot_id.clone(), s.mascot_worn.clone(), s.mascot_coat.clone(), s.mascot_color.clone(), s.color.clone(), s.worn.clone(), s.flat, s.decor.clone());
        let shape = |s: &Settings| (s.free(), s.yes("roams"), s.size, s.mascot, s.raw("mic").to_string(), s.raw("launch").to_string());
        let (before, after) = (shape(&self.settings), shape(&next));
        let (dressed, tongue, size) = (renewed || worn(&next) != worn(&self.settings), next.language != self.settings.language, next.size != self.settings.size);
        self.settings = next;
        self.look = Look::of(&self.settings);
        if let Some(t) = &mut self.tray { t.rename(&self.settings.name); }
        if tongue { self.say = Say::new(&self.settings.language); self.listen_for(); }
        self.keys.renew(&self.settings);
        if before.4 != after.4 && after.4.is_empty() && !win::tested() { std::thread::spawn(audio::release_mics); }
        if before.5 != after.5 { crate::setup::follow_launch(after.5.clone()); }
        *self.shared.write().unwrap() = self.settings.with(&[]);
        self.zoom = self.dpi * self.settings.size;
        if dressed || size {
            self.sprites = Sprites::new(Wardrobe::of(&self.settings), (140.0 * self.zoom).ceil() as usize);
            if let Ok(mut fresh) = View::new(&self.gfx, self.zoom, self.settings.flat) { fresh.follow(&self.view); self.view = fresh; }
        }
        self.view.restyle();
        if dressed || size || before.3 != after.3 || before.0 != after.0 { self.view.furnish(&self.settings); }
        if dressed || (before.0, before.1, before.2, before.3) != (after.0, after.1, after.2, after.3) || self.settings.free() && self.companion.is_none() { self.free(); }
        for d in &mut self.dialogs {
            if dressed {
                let side = if matches!(d.page, Page::Settings(_)) { 176.0 } else { 240.0 };
                d.sprites = Sprites::new(Wardrobe::of(&self.settings), (side * self.dpi).ceil() as usize);
                let clip = match &d.page { Page::Tokens(t) => t.clip().unwrap_or(levels::SEARCHING), _ => "wave" };
                d.hero = crate::view::Mascot::new(self.settings.flat, clip);
            }
            if let Page::Settings(p) = &mut d.page { p.resetting = false; if d.focus != "name" { p.name = self.settings.name.clone(); } if d.focus != "code" { p.code = format!("#{:06X}", self.look.palette.chosen[p.pick] & 0xFFFFFF); } }
        }
        self.rebuild();
        self.render();
    }

    fn listen_for(&self) {
        let (tell, bell, tongue) = (self.tell.clone(), self.bell, self.say.tongue);
        std::thread::spawn(move || { let _com = crate::uia::Com::start(); let _ = tell.send(News::Hears(ear::understands(tongue))); ring(bell); });
    }

    fn rebuild(&mut self) { for i in 0..self.dialogs.len() { self.rebuild_one(i); } }

    fn rebuild_one(&mut self, i: usize) {
        let newer = update::newer(true);
        if let Page::Settings(p) = &mut self.dialogs[i].page { p.taken = keys::NAMES.into_iter().filter(|n| self.keys.is_taken(n)).collect(); }
        let mut c = context!(self, self.dpi, &newer);
        self.dialogs[i].build(&mut c);
    }

    fn open(&mut self, settings: bool) {
        self.view.expanded = false;
        if let Some(d) = self.dialogs.iter().find(|d| matches!(d.page, Page::Settings(_)) == settings) { unsafe { let _ = SetForegroundWindow(d.window); } return; }
        let key = if settings { "settings" } else { "tokens" };
        let kept = |side: &str, least: f32| self.settings.raw(&format!("{key}-{side}")).parse::<f32>().unwrap_or(0.0).max(least + 2.0 * MARGIN);
        let area = work();
        let size = (kept("wide", LEAST.0).min((area.2 - area.0) as f32 / self.dpi), kept("tall", LEAST.1).min((area.3 - area.1) as f32 / self.dpi));
        let pixels = ((size.0 * self.dpi).ceil() as i32, (size.1 * self.dpi).ceil() as i32);
        let at = (area.0 + (area.2 - area.0 - pixels.0) / 2 + self.shift, area.1 + (area.3 - area.1 - pixels.1) / 2);
        let title = self.say.with(if settings { "Paramètres de {0}" } else { "Tes tokens" }, &[&self.settings.name]);
        let Ok(window) = create(WS_EX_APPWINDOW, &title, pixels, at) else { return };
        let page = if settings {
            let mut p = pages::State::new(&self.settings, 0);
            p.code = format!("#{:06X}", self.look.palette.chosen[p.pick] & 0xFFFFFF);
            update::settle();
            p.mics = audio::mics();
            p.linked = gate::installed();
            p.extensions = self.extensions.clone();
            p.certified = self.certified.clone();
            p.shop = self.shop.clone();
            self.survey();
            Page::Settings(p)
        } else {
            self.count();
            let mut p = tokens::State { limits: self.limits.clone(), books: self.books.clone(), ..tokens::State::new() };
            p.viewed = p.level();
            Page::Tokens(p)
        };
        let side = if settings { 176.0 } else { 240.0 };
        let sprites = Sprites::new(Wardrobe::of(&self.settings), (side * self.dpi).ceil() as usize);
        let (tell, bell) = (self.tell.clone(), self.bell);
        let gallery = Gallery::new(move || { let _ = tell.send(News::Picture); ring(bell); });
        let Ok(dialog) = Dialog::new(&self.gfx, window, page, size, at, self.dpi, sprites, self.settings.flat, gallery) else { return };
        self.dialogs.push(dialog);
        self.rebuild_one(self.dialogs.len() - 1);
        self.paint(0.0);
        unsafe {
            let _ = ShowWindow(window, if self.shift != 0 { SW_SHOWNOACTIVATE } else { SW_SHOWNORMAL });
            if self.shift == 0 { let _ = SetForegroundWindow(window); }
        }
    }

    pub fn ask_first(&mut self, kind: prompt::Asked, text: &str) {
        let size = (740.0, 420.0);
        let area = work();
        let pixels = ((size.0 * self.dpi) as i32, (size.1 * self.dpi) as i32);
        let at = (area.0 + (area.2 - area.0 - pixels.0) / 2 + self.shift, area.1 + (area.3 - area.1 - pixels.1) / 2);
        let Ok(window) = create(WS_EX_APPWINDOW, "Klaybou", pixels, at) else { return };
        self.asked = Some(kind);
        let hero = if kind == prompt::Asked::Install { 220.0 } else { 120.0 };
        let sprites = Sprites::new(Wardrobe::of(&self.settings), (hero * self.dpi).ceil() as usize);
        let page = Page::Prompt(prompt::State { kind, launch: "Windows", text: self.say.it(text).into() });
        let Ok(dialog) = Dialog::new(&self.gfx, window, page, size, at, self.dpi, sprites, self.settings.flat, Gallery::new(|| {})) else { return };
        self.dialogs.push(dialog);
        self.rebuild_one(self.dialogs.len() - 1);
        self.reveal();
        self.paint(0.0);
        unsafe { let _ = ShowWindow(window, if self.shift != 0 { SW_SHOWNOACTIVATE } else { SW_SHOWNORMAL }); if self.shift == 0 { let _ = SetForegroundWindow(window); } }
    }

    fn settle(&mut self, i: usize, yes: bool) {
        let Page::Prompt(p) = &self.dialogs[i].page else { return };
        let (kind, launch) = (p.kind, p.launch);
        self.asked = None;
        self.close(i);
        use prompt::Asked::*;
        match (kind, yes) {
            (Install, true) => { self.settings = self.settings.with(&[("launch", launch.into())]); self.settings.save(); self.put_in_place(); }
            (Install, false) => { self.settings.save(); self.begin(); }
            (Replace | Older, true) => self.put_in_place(),
            (Replace, false) => self.quits = true,
            (Older, false) => self.begin(),
            (Uninstall, true) => { setup::uninstall(!self.settings.raw("mic").is_empty()); self.quits = true; }
            _ => {}
        }
        if self.failed && kind == Tell { self.quits = true; }
    }

    fn open_gate(&mut self) { if let Some(gate) = self.free_gate.take() { unsafe { let _ = ReleaseMutex(gate); let _ = CloseHandle(gate); } } }

    fn renew(&mut self) {
        if self.calling() || self.message.is_some() || self.demo.is_some() { return; }
        if update::put_in_place() { self.open_gate(); update::restart(); self.quits = true; } else { self.rebuild(); self.render(); }
    }

    fn put_in_place(&mut self) {
        if win::aside() { self.quits = true; return; }
        self.open_gate();
        match setup::install() { Ok(()) => self.quits = true, Err(e) => { self.failed = true; let text = format!("{}{e}", self.say.it("L'installation n'a pas marché : ")); self.ask_first(prompt::Asked::Tell, &text); } }
    }

    fn begin(&mut self) {
        self.reveal();
        setup::follow_launch(self.settings.raw("launch").into());
        if !win::tested() { update::tidy(); }
        if !win::aside() { self.tray = Some(tray::Tray::new(self.window, &self.settings.name)); }
        if win::aside() || self.settings.yes("guided") { return; }
        self.apply(&[("guided", "yes".into())]);
        self.guide();
    }

    fn guide(&mut self) { self.open(true); let i = self.dialogs.iter().position(|d| matches!(d.page, Page::Settings(_))); self.act(Act::Page(5), i); }

    fn preview(&mut self, i: usize) {
        let Page::Tokens(p) = &self.dialogs[i].page else { return };
        let made = p.books.as_ref().filter(|_| p.sharing).and_then(|b| share::draw(b, p.period, p.level(), &context!(self, self.dpi, "")));
        if let Page::Tokens(p) = &mut self.dialogs[i].page { p.thumb = made.as_ref().map(|m| Arc::new(share::reduced(m, (700.0 * self.dpi).round() as usize))); p.preview = made.map(Arc::new); }
    }

    fn board(&mut self, i: usize) -> Option<&mut crate::postcard::Board> { match &mut self.dialogs.get_mut(i)?.page { Page::Tokens(p) => Some(&mut p.board), _ => None } }

    fn post(&mut self, i: usize) {
        let Some(days) = self.board(i).map(|b| b.days) else { return };
        let made = crate::postcard::draw(&self.recaps, days, &context!(self, self.dpi, ""));
        let tall = self.dialogs[i].size.1 - 2.0 * MARGIN;
        let thumb = made.as_ref().map(|m| Arc::new(crate::postcard::thumb(m, tall, self.dpi)));
        if let Some(b) = self.board(i) { (b.ready, b.thumb, b.picture) = (made.is_some(), thumb, made.map(Arc::new)); }
        self.rebuild_one(i);
    }

    fn recap(&mut self, i: usize) {
        self.post(i);
        if self.recapping.swap(true, Ordering::SeqCst) { return; }
        let (tell, bell, busy, recapping) = (self.tell.clone(), self.bell, self.busy.clone(), self.recapping.clone());
        std::thread::spawn(move || {
            unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); }
            while busy.swap(true, Ordering::SeqCst) { std::thread::sleep(Duration::from_millis(100)); }
            let gate = Mutex::new((tell.clone(), 0u32));
            let all = crate::recap::count(&|done| {
                let mut held = gate.lock().unwrap();
                let percent = (done * 100.0) as u32;
                if percent > held.1 { held.1 = percent; let _ = held.0.send(News::RecapStep(percent)); ring(bell); }
            });
            busy.store(false, Ordering::SeqCst);
            recapping.store(false, Ordering::SeqCst);
            let _ = tell.send(News::Recaps(all));
            ring(bell);
        });
    }

    fn notice(&mut self, text: &str) { self.notice_on(false, text); }

    fn notice_on(&mut self, stats: bool, text: &str) {
        let told = self.say.it(text).to_string();
        for d in &mut self.dialogs { if let Page::Tokens(p) = &mut d.page { if stats { p.board.notice = told.clone(); } else { p.notice = told.clone(); } } }
    }

    fn count(&self) {
        if self.busy.swap(true, Ordering::SeqCst) { return; }
        let (tell, bell, busy, codex, nameless) = (self.tell.clone(), self.bell, self.busy.clone(), self.settings.codex_follows, self.say.it("Session sans nom").to_string());
        let started = Instant::now();
        let searching = self.dialogs.iter().all(|d| !matches!(&d.page, Page::Tokens(p) if p.books.is_some()));
        std::thread::spawn(move || {
            if archive::GENTLE.load(Ordering::SeqCst) { archive::hush(); } else { unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); } }
            let told = tell.clone();
            let gate = std::sync::Mutex::new((told, 0u32));
            let books = archive::count(codex, &nameless, &|done| {
                let mut held = gate.lock().unwrap();
                let percent = (done * 100.0) as u32;
                if percent > held.1 { held.1 = percent; let _ = held.0.send(News::Percent(percent)); ring(bell); }
            });
            if searching { std::thread::sleep(Duration::from_millis(1400).saturating_sub(started.elapsed())); }
            archive::GENTLE.store(false, Ordering::SeqCst);
            let _ = tell.send(News::Books(Box::new(books)));
            busy.store(false, Ordering::SeqCst);
            ring(bell);
        });
    }

    fn close(&mut self, i: usize) {
        let d = self.dialogs.remove(i);
        if matches!(d.page, Page::Prompt(_)) { unsafe { let _ = DestroyWindow(d.window); } if self.asked.take().is_some_and(|a| matches!(a, prompt::Asked::Install | prompt::Asked::Replace)) { self.quits = true; } self.reveal(); return; }
        if let Page::Settings(p) = &d.page { if !p.awaited.is_empty() { self.keys.pause(false, &self.settings); } }
        let key = if matches!(d.page, Page::Settings(_)) { ["settings-wide", "settings-tall"] } else { ["tokens-wide", "tokens-tall"] };
        let size = [d.size.0, d.size.1].map(|v| format!("{}", v.round()));
        unsafe { let _ = DestroyWindow(d.window); }
        drop(d);
        if (0..2).any(|k| self.settings.raw(key[k]) != size[k]) {
            self.settings = self.settings.with(&[(key[0], size[0].clone()), (key[1], size[1].clone())]);
            self.settings.save();
        }
    }

    fn act(&mut self, act: Act, from: Option<usize>) {
        if act == Act::Page(pages::EXTENSIONS) { self.browse_shop(); }
        match act.clone() {
            Act::Header => {
                let asking = if self.view.expanded || self.shown.is_some() { None } else { self.live.iter().rev().find(|s| s.state == State::Waiting).map(|s| s.id.clone()) };
                if let Some(id) = asking { self.act(Act::Recall(id), from); return; }
                self.view.expanded = !self.view.expanded;
                self.view.touched = now();
            }
            Act::Open(id) => if let Some(s) = self.session(&id) {
                self.leave(&s);
                if let Some(r) = s.request.as_ref().filter(|_| s.codex) { gate::release(&r.id); }
                match s.other { 2 => crate::gemini::open(), 3 => crate::vibe::open(), _ => {} }
                if let Some(page) = &s.page { browse(page); }
            },
            Act::Recall(id) => { if let Some(s) = self.live.iter().find(|s| s.id == id) { self.hidden.remove(&crate::flow::alert(s)); } self.wanted = id; self.view.expanded = false; }
            Act::Dismiss(id) => if let Some(s) = self.session(&id) { self.dismiss(&s); },
            Act::Customize => self.open(true),
            Act::Tokens => self.open(false),
            Act::Share => {
                self.open(false);
                if let Some(i) = self.dialogs.iter().position(|d| matches!(d.page, Page::Tokens(_))) {
                    if let Page::Tokens(p) = &mut self.dialogs[i].page { (p.sharing, p.stats, p.ceilings) = (true, true, false); }
                    self.recap(i);
                }
            }
            Act::Quiet(on) => { self.toast = None; self.notices.clear(); self.noticed = None; self.view.expanded = false; self.wanted.clear(); self.apply(&[("quiet", if on { "yes" } else { "no" }.into())]); return; }
            Act::RecapDays(days) => if let Some(i) = from { if let Some(b) = self.board(i) { b.days = days; b.notice.clear(); } self.post(i); },
            Act::RecapCopy | Act::RecapSave => if let Some(i) = from {
                let picture = self.board(i).and_then(|b| b.picture.clone());
                let told = if act == Act::RecapCopy { if picture.is_some_and(|p| share::copy(&p)) { "Copiée. Colle-la où tu veux." } else { "La copie n'a pas marché. Réessaie." } } else {
                    let file = picture.and_then(|p| share::save(&p));
                    if let Some(f) = &file { win::reveal(&f.display().to_string()); }
                    if file.is_some() { "Enregistrée dans tes images." } else { "L'enregistrement n'a pas marché. Réessaie." }
                };
                let told = self.say.it(told).to_string();
                if let Some(b) = self.board(i) { b.notice = told; }
                self.rebuild_one(i);
            },
            Act::Recap(on) => if let Some(i) = from {
                if let Page::Tokens(p) = &mut self.dialogs[i].page { p.stats = on; }
                if on { self.recap(i); } else { self.preview(i); self.rebuild_one(i); }
            },
            Act::Limits(on) => {
                if from.is_none() { self.open(false); self.notices.clear(); self.noticed = None; }
                if let Some(i) = self.dialogs.iter().position(|d| matches!(d.page, Page::Tokens(_))) {
                    if let Page::Tokens(p) = &mut self.dialogs[i].page { (p.ceilings, p.sharing, p.slot) = (on, false, None); }
                    self.rebuild_one(i);
                }
            }
            Act::Close => { if let Some(i) = from { self.close(i); } }
            Act::Quit => self.quits = true,
            Act::Set(changes) => { self.apply(&changes); return; }
            Act::Release => update::open(),
            Act::GetUpdate => { let (tell, bell) = (self.tell.clone(), self.bell); update::begin(move || { let _ = tell.send(News::Render); ring(bell); }); self.rebuild(); }
            Act::CheckUpdate => { let (tell, bell) = (self.tell.clone(), self.bell); update::ask(move || { let _ = tell.send(News::Render); ring(bell); }); self.rebuild(); }
            act @ (Act::Talk(_) | Act::PickUp(_) | Act::HangUp | Act::Write(_) | Act::Submit | Act::CloseMessage | Act::PickOption(_) | Act::Confirm | Act::SkipAsk | Act::BackAsk | Act::Decide(_) | Act::TurnItem(_) | Act::CloseItem | Act::CopyItem | Act::OpenItem | Act::RevealItem) => self.answer(act),
            Act::Reset(true) => { let next = self.settings.defaults(); self.adopt(next); return; }
            Act::Propose => browse("https://github.com/PerzivalFr/Klaybou/issues/new?template=extension.yml"),
            Act::Folder => { let place = folder().join("extensions"); let _ = std::fs::create_dir_all(&place); browse(&place.display().to_string()); }
            Act::Remove(id, true) => { self.remove(&id); return; }
            Act::Browse => self.browse_shop(),
            Act::Fetch(id, wanted) => self.fetch(&id, wanted),
            Act::FetchAll => for id in self.extensions.iter().filter(|e| self.shop.newer(e).is_some()).map(|e| e.id.clone()).collect::<Vec<_>>() { self.fetch(&id, true); },
            Act::Paint(pick, color) => { let own = look::repaint(&self.look.palette, pick, color); self.wear(own); return; }
            other => if let Some(i) = from {
                let d = &mut self.dialogs[i];
                match (&mut d.page, other) {
                    (Page::Settings(p), Act::Page(n)) => { if !p.awaited.is_empty() { p.awaited = ""; self.keys.pause(false, &self.settings); } p.linked = gate::installed(); p.page = n; p.unfolded = ""; p.resetting = false; p.removing.clear(); p.kept = None; d.scrolls.clear(); d.focus = ""; }
                    (Page::Settings(p), Act::Unfold(name)) => p.unfolded = name,
                    (Page::Settings(p), Act::Reset(_)) => p.resetting = true,
                    (Page::Settings(p), Act::Aisle(decors)) => { p.decors = decors; p.removing.clear(); p.kept = None; d.scrolls.clear(); }
                    (Page::Settings(p), Act::Remove(id, _)) => { p.removing = id; p.kept = None; }
                    (Page::Settings(p), Act::Shelf(n)) => p.shelf = n,
                    (Page::Settings(p), Act::Pick(name)) => { p.pick = name; p.code = format!("#{:06X}", self.look.palette.chosen[name] & 0xFFFFFF); }
                    (Page::Settings(p), Act::AwaitKey(name)) => { p.awaited = if p.awaited == name { "" } else { name }; p.advice = false; self.keys.pause(!p.awaited.is_empty(), &self.settings); }
                    (Page::Settings(p), Act::Hook(on)) => { if on { p.refused = !gate::install(); if !p.refused { browse("codex://settings/hooks"); } } else { gate::remove(); p.trust.clear(); } p.linked = gate::installed(); }
                    (_, Act::Focus(id)) => d.focus = id,
                    (Page::Prompt(p), Act::Start(when)) => p.launch = when,
                    (Page::Prompt(_), Act::Reply(yes)) => { self.settle(i, yes); return; }
                    (Page::Tokens(p), Act::Sharing(on)) => { p.sharing = on; p.ceilings = false; p.notice.clear(); p.slot = None; let stats = p.stats; self.preview(i); if on && stats { self.recap(i); } }
                    (Page::Tokens(p), Act::CopyShare) => { let ok = p.preview.as_ref().is_some_and(|x| share::copy(x)); self.notice(if ok { "Copiée. Colle-la où tu veux." } else { "La copie n'a pas marché. Réessaie." }); }
                    (Page::Tokens(p), Act::SaveShare) => { let file = p.preview.as_ref().and_then(|x| share::save(x)); if let Some(f) = &file { win::reveal(&f.display().to_string()); } self.notice(if file.is_some() { "Enregistrée dans tes images." } else { "L'enregistrement n'a pas marché. Réessaie." }); }
                    (Page::Tokens(p), Act::MakeGif) if !p.making && (p.books.is_some() || p.stats) => {
                        let (tell, bell, stats) = (self.tell.clone(), self.bell, p.stats);
                        let done = move |file| { let _ = tell.send(News::Saved(stats, file)); ring(bell); };
                        let c = context!(self, self.dpi, "");
                        if stats { crate::postcard::animate(&self.recaps, p.board.days, &c, done); } else if let Some(b) = &p.books { share::animate(b, p.period, p.level(), &c, done); }
                        if let Page::Tokens(p) = &mut self.dialogs[i].page { p.making = true; }
                        self.notice_on(stats, "Je prépare le GIF…");
                    }
                    (Page::Tokens(p), Act::Period(n)) => { p.period = n; let again = p.sharing; p.slot = None; d.scrolls.clear(); if again { self.preview(i); } }
                    (Page::Tokens(p), Act::BySession(on)) => { p.by_session = on; d.scrolls.clear(); }
                    (Page::Tokens(p), Act::Trophies(on)) => { p.trophies = on; p.ceilings = false; p.slot = None; if on && p.books.is_some() { d.hero.play(&mut d.sprites, &[levels::ALL[p.viewed].2]); } }
                    (Page::Tokens(p), Act::Level(n)) => { if p.viewed != n { p.viewed = n; d.hero.play(&mut d.sprites, &[levels::ALL[n].2]); } }
                    _ => {}
                }
                self.rebuild_one(i);
            },
        }
        self.render();
    }

    fn wear(&mut self, own: String) {
        let light = look::own(&own).light;
        self.apply(&[("own-look", own), ("look", "own".into()), ("white", if light { "yes" } else { "no" }.into())]);
    }

    fn slide(&mut self, i: usize, x: f32, last: bool) {
        let Some((id, r)) = self.dialogs[i].sliding else { return };
        if !last && self.slid.elapsed() < Duration::from_millis(60) { return; }
        self.slid = Instant::now();
        let value = ((x - r.x - 9.0) / (r.w - 18.0)).clamp(0.0, 1.0);
        let d = &self.dialogs[i];
        let get = |name: &str| if name == id { value } else { d.slide_value(name) };
        match id {
            "corners" | "glass" => { let own = look::reshape(&self.look.palette, get("corners") * 1.6, 1.0 - get("glass") * 0.2); self.wear(own); }
            "hue" | "tone" | "vivid" => {
                let Page::Settings(p) = &d.page else { return };
                let vivid = if id == "hue" && get("vivid") < 0.15 { 0.7 } else { get("vivid") };
                let (pick, color) = (p.pick, look::tint((get("hue") * 360.0).min(359.0), vivid, get("tone")));
                self.act(Act::Paint(pick, color), Some(i));
            }
            _ => {
                let vivid = if id == "m-hue" && get("m-vivid") < 0.15 { 0.7 } else { get("m-vivid") };
                let color = look::tint((get("m-hue") * 360.0).min(359.0), vivid, 0.12 + 0.82 * get("m-tone"));
                self.apply(&[("color", format!("#{:06X}", color & 0xFFFFFF))]);
            }
        }
    }

    fn write(&mut self, i: usize, code: u32) {
        let d = &mut self.dialogs[i];
        let (focus, Page::Settings(p)) = (d.focus, &mut d.page) else { return };
        let field = match focus { "name" => &mut p.name, "code" => &mut p.code, _ => return };
        match code {
            8 => { field.pop(); }
            22 => field.push_str(&pasted(64)),
            1 => field.clear(),
            13 | 27 => d.focus = "",
            c => if let Some(c) = char::from_u32(c).filter(|c| !c.is_control()) { field.push(c); },
        }
        let most = if focus == "name" { 16 } else { 9 };
        *field = field.chars().take(most).collect();
        let (text, pick) = (field.clone(), p.pick);
        if focus == "name" { self.apply(&[("name", crate::settings::tidy(&text))]); return; }
        let hex = text.trim().trim_start_matches('#').to_string();
        match u32::from_str_radix(&hex, 16).ok().filter(|_| hex.len() == 6) { Some(color) => self.act(Act::Paint(pick, color), Some(i)), None => self.rebuild_one(i) }
    }

    fn event(&mut self, window: HWND, message: u32, wide: usize, long: isize) {
        let (px, py) = ((long & 0xFFFF) as i16 as i32, (long >> 16 & 0xFFFF) as i16 as i32);
        if matches!(message, WM_DISPLAYCHANGE | WM_SETTINGCHANGE) { self.view.restyle(); self.render(); return; }
        if message == WM_MOUSEMOVE { unsafe { let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 }); } }
        if message == WM_HOTKEY { if let Some(name) = self.keys.hot(wide as i32) { self.shortcut(&name); } return; }
        if message == WM_INPUT { if let Some(name) = self.keys.raw(wide as u32, long != 0) { self.shortcut(&name); } return; }
        if message >= 0xC000 { if let Some(t) = self.tray.as_ref().filter(|t| t.reborn == message) { t.show(); } return; }
        if message == tray::CALLED { self.called(long as u32 & 0xFFFF); return; }
        if self.companion.as_ref().is_some_and(|m| m.window == window) { self.lead(message); return; }
        if let Some(k) = self.crowd.find(window) { self.herd(k, message); return; }
        if self.crowd.owns_bin(window) { return; }
        if window == self.window && message == WM_CLOSE { self.quits = true; return; }
        if window == self.window {
            let (x, y) = (px as f32 / self.zoom, py as f32 / self.zoom);
            match message {
                WM_MOUSEMOVE if self.pressing => if let Some(r) = self.view.field() { self.view.editor.borrow_mut().point(x - r.x, y - r.y, true); self.view.refresh_field(); },
                WM_MOUSEMOVE => { self.view.hover(Some((x, y))); let tip = self.view.tip(x, y); let z = self.zoom; self.point(tip, self.place, z); }
                0x02A3 => { self.view.hover(None); self.point(None, (0, 0), 1.0); }
                WM_LBUTTONUP => { self.pressing = false; unsafe { let _ = ReleaseCapture(); } }
                WM_LBUTTONDOWN => {
                    self.point(None, (0, 0), 1.0);
                    if let Some(r) = self.view.edits(x, y) { self.view.editor.borrow_mut().point(x - r.x, y - r.y, keys::held_now() & 4 > 0); self.pressing = true; unsafe { SetCapture(window); } self.view.refresh_field(); }
                    else if let Some(act) = self.view.press(x, y) { self.act(act, None); }
                }
                WM_CHAR => { self.view.editor.borrow_mut().unit(wide as u16); self.retype(); }
                WM_KEYDOWN => self.type_key((wide & 0xFFFF) as u16, (wide >> 16) as u32),
                WM_RBUTTONUP => self.act(Act::Customize, None),
                WM_MOUSEWHEEL => { let (x, y) = ((px - self.place.0) as f32 / self.zoom, (py - self.place.1) as f32 / self.zoom); self.view.wheel(x, y, (wide >> 16) as i16 as f32 / 120.0 * 50.0); }
                _ => {}
            }
            return;
        }
        let Some(i) = self.dialogs.iter().position(|d| d.window == window) else { return };
        let z = self.dpi;
        let (x, y) = (px as f32 / z, py as f32 / z);
        match message {
            WM_MOUSEMOVE => {
                if self.dialogs[i].sliding.is_some() { self.slide(i, x, false); return; }
                if let Some(held) = self.dialogs[i].grabbed { self.drag(i, held); return; }
                let edge = self.dialogs[i].edge(x, y);
                let cursor = match edge { 1 | 2 => Some(IDC_SIZEWE), 4 | 8 => Some(IDC_SIZENS), 5 | 10 => Some(IDC_SIZENWSE), 6 | 9 => Some(IDC_SIZENESW), _ => None };
                let d = &mut self.dialogs[i];
                let hint = d.hover(Some((x, y)));
                let pressed = d.tree.find(x, y, &|e| e.act.is_some().then_some(())).is_some() || d.slide(x, y).is_some();
                unsafe { SetCursor(LoadCursorW(None, cursor.unwrap_or(if pressed { IDC_HAND } else { IDC_ARROW })).unwrap_or_default()); }
                let (tip, at) = (d.tree.find(x, y, &|e| e.tip.clone().map(|t| (t, e.rect))), d.at);
                self.point(tip, at, z);
                let slot = if let Some(Act::Slot(n)) = hint { Some(n) } else { None };
                if let Page::Tokens(p) = &mut self.dialogs[i].page { if p.slot != slot { p.slot = slot; self.rebuild_one(i); } }
            }
            0x02A3 => { self.dialogs[i].hover(None); self.point(None, (0, 0), 1.0); if let Page::Tokens(p) = &mut self.dialogs[i].page { if p.slot.take().is_some() { self.rebuild_one(i); } } }
            WM_LBUTTONDOWN => {
                self.point(None, (0, 0), 1.0);
                unsafe { SetCapture(window); }
                let d = &mut self.dialogs[i];
                let edge = d.edge(x, y);
                let mut at = POINT::default();
                unsafe { let _ = GetCursorPos(&mut at); }
                if edge > 0 { d.grabbed = Some((at.x, at.y, d.at.0, d.at.1, edge)); return; }
                if let Some(slide) = d.slide(x, y) { d.sliding = Some(slide); self.slid = Instant::now() - Duration::from_secs(1); self.slide(i, x, false); return; }
                let act = d.tree.find(x, y, &|e| e.act.clone());
                if !matches!(act, Some(Act::Focus(_))) && !d.focus.is_empty() { d.focus = ""; d.stale = true; }
                let poked = act.is_none() && d.on_hero(x, y);
                match act { Some(act) => self.act(act, Some(i)), None if d.inside(x, y) => d.grabbed = Some((at.x, at.y, d.at.0, d.at.1, 0)), None => {} }
                if poked && self.crowd.poked() { self.spawn(((at.x - self.shift) as f64, at.y as f64), 170.0, pages::stranger(&self.extensions)); }
            }
            WM_LBUTTONUP => {
                self.slide(i, x, true);
                if let Some(d) = self.dialogs.get_mut(i) { d.sliding = None; d.grabbed = None; }
                unsafe { let _ = ReleaseCapture(); }
            }
            WM_MOUSEWHEEL => {
                let at = self.dialogs[i].at;
                let c = context!(self, self.dpi, "");
                self.dialogs[i].wheel((px - at.0) as f32 / z, (py - at.1) as f32 / z, (wide >> 16) as i16 as f32 / 120.0 * 60.0, &c);
            }
            WM_KEYDOWN if self.assign(i, (wide & 0xFFFF) as u32, (wide >> 16) as u32) => {}
            WM_CHAR => self.write(i, wide as u32),
            WM_KEYDOWN if wide & 0xFFFF == VK_ESCAPE.0 as usize && self.dialogs[i].focus.is_empty() => self.close(i),
            WM_CLOSE => self.close(i),
            _ => {}
        }
    }

    fn called(&mut self, message: u32) {
        if message == WM_LBUTTONDBLCLK { self.open(true); return; }
        if message != WM_RBUTTONUP { return; }
        let chosen = self.tray.as_ref().map(|t| t.menu(&self.say, self.settings.yes("quiet"))).unwrap_or(0);
        match chosen {
            1 => self.open(true),
            2 => self.open(false),
            3 => self.guide(),
            4 => self.start_demo(),
            5 => { let on = !self.settings.yes("quiet"); self.act(Act::Quiet(on), None); }
            7 => if self.asked.is_none() { self.ask_first(prompt::Asked::Uninstall, "Désinstaller Klaybou ? Tes réglages seront supprimés aussi."); },
            8 => self.quits = true,
            _ => {}
        }
    }

    fn retype(&mut self) { self.view.touched = now(); self.view.refresh(); self.render(); }

    fn type_key(&mut self, key: u16, held: u32) {
        if self.message.is_none() { return; }
        let (ctrl, shift) = (held & 2 > 0 && held & 1 == 0, held & 4 > 0);
        match key {
            13 => { self.submit(); self.render(); return; }
            27 => { self.close_message(); self.render(); return; }
            0x56 if ctrl => { let text = pasted(8000); self.view.editor.borrow_mut().put(&text); }
            _ => { let cut = self.view.editor.borrow_mut().key(key, ctrl, shift); if let Some(text) = cut { keys::copy(&text); } }
        }
        self.retype();
    }

    fn lead(&mut self, message: u32) {
        let mut at = POINT::default();
        unsafe { let _ = GetCursorPos(&mut at); }
        let Some(m) = &mut self.companion else { return };
        match message {
            WM_LBUTTONDOWN => { unsafe { SetCapture(m.window); } m.press((at.x, at.y)); }
            WM_MOUSEMOVE => m.drag((at.x, at.y), &self.settings),
            WM_LBUTTONUP => {
                unsafe { let _ = ReleaseCapture(); }
                if m.drop() { self.view.expanded = !self.view.expanded; self.view.touched = now(); self.render(); } else { self.remember(); }
            }
            WM_RBUTTONUP => self.act(Act::Customize, None),
            _ => {}
        }
    }

    fn assign(&mut self, i: usize, key: u32, held: u32) -> bool {
        let Page::Settings(p) = &mut self.dialogs[i].page else { return false };
        if p.awaited.is_empty() || keys::is_modifier(key) { return !p.awaited.is_empty(); }
        let text = if key == 27 { String::new() } else { keys::write(held, key) };
        if text.is_empty() && key != 27 { p.advice = true; self.rebuild_one(i); return true; }
        let name = std::mem::take(&mut p.awaited);
        self.keys.pause(false, &self.settings);
        if key == 27 { self.rebuild_one(i); return true; }
        let mut changes: Vec<(&str, String)> = keys::NAMES.into_iter().zip(["key-close", "key-list", "key-no", "key-talk", "key-yes"]).filter(|(_, k)| self.settings.raw(k) == text).map(|(_, k)| (k, String::new())).collect();
        changes.push((keys::setting(name), text));
        self.apply(&changes);
        true
    }

    fn drag(&mut self, i: usize, held: (i32, i32, i32, i32, usize)) {
        let mut at = POINT::default();
        unsafe { let _ = GetCursorPos(&mut at); }
        let (dx, dy) = (at.x - held.0, at.y - held.1);
        let d = &mut self.dialogs[i];
        if held.4 == 0 {
            d.at = (held.2 + dx, held.3 + dy);
            d.stale = true;
            return;
        }
        let z = self.dpi;
        let before = d.size;
        let wide = if held.4 & 2 > 0 { before.0 + dx as f32 / z } else if held.4 & 1 > 0 { before.0 - dx as f32 / z } else { before.0 };
        let tall = if held.4 & 8 > 0 { before.1 + dy as f32 / z } else if held.4 & 4 > 0 { before.1 - dy as f32 / z } else { before.1 };
        d.resize(&self.gfx, (wide, tall));
        if d.size == before { return; }
        if held.4 & 1 > 0 { d.at.0 += ((before.0 - d.size.0) * z).round() as i32; }
        if held.4 & 4 > 0 { d.at.1 += ((before.1 - d.size.1) * z).round() as i32; }
        d.grabbed = Some((at.x, at.y, d.at.0, d.at.1, held.4));
        self.rebuild_one(i);
    }

    fn point(&mut self, tip: Option<(String, Rect)>, origin: (i32, i32), zoom: f32) {
        let Some((text, r)) = tip else {
            self.waiting_tip = None;
            if let Some(t) = self.tip.take() { unsafe { let _ = DestroyWindow(t.window); } }
            return;
        };
        if self.tip.as_ref().is_some_and(|t| t.text == text) || self.waiting_tip.as_ref().is_some_and(|w| w.0 == text) { return; }
        if let Some(t) = self.tip.take() { unsafe { let _ = DestroyWindow(t.window); } }
        self.waiting_tip = Some((text, (origin.0 + ((r.x + r.w / 2.0) * zoom) as i32, origin.1 + ((r.y + r.h + 6.0) * zoom) as i32), Instant::now()));
    }

    fn show_tip(&mut self) {
        let Some((text, at, _)) = self.waiting_tip.take_if(|w| w.2.elapsed() > Duration::from_millis(500)) else { return };
        let z = self.dpi;
        let font = Font { wraps: true, ..Font::text(12.5) };
        let Ok(layout) = self.gfx.layout(&text, font, 360.0, 400.0) else { return };
        let (w, h) = self.gfx.size(&layout);
        let size = (((w + 22.0) * z).ceil() as i32, ((h + 13.0) * z).ceil() as i32);
        let place = ((at.0 - size.0 / 2).clamp(work().0.min(at.0 - size.0 / 2), (work().2 - size.0).max(at.0 - size.0 / 2)), at.1);
        let (Ok(mut surface), Ok(window)) = (Surface::new(&self.gfx, size.0, size.1), create(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT, "", size, place)) else { return };
        let look = &self.look;
        let _ = surface.paint(&self.gfx, z, true, |g| {
            let r = Rect { x: 0.5, y: 0.5, w: w + 21.0, h: h + 12.0 };
            g.fill(r, [7.0; 4], &g.solid(look.raised).cast().unwrap());
            g.edge(r, [7.0; 4], 1.0, look.rim);
            g.lay(11.0, 6.0, &layout, look.text);
        });
        surface.show(window, place.0, place.1, None);
        unsafe { let _ = ShowWindow(window, SW_SHOWNOACTIVATE); }
        self.tip = Some(Tip { window, text });
    }

    fn hear(&mut self, news: &Receiver<News>) {
        let (mut render, mut rebuild) = (false, false);
        while let Ok(news) = news.try_recv() {
            match news {
                News::Saved(stats, file) => { for d in &mut self.dialogs { if let Page::Tokens(p) = &mut d.page { p.making = false; } } self.notice_on(stats, match file { None => "L'enregistrement n'a pas marché. Réessaie.", Some(f) if share::copy_file(&f) => "GIF copié et enregistré dans tes images. Colle-le où tu veux.", _ => "Enregistrée dans tes images." }); rebuild = true; }
                News::Render => { render = true; rebuild = true; }
                News::Picked => { self.picked_up(); render = true; }
                News::Items(id, fresh) => { self.show(&id, fresh); render = true; }
                News::Music(on) => { render |= self.view.music != on; self.view.music = on; }
                News::Open(on) => { render |= self.claude_open != on; self.claude_open = on; }
                News::Hears(on) => { self.hears = on; render = true; rebuild = true; }
                News::Trust(now) => for d in &mut self.dialogs { if let Page::Settings(p) = &mut d.page { if !now.is_empty() && p.trust != now { p.trust = now.clone(); rebuild = true; } } },
                News::Sessions(live) => if !self.frozen { self.live = live; render = true; },
                News::RecapStep(n) => for i in 0..self.dialogs.len() { if let Some(b) = self.board(i) { b.percent = n; rebuild |= !b.ready; } },
                News::Recaps(all) => { self.recaps = all; for i in 0..self.dialogs.len() { self.post(i); } }
                News::Limits(all, notices) => { self.limits = all; self.notices.extend(notices); for d in &mut self.dialogs { if let Page::Tokens(p) = &mut d.page { p.limits = self.limits.clone(); rebuild |= p.ceilings; } } render = true; }
                News::Today(today) => { render |= self.today != today; self.today = today; }
                News::Extensions(all) => { self.extensions = all.clone(); for d in &mut self.dialogs { if let Page::Settings(p) = &mut d.page { p.extensions = all.clone(); rebuild = true; } } }
                News::Catalogue(found) => { self.shop.reading = if found.is_some() { Reading::Done } else { Reading::Failed }; self.shop.offers = found.unwrap_or_default(); self.show_shop(); }
                News::Step(id, now) => { if let Some(c) = self.shop.coming.iter_mut().find(|c| c.0 == id) { c.1 = now; } self.show_shop(); }
                News::Arrived(id, name, done) => {
                    self.shop.coming.retain(|c| c.0 != id);
                    if let Err(why) = done { self.shop.missed = Some((name, why)); }
                    else if self.settings.mascot_id == id || self.settings.decor == id { let same = self.settings.with(&[]); self.wear_all(same, true); }
                    self.survey();
                    self.show_shop();
                }
                News::Certified(ids) => for d in &mut self.dialogs { if let Page::Settings(p) = &mut d.page { p.certified = ids.clone(); self.certified = ids.clone(); rebuild = true; } },
                News::Percent(n) => for d in &mut self.dialogs { if let Page::Tokens(p) = &mut d.page { if p.books.is_none() { p.percent = n; rebuild = true; } } },
                News::Books(books) => { self.books = Some(*books); if let Some(d) = self.dialogs.iter_mut().find(|d| matches!(d.page, Page::Tokens(_))) {
                    if let Page::Tokens(p) = &mut d.page {
                        let first = p.books.is_none();
                        p.books = self.books.clone();
                        if first { p.viewed = p.level(); if p.trophies { d.hero.play(&mut d.sprites, &[levels::ALL[p.viewed].2]); } }
                        rebuild = true;
                    }
                    if let Some(i) = self.dialogs.iter().position(|d| matches!(&d.page, Page::Tokens(p) if p.sharing)) { self.preview(i); }
                } },
                News::Picture => rebuild |= self.dialogs.iter_mut().fold(false, |any, d| d.gallery.take() | any),
            }
        }
        if rebuild { self.rebuild(); }
        if render { self.render(); }
    }

    fn paint(&mut self, seconds: f64) {
        let mut c = context!(self, self.zoom, "");
        if let Some(call) = &self.call { let l = call.state(); self.view.level(l.level, l.by_app); }
        let dirty: Option<Dirty> = self.view.tick(seconds, &mut c, &mut self.sprites);
        let corner = self.view.corner(&self.settings, screen(), work(), self.companion.as_ref().map(|m| m.spot()));
        let place = (corner.0 + self.shift, corner.1);
        let dirty = dirty.or((place != self.place).then_some(None));
        if let Some(part) = dirty { self.view.front().show(self.window, place.0, place.1, if place == self.place { part } else { None }); self.place = place; }
        let gone = self.revealed && self.view.hidden(&self.settings);
        for d in &mut self.dialogs { if let Some(part) = d.tick(seconds, &c) { d.front().show(d.window, d.at.0, d.at.1, part); } }
        let moved = self.companion.as_mut().is_some_and(|m| m.tick(seconds, &c));
        self.crowd.tick(seconds, &c);
        if moved { self.lean(); }
        if gone { self.reveal(); }
    }

    fn check_trust(&self) {
        let open = self.dialogs.iter().any(|d| matches!(&d.page, Page::Settings(p) if p.page == 7 && p.linked && p.trust != "trusted"));
        if !open || win::tested() || self.trusting.swap(true, Ordering::SeqCst) { return; }
        let (tell, bell, busy) = (self.tell.clone(), self.bell, self.trusting.clone());
        std::thread::spawn(move || { let _ = tell.send(News::Trust(gate::trust())); ring(bell); std::thread::sleep(Duration::from_secs(2)); busy.store(false, Ordering::SeqCst); });
    }

    fn rate(&self) -> f64 {
        let mut rate = if self.view.moving() { self.screen_rate } else { self.view.rate(&self.settings) };
        for d in &self.dialogs { if d.stale || d.grabbed.is_some() { rate = 60.0; } else if d.moves() { rate = rate.max(d.hero.rate()); } }
        if let Some(m) = &self.companion { rate = rate.max(m.rate(&self.settings)); }
        rate = rate.max(self.crowd.rate(&self.settings));
        rate.max(2.0)
    }
}

fn pasted(most: usize) -> String {
    unsafe {
        let mut text = String::new();
        if OpenClipboard(None).is_err() { return text; }
        if let Ok(data) = GetClipboardData(13) {
            let block = HGLOBAL(data.0);
            let at = GlobalLock(block) as *const u16;
            if !at.is_null() {
                let length = (0..GlobalSize(block) / 2).take_while(|i| *at.add(*i) != 0).count().min(most);
                text = String::from_utf16_lossy(std::slice::from_raw_parts(at, length)).replace("\r\n", " ").replace(['\r', '\n', '\t'], " ");
                let _ = GlobalUnlock(block);
            }
        }
        let _ = CloseClipboard();
        text
    }
}

pub fn run() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let settings = Settings::load();
        let gfx = Gfx::new()?;
        let dpi = enlarged().unwrap_or(GetDpiForSystem() as f32 / 96.0);
        let zoom = dpi * settings.size;
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(answer), hInstance: instance, lpszClassName: w!("KlaybouRust"), hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        let mut view = View::new(&gfx, zoom, settings.flat)?;
        view.furnish(&settings);
        let window = create(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, "Klaybou", (view.front().wide, view.front().tall), (0, -10000))?;
        let (tell, news) = channel();
        let bell = CreateEventW(None, false, false, None)?;
        let shared = Arc::new(RwLock::new(settings.with(&[])));
        let feed: Arc<Mutex<Option<crate::feed::Feed>>> = Arc::default();
        let (told, watched, bell_at, fed) = (tell.clone(), shared.clone(), bell.0 as usize, feed.clone());
        let (gate_tell, gate_bell) = (tell.clone(), bell.0 as usize);
        if !win::tested() || option("--pipe").is_some() { gate::listen(shared.clone(), move || { let _ = gate_tell.send(News::Render); ring(gate_bell); }); }
        std::thread::spawn(move || {
            let _com = crate::uia::Com::start();
            let mut reader = Reader::new();
            let (mut spoken, mut capture) = (String::from("?"), String::new());
            let mut counter = Counter::new(crate::sessions::home());
            let mut counted: Option<Instant> = None;
            loop {
                let s = watched.read().unwrap().with(&[]);
                if spoken != s.language { capture = Say::new(&s.language).it("Capture d'écran").into(); spoken = s.language.clone(); }
                if !win::tested() { win::rescue(claude_app::main_window()); win::rescue(codex_app::main_window()); }
                let _ = told.send(News::Open(s.raw("launch") != "Claude" || claude_app::is_open()));
                if told.send(News::Sessions(reader.read(&s))).is_err() { return; }
                let fresh = fed.lock().unwrap().as_mut().map(|f| { let again = told.clone(); (f.session.clone(), f.poll(&capture, &move || { let _ = again.send(News::Render); ring(bell_at); })) });
                if let Some((id, items)) = fresh.filter(|f| !f.1.is_empty()) { let _ = told.send(News::Items(id, items)); }
                ring(bell_at);
                if s.yes("updates") { update::look(); }
                if (s.tokens || s.costs) && counted.is_none_or(|c| c.elapsed() > Duration::from_secs(15)) {
                    counted = Some(Instant::now());
                    let _ = told.send(News::Today(counter.poll(s.codex_follows)));
                    ring(bell_at);
                }
                for _ in 0..10 { std::thread::sleep(Duration::from_millis(200)); if gate::take_fresh() { break; } }
            }
        });
        if !win::tested() {
            let (tell, bell_at) = (tell.clone(), bell.0 as usize);
            crate::limits::watch(shared.clone(), move |all, notices| { let sent = tell.send(News::Limits(all, notices)).is_ok(); ring(bell_at); sent });
        }
        if !win::tested() || option("--musique").is_some() {
            let (tell, seen, bell_at) = (tell.clone(), shared.clone(), bell.0 as usize);
            audio::watch_music(move || { let s = seen.read().unwrap(); s.dances && !s.flat }, move |on| { let _ = tell.send(News::Music(on)); ring(bell_at); });
        }
        let mut app = App {
            look: Look::of(&settings), say: Say::new(&settings.language), sprites: Sprites::new(Wardrobe::of(&settings), (140.0 * zoom).ceil() as usize), gfx, settings, shared, zoom, dpi, logos: HashMap::new(), window, view, place: (0, -10000),
            shift: option("--shift").and_then(|v| v.parse().ok()).unwrap_or(0), dialogs: Vec::new(), tip: None, waiting_tip: None, live: Vec::new(), today: Today::default(), previous: HashMap::new(), toast: None, limits: Vec::new(), notices: Vec::new(), noticed: None, recaps: Vec::new(), books: None, ready: false, born: Instant::now(), recapping: Arc::default(), hidden: HashSet::new(), seen: HashSet::new(),
            wanted: String::new(), tell, bell: bell.0 as usize, busy: Arc::new(AtomicBool::new(false)), slid: Instant::now(), quits: false, frozen: false, recounted: Instant::now(), extensions: Vec::new(), shop: Shop::default(), certified: Vec::new(), screen_rate: refresh_rate(),
            hears: false, call: None, call_ended: None, message: None, awaited: HashMap::new(), began: HashMap::new(), feed, feed_end: 0.0, items: Vec::new(), shown_item: 0, exchange: None, ask: None, permit: None, bell_sound: Default::default(), door: None, keys: keys::Keys::new(window),
            companion: None, crowd: Crowd::default(), demo: None, shown: None, claude_open: true, revealed: true, front: (0, false), trusting: Arc::default(), pressing: false, tray: None, asked: None, free_gate: None, failed: false,
        };
        app.keys.renew(&app.settings);
        app.listen_for();
        app.free();
        app.render();
        app.paint(0.0);
        let _com = crate::uia::Com::start();
        if !win::aside() {
            let gate = CreateMutexW(None, true, w!("Klaybou"))?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                if setup::is_installed() { return Ok(()); }
                app.ask_first(prompt::Asked::Replace, "Klaybou est déjà lancé. Le remplacer par cette version ? Tes réglages sont gardés.");
            } else {
                app.free_gate = Some(gate);
                if !Settings::saved() {
                    if setup::is_installed() { app.settings = app.settings.with(&[("launch", if setup::starts_with_windows() { "Windows" } else { "Never" }.into())]); app.settings.save(); } else { app.ask_first(prompt::Asked::Install, ""); }
                } else if !setup::is_installed() && setup::has_older_copy() { app.ask_first(prompt::Asked::Older, "Mettre à jour Klaybou avec cette version ? Tes réglages sont gardés."); }
            }
        }
        if app.asked.is_none() { app.begin(); }
        if app.revealed { let _ = ShowWindow(window, SW_SHOWNOACTIVATE); }
        let mut script = crate::check::Script::read();

        let alarm = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)?;
        let (mut last, mut due, mut kept, mut quick) = (Instant::now(), Instant::now(), Instant::now(), Instant::now());
        let mut drawn: Vec<(f64, f64)> = Vec::new();
        while !app.quits {
            let now = Instant::now();
            if now >= due {
                let (moving, gap) = (app.view.moving(), (now - last).as_secs_f64() * 1000.0);
                app.paint((now - last).as_secs_f64().min(0.1));
                if script.is_some() && moving { drawn.push((now.elapsed().as_secs_f64() * 1000.0, gap)); }
                last = now;
                let step = Duration::from_secs_f64(1.0 / app.rate());
                due = if due + step < now { now + step } else { due + step };
            }
            if (app.call.is_some() || app.demo.is_some()) && quick.elapsed() > Duration::from_millis(80) { quick = Instant::now(); app.render(); }
            if kept.elapsed() > Duration::from_millis(500) {
                kept = Instant::now();
                app.view.blink();
                if update::phase() == update::Phase::Ready { app.renew(); }
                app.check_trust();
                if let Some(m) = &app.companion { let _ = SetWindowPos(m.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
                app.crowd.lift();
                let _ = SetWindowPos(window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                app.render();
                app.show_tip();
                if !app.ready && app.born.elapsed() > Duration::from_secs(20) { app.ready = true; if (app.settings.tokens || app.settings.costs) && !win::tested() && app.dialogs.is_empty() { archive::GENTLE.store(true, Ordering::SeqCst); app.count(); } }
                if app.recounted.elapsed() > Duration::from_secs(15) {
                    app.recounted = Instant::now();
                    if app.dialogs.iter().any(|d| matches!(d.page, Page::Tokens(_))) { app.count(); }
                }
            }
            if let Some(s) = &mut script { s.step(&mut |order, rest| obey(&mut app, order, rest)); if s.done() { break; } }
            let next = if script.is_some() { due.min(Instant::now() + Duration::from_millis(15)) } else { due };
            let wait = -((next.saturating_duration_since(Instant::now()).as_nanos() as i64 / 100).max(1));
            SetWaitableTimer(alarm, &wait, 0, None, None, false)?;
            MsgWaitForMultipleObjectsEx(Some(&[bell, alarm]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            app.hear(&news);
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                if message.message == WM_QUIT { return Ok(()); }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            let events = EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()));
            let before = (app.view.expanded, events.len());
            for (w, m, a, b) in events { app.event(w, m, a, b); }
            if before.1 > 0 && app.rate() > 30.0 { due = due.min(Instant::now()); }
        }
        if !drawn.is_empty() {
            let told = |mut v: Vec<f64>| { if v.is_empty() { return "aucune".to_string(); } v.sort_by(f64::total_cmp); format!("milieu {:.1} ms, 95 % sous {:.1} ms, pire {:.1} ms", v[v.len() / 2], v[v.len() * 95 / 100], v[v.len() - 1]) };
            eprintln!("{} images en mouvement a {:.0} Hz ; dessin : {} ; ecart entre deux images : {}", drawn.len(), app.screen_rate, told(drawn.iter().map(|d| d.0).collect()), told(drawn.iter().skip(1).map(|d| d.1).filter(|g| *g < 90.0).collect()));
        }
        Ok(())
    }
}

fn obey(app: &mut App, order: &str, rest: &str) {
    let numbers: Vec<f32> = rest.split(' ').filter_map(|n| n.parse().ok()).collect();
    let french = app.say.tongue == "fr";
    let told = move |fr: &'static str, en: &'static str| if french { fr } else { en };
    let i = app.dialogs.len().checked_sub(1);
    match order {
        "demander" => app.ask_first(match rest { "installer" => prompt::Asked::Install, "remplacer" => prompt::Asked::Replace, _ => prompt::Asked::Uninstall }, "Klaybou est déjà lancé. Le remplacer par cette version ? Tes réglages sont gardés."),
        "partager" => app.act(match rest { "copier" => Act::CopyShare, "garder" => Act::SaveShare, "gif" => Act::MakeGif, _ => Act::Sharing(rest != "non") }, i),
        "ouvrir" => { app.view.expanded = true; app.view.touched = now() + 1e6; app.render(); }
        "fermer" => { app.view.expanded = false; app.render(); }
        "reglages" => app.act(Act::Customize, None),
        "tokens" => app.act(Act::Tokens, None),
        "page" => app.act(Act::Page(rest.parse().unwrap_or(0)), i),
        "rayon" => app.act(Act::Aisle(rest == "decors"), i),
        "etagere" => app.act(Act::Shelf(rest.parse().unwrap_or(0)), i),
        "deplier" => app.act(Act::Unfold(match rest { "Langue" => "Langue", "Micro" => "Micro", _ => "Démarrage" }), i),
        "periode" => app.act(Act::Period(rest.parse().unwrap_or(0)), i),
        "modeles" => app.act(Act::BySession(false), i),
        "trophees" => app.act(Act::Trophies(true), i),
        "limites" => {
            let gauge = |p: &[f64]| crate::limits::Gauge::new(crate::limits::Span::from(p[1] as u64), p[2], if p[3] > 0.0 { now() + p[3] * 3600.0 } else { 0.0 }, now() - p.get(4).copied().unwrap_or(0.0) * 3600.0);
            app.limits.clear();
            for one in rest.split(',').map(|l| l.split('/').filter_map(|n| n.parse::<f64>().ok()).collect::<Vec<_>>()).filter(|p| p.len() > 3) {
                let blocked = (one[2] >= 100.0).then(|| (now() + one[3] * 3600.0, crate::limits::Span::from(one[1] as u64)));
                if let Some(l) = app.limits.iter_mut().find(|l| l.brand == one[0] as u8) { l.gauges.push(gauge(&one)); l.blocked = l.blocked.or(blocked); } else { app.limits.push(crate::limits::Limit { brand: one[0] as u8, gauges: vec![gauge(&one)], blocked }); }
            }
            app.render();
        }
        "maj" => app.act(if rest == "chercher" { Act::CheckUpdate } else { Act::GetUpdate }, i),
        "discret" => app.act(Act::Quiet(rest != "non"), None),
        "partage-direct" => app.act(Act::Share, i),
        "stats" => app.act(match rest { "" => Act::Recap(true), "niveau" => Act::Recap(false), "copier" => Act::RecapCopy, "garder" => Act::RecapSave, "gif" => Act::MakeGif, n => Act::RecapDays(n.parse().unwrap_or(7)) }, i),
        "voir-limites" => app.act(Act::Limits(true), i),
        "annonce" => {
            let n: Vec<f64> = rest.split(' ').filter_map(|n| n.parse().ok()).collect();
            use crate::limits::Step::*;
            let step = match n[1] as u32 { 0 => Back, 100 => Blocked, level => Near(level) };
            app.notices = vec![crate::limits::Notice { brand: n[0] as u8, step, gauge: crate::limits::Gauge::new(crate::limits::Span::from(n[2] as u64), n[3], if n[4] > 0.0 { now() + n[4] * 3600.0 } else { 0.0 }, now()) }];
            app.noticed = None;
            app.render();
        }
        "niveau" => app.act(Act::Level(rest.parse().unwrap_or(0)), i),
        "quitter-page" => if let Some(i) = i { app.close(i) },
        "mettre" => if let Some((k, v)) = rest.split_once('=') { app.apply(&[(k, v.to_string())]) },
        "souris" => {
            let (kind, _) = rest.split_once(' ').unwrap_or((rest, ""));
            let message = match kind { "bas" => WM_LBUTTONDOWN, "haut" => WM_LBUTTONUP, "part" => 0x02A3, _ => WM_MOUSEMOVE };
            let z = if i.is_some() { app.dpi } else { app.zoom };
            let window = i.map_or(app.window, |i| app.dialogs[i].window);
            let at = |k: usize| (numbers.get(k).copied().unwrap_or(0.0) * z) as i32;
            app.event(window, message, 0, ((at(1) & 0xFFFF) << 16 | at(0) & 0xFFFF) as isize);
        }
        "ecrire" => if let Some(i) = i { for c in rest.chars() { app.write(i, if c == '<' { 8 } else if c == '~' { 1 } else { c as u32 }); } },
        "chats" => {
            app.frozen = true;
            let made = |n: usize, line: &str| { let p: Vec<&str> = line.split('/').collect(); let mut s = Session::new(format!("essai-{n}"), p[1].into(), p.get(4) == Some(&"codex")); s.state = match p[0] { "a" => State::Waiting, "t" => State::Working, "f" => State::Done, _ => State::Idle }; s.since = now() - p[2].parse::<f64>().unwrap_or(0.0) * 60.0; s.detail = p.get(3).unwrap_or(&"").to_string(); s.link = Some("claude://code/continue?session=local_essai".into()); s };
            app.live = rest.split('|').filter(|l| l.contains('/')).enumerate().map(|(n, l)| made(n, l)).collect();
            app.render();
        }
        "question" => {
            app.frozen = true;
            let mut s = Session::new("essai-q".into(), told("Refonte du site", "Website redesign").into(), rest.contains("codex"));
            s.state = State::Waiting;
            s.link = Some("claude://code/continue?session=local_essai".into());
            s.ask_id = format!("ask-{rest}");
            let several = rest.contains("plusieurs");
            let options = |all: &[(&str, &str)]| all.iter().map(|o| (o.0.to_string(), o.1.to_string())).collect::<Vec<_>>();
            s.questions = vec![crate::ask::Question { text: if several { told("Quelles couleurs pour la page d'accueil ?", "Which colors for the home page?") } else { told("Quelle couleur pour les boutons de la page d'accueil ?", "Which color for the home page buttons?") }.into(), several, options: options(&[(told("Bleu", "Blue"), told("Comme le logo, sobre et lisible.", "Like the logo, calm and easy to read.")), ("Orange", told("Ressort plus sur fond sombre.", "Stands out more on a dark background.")), (told("Vert", "Green"), "")]) }];
            if rest.contains("bot") {
                s.name = told("Bot Discord", "Discord bot").into();
                s.questions = vec![crate::ask::Question { text: told("Je garde l'ancienne commande /help ou je la remplace par le nouveau menu ?", "Should I keep the old /help command or replace it with the new menu?").into(), several: false, options: options(&[(told("Le nouveau menu", "The new menu"), told("Plus clair, un bouton par catégorie.", "Clearer, one button per category.")), (told("Garder /help", "Keep /help"), told("Rien ne change.", "Nothing changes.")), (told("Les deux", "Both"), told("/help ouvre le menu.", "/help opens the menu."))]) }];
            }
            if rest.contains("deux") { s.questions.push(crate::ask::Question { text: "Et je publie quand ?".into(), several: false, options: options(&[("Maintenant", "Dès que les tests passent."), ("Ce soir", "À 20 h."), ("Demain", "Après relecture."), ("Jamais", "On garde en local.")]) }); }
            s.detail = s.questions[0].text.clone();
            let others = if rest.contains("bot") { app.live.iter().filter(|o| o.name != s.name).cloned().collect() } else { Vec::new() };
            app.live = [vec![s], others].concat();
            app.render();
        }
        "demande" => {
            app.frozen = true;
            let input = if rest.contains("commande") { serde_json::json!({ "command": "cargo build --release\ngit status", "description": told("Compile le projet et montre l'état", "Builds the project and shows its status") }) } else { serde_json::json!({ "file_path": told("C:/projets/site/accueil.html", "C:/projects/site/home.html"), "old_string": told("<h1>Bonjour</h1>\n<p>Un</p>\n<p>Deux</p>\n<p>Trois</p>\n<p>Quatre</p>\n<p>Cinq</p>\n<button>Voir</button>", "<h1>Hello</h1>\n<p>One</p>\n<p>Two</p>\n<p>Three</p>\n<p>Four</p>\n<p>Five</p>\n<button>View</button>"), "new_string": told("<h1>Bienvenue</h1>\n<p>Un</p>\n<p>Deux</p>\n<p>Trois</p>\n<p>Quatre</p>\n<p>Cinq</p>\n<button class=\"grand\">Voir</button>\n<footer>Fin</footer>", "<h1>Welcome</h1>\n<p>One</p>\n<p>Two</p>\n<p>Three</p>\n<p>Four</p>\n<p>Five</p>\n<button class=\"large\">View</button>\n<footer>End</footer>") }) };
            let mut s = Session::new("essai-p".into(), told("Refonte du site", "Website redesign").into(), rest.contains("codex"));
            s.state = State::Waiting;
            s.link = Some("claude://code/continue?session=local_essai".into());
            let request = crate::ask::Request::read(&format!("demande-{rest}"), if rest.contains("commande") { "Bash" } else { "Edit" }, &input, &app.say);
            (s.detail, s.ask_id) = (request.title.clone(), request.id.clone());
            s.request = Some(request);
            app.live = vec![s];
            app.render();
        }
        "appel" => {
            let mut s = app.live.first().cloned().unwrap_or_else(|| Session::new("essai-a".into(), told("Refonte du site", "Website redesign").into(), false));
            s.link = Some(String::new());
            let call = crate::call::Call::new(s, rest.contains("raconte"), app.say.tongue, "");
            { let mut l = call.line.lock().unwrap(); l.phase = crate::call::Phase::Live; l.status = app.say.it("Je t'écoute. Dis « c'est bon » pour raccrocher, ou ne dis plus rien.").into(); l.level = 0.7; l.by_app = true; l.live_since = now() - 75.0; }
            app.exchange = Some(call.session.clone());
            app.call = Some(call);
            app.render();
        }
        "sonner" => { let mut s = Session::new("essai-s".into(), told("Refonte du site", "Website redesign").into(), rest.contains("codex")); s.state = State::Done; s.since = now(); s.detail = told("Les boutons sont en orange.", "The buttons are now orange.").into(); s.link = Some(String::new()); app.frozen = true; app.live = vec![s.clone()]; app.toast = Some(Toast { session: s, end: now() + 20.0, reply: rest.contains("reponse"), rings: !rest.contains("reponse") }); app.render(); }
        "demandes" => { app.frozen = false; }
        "finir-appel" => { if let Some(c) = &app.call { let mut l = c.line.lock().unwrap(); l.phase = crate::call::Phase::Ended; l.status = app.say.it("Appel terminé.").into(); } app.render(); }
        "partage" => {
            let item = if let Some(code) = rest.strip_prefix("code ") { crate::feed::Shared::new("rust".into(), None, Some(code.replace('|', "\n")), None, None) } else {
                let _com = crate::uia::Com::start();
                let path = std::path::PathBuf::from(rest);
                let picture = std::fs::read(&path).ok().and_then(|b| crate::feed::decode(&b));
                let (tell, bell) = (app.tell.clone(), app.bell);
                let film = if rest.ends_with(".gif") { crate::film::Film::open(&path, move || { let _ = tell.send(News::Render); ring(bell); }) } else { None };
                crate::feed::Shared::new(path.file_name().unwrap().to_string_lossy().into(), Some(path), None, picture, film)
            };
            if app.exchange.is_none() { app.exchange = app.live.first().cloned(); }
            app.feed_end = now() + 1200.0;
            if let Some(id) = app.exchange.as_ref().map(|e| e.id.clone()) { app.show(&id, vec![Arc::new(item)]); }
            app.render();
        }
        "ecrire-a" => { app.act(Act::Write(rest.into()), None); }
        "taper" => { for u in rest.encode_utf16() { app.event(app.window, WM_CHAR, u as usize, 0); } }
        "clavier" => app.event(app.window, WM_KEYDOWN, numbers[0] as usize | (numbers.get(1).copied().unwrap_or(0.0) as usize) << 16, 0),
        "touche" => app.shortcut(rest),
        "presser" => unsafe { for flags in [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP] { let key = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(numbers[0] as u16), dwFlags: flags, ..Default::default() } } }; SendInput(&[key], size_of::<INPUT>() as i32); } },
        "musique" => { app.view.music = rest != "non"; app.render(); }
        "trace" => eprintln!("{rest}"),
        "demo" => app.start_demo(),
        "attribuer" => if let Some(i) = i { app.assign(i, numbers[0] as u32, numbers.get(1).copied().unwrap_or(0.0) as u32); },
        "attendre-touche" => app.act(Act::AwaitKey(match rest { "yes" => "yes", "talk" => "talk", "list" => "list", _ => "no" }), i),
        "dire" => eprintln!("{rest} : visible {} force {} taille {}x{} carte {:?} liste {} question {:?} message {:?} editeur {:?}", app.revealed, app.view.front().alpha, app.view.front().wide, app.view.front().tall, app.view.card().map(|c| (c.what, c.ringing, c.session.id.clone())), app.view.expanded, app.ask.as_ref().map(|a| (a.answers.clone(), a.picked.clone(), a.state())), app.message.is_some(), app.view.editor.borrow().text()),
        "molette" => app.view.wheel(numbers[0], numbers[1], numbers[2]),
        "clic" => { let (x, y) = (numbers[0], numbers[1]); if let Some(a) = app.view.press(x, y) { app.act(a, None); } }
        "defiler" => if let Some(i) = i { let c = context!(app, app.dpi, ""); app.dialogs[i].wheel(numbers[0], numbers[1], numbers[2], &c) },
        "foule" => match (numbers.first(), numbers.get(1)) {
            (None, _) => eprintln!("{}", app.crowd.tell()),
            (Some(n), None) => for k in 0..*n as i32 { app.spawn((400.0 + 160.0 * k as f64, 200.0), 0.0, pages::stranger(&app.extensions)); },
            (Some(k), Some(step)) => if *step > 1.0 { app.crowd.release(*k as usize); } else if let Some((from, to)) = app.crowd.way(*k as usize) { app.crowd.press(*k as usize, from); app.crowd.drag(*k as usize, to, &app.settings); }
        },
        "lancer" => { let speed = (numbers[1] as f64, numbers[2] as f64); if numbers[0] < 0.0 { if let Some(m) = &mut app.companion { m.hurl(speed); } } else { app.crowd.hurl(numbers[0] as usize, speed); } }
        "ou" => eprintln!("principale {:?}", app.companion.as_ref().map(|m| m.spot())),
        "choisir" => app.act(Act::PickOption(rest.parse().unwrap_or(0)), None),
        "image" => {
            app.dialogs.iter_mut().for_each(|d| d.stale = true);
            let (kind, file) = rest.split_once(' ').unwrap_or(("overlay", rest));
            if let ("compagnon", Some(m)) = (kind, &mut app.companion) { let _ = std::fs::write(file, m.image()); return; }
            if let Some(k) = kind.strip_prefix("foule") { let _ = std::fs::write(file, app.crowd.image(k.parse().unwrap_or(99))); return; }
            let (w, h, pixels) = match (kind, i) { ("fenetre", Some(i)) => { let d = &mut app.dialogs[i]; (d.front().wide, d.front().tall, d.pixels().to_vec()) } _ => (app.view.front().wide, app.view.front().tall, app.view.pixels().to_vec()) };
            let _ = std::fs::write(file, [&w.to_le_bytes()[..], &h.to_le_bytes()[..], &pixels].concat());
        }
        _ => {}
    }
}

use crate::audio::mic_used;
use crate::codex;
use crate::labels;
use crate::log::log;
use crate::sessions::Session;
use crate::tail::Tail;
use crate::uia::{Node, Uia};
use crate::win::{self, Handle, Parked};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{HWND_TOPMOST, SW_SHOWMINNOACTIVE};

pub const PROCESS: &str = "chatgpt";

struct Guard { before: Handle, known: bool, pids: HashSet<u32>, calm: AtomicI64, watching: AtomicBool, begun: Instant }

impl Guard {
    fn give_back(&self) { if !self.known && self.pids.contains(&win::owner(win::front())) { win::activate(self.before); } }
    fn now(&self) -> i64 { self.begun.elapsed().as_millis() as i64 }
}

pub struct CodexApp { uia: Uia, guard: Arc<Guard>, known: Vec<Handle>, aside: HashMap<Handle, (i32, i32)>, window: Handle, parked: Option<Parked>, events: Option<Tail>, live: bool, summoned: bool, mic_seen: bool, tidied: Instant }

pub fn main_window() -> Handle { win::windows_of(&win::pids(PROCESS), true).into_iter().find(|h| win::resizable(*h)).unwrap_or(0) }

pub fn in_front() -> bool { win::pids(PROCESS).contains(&win::owner(win::front())) }

impl CodexApp {
    pub fn connect() -> Option<CodexApp> {
        if win::tested() { return None; }
        let pids = win::pids(PROCESS);
        if pids.is_empty() { return None; }
        let before = win::front();
        let known = win::windows_of(&pids, true);
        let guard = Arc::new(Guard { before, known: known.contains(&before), pids, calm: AtomicI64::new(0), watching: AtomicBool::new(false), begun: Instant::now() });
        let mut app = CodexApp { uia: Uia::new().ok()?, guard, known, aside: HashMap::new(), window: main_window(), parked: None, events: None, live: false, summoned: false, mic_seen: false, tidied: Instant::now() };
        app.hide();
        Some(app)
    }

    pub fn look(sessions: &[Session]) -> String {
        let window = main_window();
        let Ok(uia) = Uia::new() else { return "pas d'accès".into() };
        let guard = Arc::new(Guard { before: win::front(), known: true, pids: win::pids(PROCESS), calm: AtomicI64::new(0), watching: AtomicBool::new(false), begun: Instant::now() });
        let app = CodexApp { uia, guard, known: Vec::new(), aside: HashMap::new(), window, parked: None, events: None, live: false, summoned: false, mic_seen: false, tidied: Instant::now() };
        let title = app.title();
        format!("fenêtre {}, réduite {}, titre {} lettres, bas {:?}, chat affiché connu {}, bouton vocal {:?}, raccrocher {}", window != 0, win::minimized(window), title.chars().count(), app.lowest_buttons(), sessions.iter().any(|s| s.codex && s.name == title), app.find(window, labels::VOICE_START).map(|b| b.enabled), app.end_buttons().len())
    }

    pub fn in_call(&mut self) -> bool {
        if self.live && self.happened("realtime_session_closed") { self.live = false; }
        if self.live && !self.mic_seen { self.mic_seen = mic_used(PROCESS); }
        self.live || self.events.is_none() && mic_used(PROCESS)
    }

    pub fn start_call(&mut self, session: &Session) -> Option<&'static str> {
        log(&format!("codex call to {}", session.id.get(..8).unwrap_or("")));
        let file = codex::files(false).into_iter().find(|f| codex::thread_of(&f.path) == session.id);
        let Some(file) = file.filter(|_| self.navigate(session)) else { return Some("Codex n'a pas affiché ce chat.") };
        self.events = Some(Tail::new(Some(file.path)));
        let mut found = None;
        if !self.wait(5000, |a| { found = a.find(a.window, labels::VOICE_START); found.as_ref().is_some_and(|b| b.enabled) }) { return Some("Le vocal n'est pas disponible dans ce chat Codex."); }
        for attempt in 1..=2 {
            let Some(start) = found.take() else { break };
            let since = Instant::now();
            self.click(self.window, &start);
            self.live = self.wait(8000, |a| a.happened("realtime_session_started"));
            log(&format!("codex open try {attempt}{}{} ms", if self.live { " ok in " } else { " no effect in " }, since.elapsed().as_millis()));
            if self.live { self.keep_focus(); return None; }
            if mic_used(PROCESS) { self.end_call(); return Some("Codex n'a pas affiché ce chat."); }
            found = self.find(self.window, labels::VOICE_START);
        }
        Some("L'appel n'a pas démarré. Réessaie depuis Codex.")
    }

    pub fn end_call(&mut self) -> bool {
        for attempt in 1..=5 {
            if self.over(attempt > 1) { return true; }
            let mut ends = Vec::new();
            if !self.wait(1000, |a| { ends = a.end_buttons(); !ends.is_empty() }) {
                log(&format!("codex hang up try {attempt}, no button among {}", self.lowest_buttons().join(" / ")));
                continue;
            }
            let since = Instant::now();
            let direct = attempt > 1 || !win::visible(ends[0].0);
            if direct { for (_, end) in &ends { self.keep_focus(); let _ = end.invoke(); } } else { self.click(ends[0].0, &ends[0].1); }
            let ended = self.wait(1800, |a| a.over(true));
            log(&format!("codex hang up try {attempt}{}{}{} ms", if direct { ", direct," } else { "" }, if ended { " ok in " } else { " no effect in " }, since.elapsed().as_millis()));
            if ended { return true; }
        }
        false
    }

    fn over(&mut self, pressed: bool) -> bool {
        let open = if self.live { !self.happened("realtime_session_closed") && !(pressed && self.mic_seen && !mic_used(PROCESS)) } else { mic_used(PROCESS) };
        if !open { self.live = false; }
        !open
    }

    pub fn release_if_in_front(&mut self) {
        if !self.guard.watching.load(Ordering::SeqCst) && self.parked.is_some_and(|p| p.in_front()) { self.release(true); log("codex window released, opened by the user"); }
        if self.parked.is_some() && self.tidied.elapsed() > Duration::from_millis(500) { self.tidy(); }
    }

    fn release(&mut self, by_user: bool) {
        for (h, at) in self.aside.drain() { if win::exists(h) { win::move_to(h, HWND_TOPMOST, at.0, at.1); } }
        let Some(p) = self.parked.take() else { return };
        p.restore(by_user);
        if self.summoned && !by_user { win::show(self.window, SW_SHOWMINNOACTIVE); }
    }

    fn hide(&mut self) {
        if self.window == 0 || self.parked.is_some() || self.guard.before == self.window { return; }
        self.parked = Parked::park(self.window);
        if let Some(p) = &self.parked { log(&format!("codex parked at {}", p.place())); }
    }

    fn tidy(&mut self) {
        self.tidied = Instant::now();
        for extra in win::windows_of(&self.guard.pids, true) {
            if extra == self.window || self.known.contains(&extra) || self.aside.contains_key(&extra) || !win::topmost(extra) { continue; }
            let Some(r) = win::rect(extra) else { continue };
            self.aside.insert(extra, (r.left, r.top));
            let (x, y) = win::hideout(&win::screens(), r.right - r.left, r.bottom - r.top);
            win::move_to(extra, HWND_TOPMOST, x, y);
            log("codex call window put aside");
        }
    }

    fn navigate(&mut self, session: &Session) -> bool {
        let since = Instant::now();
        self.summoned = self.window == 0;
        if !self.summoned && self.title() == session.name && codex::names().values().filter(|n| **n == session.name).count() == 1 { return true; }
        self.keep_focus();
        let Some(page) = session.page.clone() else { return false };
        std::thread::spawn(move || win::browse(&page));
        if self.summoned && !self.wait(10000, |a| { a.window = main_window(); a.window != 0 }) { return false; }
        self.hide();
        let (mut title, mut steady) = (String::new(), Instant::now());
        let shown = self.wait(8000, |a| {
            let now = a.title();
            if now != title { title = now; steady = Instant::now(); }
            !title.is_empty() && steady.elapsed() > Duration::from_millis(if title == session.name { 700 } else { 2500 })
        });
        log(&format!("codex chat {} in {} ms", if !shown { "not shown" } else if title == session.name { "shown" } else { "shown under another name" }, since.elapsed().as_millis()));
        shown
    }

    fn title(&self) -> String { self.uia.window(self.window).and_then(|w| self.uia.all(&w, Some(UIA_DocumentControlTypeId), false)).ok().and_then(|d| d.into_iter().next()).map(|d| d.name).unwrap_or_default() }

    fn happened(&mut self, what: &str) -> bool {
        let mark = format!("\"{what}\"");
        self.events.as_mut().is_some_and(|e| e.fresh().iter().filter(|l| l.contains("\"realtime_item\"") && l.contains(&mark)).count() > 0)
    }

    fn end_buttons(&self) -> Vec<(Handle, Node)> { [true, false].into_iter().flat_map(|shown| win::windows_of(&self.guard.pids, shown)).filter_map(|h| self.find(h, labels::VOICE_END).map(|b| (h, b))).collect() }

    fn lowest_buttons(&self) -> Vec<String> {
        let mut all = self.uia.window(self.window).and_then(|w| self.uia.all(&w, Some(UIA_ButtonControlTypeId), false)).unwrap_or_default();
        all.retain(Node::seen);
        all.sort_by_key(|b| -b.rect.bottom);
        all.into_iter().take(6).map(|b| b.name).collect()
    }

    fn find(&self, window: Handle, names: &[&str]) -> Option<Node> { self.uia.window(window).ok().and_then(|w| self.uia.first(&w, UIA_ButtonControlTypeId, names)).filter(Node::seen) }

    fn click(&self, window: Handle, node: &Node) {
        let Ok(now) = self.uia.again(node) else { return };
        self.keep_focus();
        let (x, y) = now.middle();
        win::click(window, x, y);
    }

    fn keep_focus(&self) {
        let guard = self.guard.clone();
        guard.calm.store(guard.now() + 3000, Ordering::SeqCst);
        if guard.known || guard.watching.swap(true, Ordering::SeqCst) { return; }
        std::thread::spawn(move || {
            while guard.now() < guard.calm.load(Ordering::SeqCst) { guard.give_back(); std::thread::sleep(Duration::from_millis(8)); }
            guard.watching.store(false, Ordering::SeqCst);
        });
    }

    fn wait(&mut self, ms: u64, mut ready: impl FnMut(&mut CodexApp) -> bool) -> bool {
        let since = Instant::now();
        loop {
            self.release_if_in_front();
            if ready(self) { return true; }
            std::thread::sleep(Duration::from_millis(40));
            if since.elapsed() >= Duration::from_millis(ms) { return false; }
        }
    }
}

impl Drop for CodexApp {
    fn drop(&mut self) {
        self.guard.calm.store(self.guard.now() + 300, Ordering::SeqCst);
        self.guard.give_back();
        self.release(false);
    }
}

pub enum CallApp { Claude(crate::claude_app::ClaudeApp), Codex(CodexApp) }

impl CallApp {
    pub fn connect(codex: bool, tongue: &str) -> Option<CallApp> { if codex { CodexApp::connect().map(CallApp::Codex) } else { crate::claude_app::ClaudeApp::connect(win::front(), tongue).map(CallApp::Claude) } }
    pub fn in_call(&mut self) -> bool { match self { CallApp::Claude(a) => a.in_call(), CallApp::Codex(a) => a.in_call() } }
    pub fn start_call(&mut self, s: &Session) -> Option<&'static str> { match self { CallApp::Claude(a) => a.start_call(s), CallApp::Codex(a) => a.start_call(s) } }
    pub fn end_call(&mut self) -> bool { match self { CallApp::Claude(a) => a.end_call(), CallApp::Codex(a) => a.end_call() } }
    pub fn release_if_in_front(&mut self) { match self { CallApp::Claude(a) => a.release_if_in_front(), CallApp::Codex(a) => a.release_if_in_front() } }
}


use crate::sessions::{now, Session, State};
use crate::uia::{Com, Uia};
use crate::win;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PROCESS: &str = "gemini";
const SHOWN: f64 = 30.0 * 60.0;

pub fn place() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Google\Gemini\Gemini.exe")).filter(|p| p.exists()) }

pub fn present() -> bool { place().is_some() }

pub fn open() { if let Some(p) = place() { let _ = std::process::Command::new(p).spawn(); } }

pub fn in_front() -> bool { win::pids(PROCESS).contains(&win::owner(win::front())) }

fn answering(uia: &Uia, window: win::Handle) -> Option<bool> {
    let root = uia.window(window).ok()?;
    let look = || Some(uia.classed(&root, "send-button").ok()?.into_iter().find(|n| { let words: Vec<&str> = n.class.split_whitespace().collect(); words.contains(&"send-button") && words.contains(&"stop") }));
    let Some(stop) = look()? else { return Some(false) };
    stop.scroll_into_view();
    std::thread::sleep(Duration::from_millis(500));
    Some(look()?.is_some())
}

#[derive(Default)]
struct Turn { since: f64, busy: bool, ended: bool, misses: u32 }

impl Turn {
    fn learn(&mut self, busy: bool) {
        if busy {
            if !self.busy { *self = Turn { since: now(), busy: true, ..Default::default() }; }
            self.misses = 0;
        } else if self.busy {
            self.misses += 1;
            if self.misses > 1 { *self = Turn { since: now(), ended: true, ..Default::default() }; }
        }
    }

    fn lose(&mut self) { if self.busy { *self = Turn::default(); } }

    fn state(&self) -> Option<State> { if self.busy { Some(State::Working) } else { (self.ended && now() - self.since < SHOWN).then_some(State::Done) } }
}

pub struct Watcher { turn: Arc<Mutex<Turn>>, wanted: Arc<AtomicBool> }

impl Watcher {
    pub fn start() -> Watcher {
        let (turn, wanted) = (Arc::<Mutex<Turn>>::default(), Arc::new(AtomicBool::new(false)));
        let (seen, asked) = (Arc::downgrade(&turn), wanted.clone());
        std::thread::spawn(move || {
            let _com = Com::start();
            let Ok(uia) = Uia::new() else { return };
            loop {
                std::thread::sleep(Duration::from_millis(1500));
                let Some(turn) = seen.upgrade() else { return };
                if !asked.load(Ordering::SeqCst) { *turn.lock().unwrap() = Turn::default(); continue; }
                let pids = win::pids(PROCESS);
                if pids.is_empty() { *turn.lock().unwrap() = Turn::default(); continue; }
                let windows: Vec<win::Handle> = win::windows_of(&pids, true).into_iter().filter(|h| win::resizable(*h)).collect();
                if windows.is_empty() { turn.lock().unwrap().lose(); continue; }
                let read: Vec<bool> = windows.into_iter().filter_map(|h| answering(&uia, h)).collect();
                if !read.is_empty() { turn.lock().unwrap().learn(read.contains(&true)); }
            }
        });
        Watcher { turn, wanted }
    }

    pub fn read(&self, wanted: bool) -> Option<Session> {
        self.wanted.store(wanted, Ordering::SeqCst);
        if !wanted { return None; }
        let turn = self.turn.lock().unwrap();
        let mut session = Session::new("gemini".into(), "Gemini".into(), false);
        session.other = 2;
        session.state = turn.state()?;
        session.since = turn.since;
        Some(session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_ends_after_two_quiet_looks() {
        let mut t = Turn::default();
        t.learn(false);
        assert_eq!(t.state(), None);
        t.learn(true);
        assert_eq!(t.state(), Some(State::Working));
        t.learn(false);
        assert_eq!(t.state(), Some(State::Working));
        t.learn(false);
        assert_eq!(t.state(), Some(State::Done));
        t.learn(true);
        assert_eq!(t.state(), Some(State::Working));
        t.lose();
        assert_eq!(t.state(), None);
    }
}

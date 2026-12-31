use crate::ask::{Ask, Permit};
use crate::sessions::Session;
use crate::win::{self, Handle};

mod atspi;
mod page;

use atspi::Bus;
use page::{Page, Problem};

const PROCESS: &str = "claude-desktop";

pub struct ClaudeApp { page: Page<Bus> }

pub fn main_window() -> Handle { 0 }

pub fn is_open() -> bool { !win::pids(PROCESS).is_empty() }

pub fn in_front() -> bool { let front = win::front(); front != 0 && win::pids(PROCESS).contains(&win::owner(front)) }

impl ClaudeApp {
    pub fn connect(_before: Handle, _tongue: &str) -> Option<ClaudeApp> {
        if win::tested() { return None; }
        match Bus::reach() {
            Ok(bus) => Some(ClaudeApp { page: Page::new(bus) }),
            Err(e) => { crate::log::log(&format!("claude out of reach: {e}")); None }
        }
    }

    pub fn look(sessions: &[Session]) -> String { match Bus::reach() { Ok(bus) => Page::new(bus).look(sessions), Err(e) => format!("pas d'accès : {e}") } }

    pub fn in_call(&self) -> bool { false }
    pub fn release_if_in_front(&mut self) {}
    pub fn start_call(&mut self, _session: &Session) -> Problem { Some("L'appel vocal n'est pas disponible sur cette session.") }
    pub fn end_call(&mut self) -> bool { true }
    pub fn send(&mut self, _session: &Session, _text: &str) -> Problem { Some("Le message n'est pas parti : l'app n'a pas proposé de l'envoyer.") }
    pub fn answer(&mut self, ask: &Ask) -> Problem { self.page.answer(ask) }
    pub fn decide(&mut self, permit: &Permit, allow: bool) -> Problem { self.page.decide(permit, allow, &|| permit.session.still_asks(&permit.request.id)) }
}

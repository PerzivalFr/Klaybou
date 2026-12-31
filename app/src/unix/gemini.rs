use crate::sessions::Session;

pub const PROCESS: &str = "gemini";

pub fn present() -> bool { false }
pub fn open() {}
pub fn in_front() -> bool { false }

pub struct Watcher;

impl Watcher {
    pub fn start() -> Watcher { Watcher }
    pub fn read(&self, _wanted: bool) -> Option<Session> { None }
}

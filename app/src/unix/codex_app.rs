use crate::claude_app::ClaudeApp;
use crate::sessions::Session;
use crate::win::{self, Handle};

pub const PROCESS: &str = "chatgpt";

pub struct CodexApp;

pub fn main_window() -> Handle { 0 }
pub fn in_front() -> bool { false }

impl CodexApp { pub fn look(_sessions: &[Session]) -> String { String::new() } }

pub enum CallApp { Claude(ClaudeApp) }

impl CallApp {
    pub fn connect(codex: bool, tongue: &str) -> Option<CallApp> { if codex { None } else { ClaudeApp::connect(win::front(), tongue).map(CallApp::Claude) } }
    pub fn in_call(&mut self) -> bool { let CallApp::Claude(a) = self; a.in_call() }
    pub fn start_call(&mut self, s: &Session) -> Option<&'static str> { let CallApp::Claude(a) = self; a.start_call(s) }
    pub fn end_call(&mut self) -> bool { let CallApp::Claude(a) = self; a.end_call() }
    pub fn release_if_in_front(&mut self) { let CallApp::Claude(a) = self; a.release_if_in_front() }
}

use crate::ask::{Ask, Permit};
use crate::sessions::Session;
use crate::win::Handle;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{NSRunningApplication, NSWorkspace};
use objc2_foundation::NSString;

const CLAUDE: &str = "com.anthropic.claudefordesktop";

type Problem = Option<&'static str>;

pub struct ClaudeApp;

pub fn main_window() -> Handle { 0 }
pub fn runs(bundle: &str) -> bool { autoreleasepool(|_| NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(bundle)).iter().any(|a| !a.isTerminated())) }
pub fn is_open() -> bool { runs(CLAUDE) }
pub fn in_front() -> bool { autoreleasepool(|_| NSWorkspace::sharedWorkspace().frontmostApplication().and_then(|a| a.bundleIdentifier()).is_some_and(|b| b.to_string() == CLAUDE)) }

impl ClaudeApp {
    pub fn connect(_before: Handle, _tongue: &str) -> Option<ClaudeApp> { None }
    pub fn look(_sessions: &[Session]) -> String { String::new() }
    pub fn in_call(&self) -> bool { false }
    pub fn release_if_in_front(&mut self) {}
    pub fn start_call(&mut self, _session: &Session) -> Problem { None }
    pub fn end_call(&mut self) -> bool { true }
    pub fn send(&mut self, _session: &Session, _text: &str) -> Problem { None }
    pub fn answer(&mut self, _ask: &Ask) -> Problem { None }
    pub fn decide(&mut self, _permit: &Permit, _allow: bool) -> Problem { None }
}

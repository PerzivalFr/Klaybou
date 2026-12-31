use crate::desk::codes;
use crate::settings::Settings;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{NSEvent, NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;

pub fn key_name(key: u32) -> Option<String> { codes::name(key) }

pub fn held_now() -> u32 { codes::merged(crate::desk::flags(NSEvent::modifierFlags_class())) }

pub fn copy(text: &str) {
    autoreleasepool(|_| {
        let board = NSPasteboard::generalPasteboard();
        board.clearContents();
        board.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString });
    });
}

pub struct Keys;

impl Keys {
    pub fn new(_window: crate::gfx::Window) -> Keys { Keys }
    pub fn is_taken(&self, _name: &str) -> bool { false }
    pub fn pause(&mut self, _on: bool, _s: &Settings) {}
    pub fn need(&mut self, _names: &str, _digits: usize, _s: &Settings) {}
    pub fn renew(&mut self, _s: &Settings) {}
    pub fn hot(&mut self, _id: i32) -> Option<String> { None }
    pub fn raw(&mut self, _key: u32, _down: bool) -> Option<String> { None }
}

use crate::keys::{read, NAMES};
use crate::settings::Settings;
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use windows::core::HSTRING;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;

const DIGIT: i32 = 100;
const PAD: i32 = 110;

pub fn key_name(key: u32) -> Option<String> {
    unsafe {
        let place = MapVirtualKeyW(key, MAPVK_VK_TO_VSC);
        let mut text = [0u16; 64];
        let length = if place == 0 { 0 } else { GetKeyNameTextW((place << 16 | if matches!(key, 33..=40 | 45 | 46) { 1 << 24 } else { 0 }) as i32, &mut text) };
        (length > 0).then(|| String::from_utf16_lossy(&text[..length as usize]))
    }
}

pub fn held_now() -> u32 {
    let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) < 0 };
    down(VK_CONTROL) as u32 * 2 | down(VK_MENU) as u32 | down(VK_SHIFT) as u32 * 4 | (down(VK_LWIN) || down(VK_RWIN)) as u32 * 8
}

pub fn heard(input: LPARAM) -> Option<(u32, bool)> {
    unsafe {
        let mut data = RAWINPUT::default();
        let mut size = size_of::<RAWINPUT>() as u32;
        let got = GetRawInputData(HRAWINPUT(input.0 as *mut _), RID_INPUT, Some(&mut data as *mut _ as *mut _), &mut size, size_of::<RAWINPUTHEADER>() as u32);
        if got == u32::MAX || data.header.dwType != RIM_TYPEKEYBOARD.0 { return None; }
        let k = data.data.keyboard;
        Some((k.VKey as u32, k.Flags & 1 == 0))
    }
}

fn tested() -> bool { crate::win::tested() && crate::option("--touches").is_none() }

pub struct Keys { window: HWND, taken: HashSet<String>, paused: bool, needed: String, digits: usize, held: HashSet<u32>, waited: Vec<(String, u32, u32)>, pressed: HashMap<String, Instant> }

impl Keys {
    pub fn new(window: HWND) -> Keys {
        if !tested() { unsafe { let _ = RegisterRawInputDevices(&[RAWINPUTDEVICE { usUsagePage: 1, usUsage: 6, dwFlags: RIDEV_INPUTSINK, hwndTarget: window }], size_of::<RAWINPUTDEVICE>() as u32); } }
        Keys { window, taken: HashSet::new(), paused: false, needed: "list talk".into(), digits: 0, held: HashSet::new(), waited: Vec::new(), pressed: HashMap::new() }
    }

    pub fn is_taken(&self, name: &str) -> bool { self.taken.contains(name) }

    pub fn pause(&mut self, on: bool, s: &Settings) { if self.paused != on { self.paused = on; self.renew(s); } }

    pub fn need(&mut self, names: &str, digits: usize, s: &Settings) {
        if self.needed == names && self.digits == digits { return; }
        self.needed = names.into();
        self.digits = digits;
        self.renew(s);
    }

    pub fn renew(&mut self, s: &Settings) {
        self.taken.clear();
        self.waited.clear();
        if tested() { return; }
        unsafe {
            for id in (1..=NAMES.len() as i32).chain(DIGIT + 1..=DIGIT + 9).chain(PAD + 1..=PAD + 9) { let _ = UnregisterHotKey(self.window, id); }
            for (i, name) in NAMES.iter().enumerate() {
                let Some((held, key)) = read(s.raw(&format!("key-{name}"))).filter(|_| !self.paused) else { continue };
                let id = i as i32 + 1;
                if RegisterHotKey(self.window, id, HOT_KEY_MODIFIERS(held) | MOD_NOREPEAT, key).is_err() { self.taken.insert(name.to_string()); }
                else if !self.needed.split(' ').any(|n| n == *name) { let _ = UnregisterHotKey(self.window, id); }
                else { self.waited.push((name.to_string(), held, key)); }
            }
            for i in 1..=if self.paused { 0 } else { self.digits as i32 } {
                let _ = RegisterHotKey(self.window, DIGIT + i, MOD_NOREPEAT, 0x30 + i as u32);
                let _ = RegisterHotKey(self.window, PAD + i, MOD_NOREPEAT, 0x60 + i as u32);
                self.waited.push((i.to_string(), 0, 0x30 + i as u32));
                self.waited.push((i.to_string(), 0, 0x60 + i as u32));
            }
        }
    }

    pub fn hot(&mut self, id: i32) -> Option<String> { let name = if id > DIGIT { (id % 10).to_string() } else { NAMES.get(id as usize - 1)?.to_string() }; self.fire(name) }

    pub fn raw(&mut self, key: u32, down: bool) -> Option<String> {
        if !down { self.held.remove(&key); return None; }
        if !self.held.insert(key) { return None; }
        let with = |all: [u32; 3], bit: u32| if all.iter().any(|k| self.held.contains(k)) { bit } else { 0 };
        let held = with([0x11, 0xA2, 0xA3], 2) | with([0x12, 0xA4, 0xA5], 1) | with([0x10, 0xA0, 0xA1], 4) | with([0x5B, 0x5B, 0x5C], 8);
        let name = self.waited.iter().find(|w| w.1 == held && w.2 == key)?.0.clone();
        self.fire(name)
    }

    fn fire(&mut self, name: String) -> Option<String> {
        if self.pressed.get(&name).is_some_and(|p| p.elapsed().as_millis() < 150) { return None; }
        self.pressed.insert(name.clone(), Instant::now());
        Some(name)
    }
}

pub fn copy(text: &str) {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::*;
    let wide: Vec<u16> = HSTRING::from(text).as_wide().iter().copied().chain([0]).collect();
    unsafe {
        if OpenClipboard(None).is_err() { return; }
        let _ = EmptyClipboard();
        if let Ok(block) = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) {
            let at = GlobalLock(block) as *mut u16;
            if !at.is_null() { std::ptr::copy_nonoverlapping(wide.as_ptr(), at, wide.len()); let _ = GlobalUnlock(block); let _ = SetClipboardData(13, HANDLE(block.0)); }
        }
        let _ = CloseClipboard();
    }
}

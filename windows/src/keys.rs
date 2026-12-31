use crate::say::Say;
use crate::settings::Settings;
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use windows::core::HSTRING;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;

pub const NAMES: [&str; 5] = ["close", "list", "no", "talk", "yes"];
pub fn setting(name: &str) -> &'static str { match name { "close" => "key-close", "list" => "key-list", "no" => "key-no", "talk" => "key-talk", _ => "key-yes" } }

const DIGIT: i32 = 100;
const PAD: i32 = 110;

const CODES: &[(&str, u32)] = &[
    ("Back", 8), ("Tab", 9), ("Clear", 12), ("Return", 13), ("Enter", 13), ("Pause", 19), ("Capital", 20), ("CapsLock", 20), ("Space", 32), ("PageUp", 33), ("Prior", 33), ("Next", 34), ("PageDown", 34), ("End", 35), ("Home", 36),
    ("Left", 37), ("Up", 38), ("Right", 39), ("Down", 40), ("Select", 41), ("Print", 42), ("Execute", 43), ("Snapshot", 44), ("PrintScreen", 44), ("Insert", 45), ("Delete", 46), ("Help", 47), ("Apps", 93), ("Multiply", 106), ("Add", 107), ("Separator", 108), ("Subtract", 109),
    ("Decimal", 110), ("Divide", 111), ("NumLock", 144), ("Scroll", 145), ("BrowserBack", 166), ("BrowserForward", 167), ("BrowserRefresh", 168), ("BrowserStop", 169), ("BrowserSearch", 170), ("BrowserFavorites", 171), ("BrowserHome", 172),
    ("VolumeMute", 173), ("VolumeDown", 174), ("VolumeUp", 175), ("MediaNextTrack", 176), ("MediaPreviousTrack", 177), ("MediaStop", 178), ("MediaPlayPause", 179), ("LaunchMail", 180), ("SelectMedia", 181), ("LaunchApplication1", 182), ("LaunchApplication2", 183),
    ("Oem1", 186), ("OemSemicolon", 186), ("OemPlus", 187), ("OemComma", 188), ("OemMinus", 189), ("OemPeriod", 190), ("OemQuestion", 191), ("Oem2", 191), ("Oem3", 192), ("OemTilde", 192), ("OemOpenBrackets", 219), ("Oem4", 219), ("Oem5", 220), ("OemPipe", 220),
    ("Oem6", 221), ("OemCloseBrackets", 221), ("OemQuotes", 222), ("Oem7", 222), ("Oem8", 223), ("OemBackslash", 226), ("Oem102", 226),
];

const MODIFIERS: [(&str, u32); 4] = [("Control", 2), ("Alt", 1), ("Shift", 4), ("Windows", 8)];

fn code(name: &str) -> Option<u32> {
    let b = name.as_bytes();
    if b.len() == 1 && b[0].is_ascii_uppercase() { return Some(b[0] as u32); }
    if let Some(n) = name.strip_prefix("NumPad").and_then(|n| n.parse::<u32>().ok()).filter(|n| *n < 10) { return Some(96 + n); }
    if let Some(n) = name.strip_prefix('D').and_then(|n| n.parse::<u32>().ok()).filter(|n| *n < 10) { return Some(48 + n); }
    if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=24).contains(n)) { return Some(111 + n); }
    CODES.iter().find(|k| k.0 == name).map(|k| k.1)
}

fn name(code: u32) -> Option<String> {
    Some(match code { 48..=57 => format!("D{}", code - 48), 65..=90 => (code as u8 as char).to_string(), 96..=105 => format!("NumPad{}", code - 96), 112..=135 => format!("F{}", code - 111), _ => CODES.iter().find(|k| k.1 == code)?.0.into() })
}

pub fn is_modifier(code: u32) -> bool { matches!(code, 0 | 16..=18 | 91 | 92 | 160..=165 | 229) }

fn fits(modifiers: u32, code: u32) -> bool { !is_modifier(code) && code != 27 && (modifiers & !4 != 0 || matches!(code, 112..=135 | 96..=111 | 19 | 145 | 45)) }

fn read(text: &str) -> Option<(u32, u32)> {
    let mut parts: Vec<&str> = text.split('+').collect();
    let key = code(parts.pop()?)?;
    let mut held = 0;
    for part in parts { held |= MODIFIERS.iter().find(|m| m.0 == part)?.1; }
    fits(held, key).then_some((held, key))
}

pub fn write(modifiers: u32, key: u32) -> String {
    let Some(last) = name(key).filter(|_| fits(modifiers, key)) else { return String::new() };
    MODIFIERS.iter().filter(|m| modifiers & m.1 != 0).map(|m| m.0.to_string()).chain([last]).collect::<Vec<_>>().join("+")
}

pub fn label(text: &str, say: &Say) -> String {
    let Some((held, key)) = read(text) else { return String::new() };
    let mut words: Vec<String> = [(2, "Ctrl"), (1, "Alt"), (4, say.it("Maj")), (8, "Win")].iter().filter(|m| held & m.0 != 0).map(|m| m.1.to_string()).collect();
    words.push(match key {
        112..=135 | 19 => name(key).unwrap_or_default(),
        96..=105 => format!("Num {}", key - 96),
        106 => "Num *".into(), 107 => "Num +".into(), 109 => "Num -".into(), 110 => "Num .".into(), 111 => "Num /".into(),
        _ => unsafe {
            let place = MapVirtualKeyW(key, MAPVK_VK_TO_VSC);
            let mut text = [0u16; 64];
            let length = if place == 0 { 0 } else { GetKeyNameTextW((place << 16 | if matches!(key, 33..=40 | 45 | 46) { 1 << 24 } else { 0 }) as i32, &mut text) };
            if length > 0 { String::from_utf16_lossy(&text[..length as usize]) } else { name(key).unwrap_or_default() }
        },
    });
    words.join(" + ")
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

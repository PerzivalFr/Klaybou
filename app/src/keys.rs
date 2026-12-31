pub use crate::grip::{copy, held_now, Keys};
use crate::say::Say;

pub const NAMES: [&str; 5] = ["close", "list", "no", "talk", "yes"];
pub fn setting(name: &str) -> &'static str { match name { "close" => "key-close", "list" => "key-list", "no" => "key-no", "talk" => "key-talk", _ => "key-yes" } }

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

pub fn read(text: &str) -> Option<(u32, u32)> {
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
        _ => crate::grip::key_name(key).unwrap_or_else(|| name(key).unwrap_or_default()),
    });
    words.join(" + ")
}

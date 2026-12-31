use crate::settings::folder;
use std::io::Write;

pub fn log(line: &str) {
    let file = folder().join("overlay.log");
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > 1 << 20) { let _ = std::fs::rename(&file, folder().join("overlay.old.log")); }
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    if let Ok(mut out) = std::fs::OpenOptions::new().create(true).append(true).open(file) { let _ = write!(out, "{:02}:{:02}:{:02} {line}\r\n", t.wHour, t.wMinute, t.wSecond); }
}

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Globalization::{GetDateFormatEx, GetUserDefaultLocaleName, ENUM_DATE_FORMATS_FLAGS};
use windows::Win32::System::Time::SystemTimeToTzSpecificLocalTime;

pub fn local(y: i32, m: u32, d: u32, hour: u32) -> Option<(i32, u32, u32, u32, u32)> {
    let utc = SYSTEMTIME { wYear: y as u16, wMonth: m as u16, wDay: d as u16, wHour: hour as u16, ..Default::default() };
    let mut local = SYSTEMTIME::default();
    unsafe { SystemTimeToTzSpecificLocalTime(None, &utc, &mut local) }.ok()?;
    Some((local.wYear as i32, local.wMonth as u32, local.wDay as u32, local.wHour as u32, local.wMinute as u32))
}

fn culture(tongue: &str) -> &str { match tongue { "en" => "en-US", "pt" => "pt-BR", "zh" => "zh-CN", t => t } }

pub fn written(y: i32, m: u32, d: u32, pattern: &str, tongue: &str) -> String {
    let date = SYSTEMTIME { wYear: y as u16, wMonth: m as u16, wDay: d as u16, ..Default::default() };
    let mut text = [0u16; 128];
    let wrote = unsafe { GetDateFormatEx(&HSTRING::from(culture(tongue)), ENUM_DATE_FORMATS_FLAGS(0), Some(&date), &HSTRING::from(pattern), Some(&mut text), PCWSTR::null()) };
    String::from_utf16_lossy(&text[..(wrote.max(1) - 1) as usize])
}

pub fn language() -> String {
    let mut name = [0u16; 85];
    let length = unsafe { GetUserDefaultLocaleName(&mut name) };
    String::from_utf16_lossy(&name[..(length.max(1) - 1) as usize])
}

#[cfg(test)]
#[path = "../unix/calendar.rs"]
mod calendar;

use std::cell::RefCell;
use std::collections::HashMap;
use windows::core::{PCWSTR, HSTRING};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Globalization::{GetDateFormatEx, ENUM_DATE_FORMATS_FLAGS};
use windows::Win32::System::Time::SystemTimeToTzSpecificLocalTime;

pub type Day = i32;

const EPOCH: i64 = 18262;

pub fn civil(day: Day) -> (i32, u32, u32) {
    let z = day as i64 + EPOCH + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((yoe + era * 400 + (m <= 2) as i64) as i32, m as u32, (doy - (153 * mp + 2) / 5 + 1) as u32)
}

pub fn day_of(y: i32, m: u32, d: u32) -> Day {
    let y = y as i64 - (m <= 2) as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m as i64 - 3 } else { m as i64 + 9 }) + 2) / 5 + d as i64 - 1;
    (era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 - EPOCH) as Day
}

thread_local! { static SHIFTS: RefCell<HashMap<i64, i64>> = RefCell::new(HashMap::new()); }

fn shift(seconds: f64) -> i64 {
    let hour = (seconds / 3600.0).floor() as i64;
    SHIFTS.with(|s| *s.borrow_mut().entry(hour).or_insert_with(|| {
        let day = hour.div_euclid(24);
        let (y, m, d) = civil((day - EPOCH) as Day);
        let utc = SYSTEMTIME { wYear: y as u16, wMonth: m as u16, wDay: d as u16, wHour: hour.rem_euclid(24) as u16, ..Default::default() };
        let mut local = SYSTEMTIME::default();
        if unsafe { SystemTimeToTzSpecificLocalTime(None, &utc, &mut local) }.is_err() { return 0; }
        let there = (day_of(local.wYear as i32, local.wMonth as u32, local.wDay as u32) as i64 + EPOCH) * 86400 + local.wHour as i64 * 3600 + local.wMinute as i64 * 60;
        there - hour * 3600
    }))
}

pub fn local_day(seconds: f64) -> Day { ((seconds + shift(seconds) as f64) / 86400.0).floor() as Day - EPOCH as Day }

pub fn today() -> Day { local_day(crate::sessions::now()) }

pub fn start_of(day: Day) -> f64 {
    let naive = (day as i64 + EPOCH) as f64 * 86400.0;
    naive - shift(naive - shift(naive) as f64) as f64
}

pub fn moment(stamp: &str) -> Option<f64> {
    let b = stamp.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[10] != b'T' { return None; }
    let n = |a: usize, z: usize| stamp.get(a..z)?.parse::<u32>().ok();
    let day = day_of(n(0, 4)? as i32, n(5, 7)?, n(8, 10)?);
    let part = stamp.get(19..).map(|s| s.trim_end_matches('Z')).filter(|s| s.starts_with('.')).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
    Some((day as i64 + EPOCH) as f64 * 86400.0 + n(11, 13)? as f64 * 3600.0 + n(14, 16)? as f64 * 60.0 + n(17, 19)? as f64 + part)
}

fn culture(tongue: &str) -> &str { match tongue { "en" => "en-US", "pt" => "pt-BR", "zh" => "zh-CN", t => t } }

pub fn format(day: Day, pattern: &str, tongue: &str) -> String {
    let (y, m, d) = civil(day);
    let date = SYSTEMTIME { wYear: y as u16, wMonth: m as u16, wDay: d as u16, ..Default::default() };
    let mut text = [0u16; 128];
    let wrote = unsafe { GetDateFormatEx(&HSTRING::from(culture(tongue)), ENUM_DATE_FORMATS_FLAGS(0), Some(&date), &HSTRING::from(pattern), Some(&mut text), PCWSTR::null()) };
    String::from_utf16_lossy(&text[..(wrote.max(1) - 1) as usize])
}

pub fn clock(seconds: f64, tongue: &str) -> String {
    let minutes = ((seconds + shift(seconds) as f64) / 60.0).floor() as i64;
    let (h, m) = (minutes.div_euclid(60).rem_euclid(24), minutes.rem_euclid(60));
    match tongue {
        "fr" if m == 0 => format!("{h} h"),
        "fr" => format!("{h} h {m:02}"),
        "en" => format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" }),
        _ => format!("{h:02}:{m:02}"),
    }
}

pub fn month_name(day: Day, tongue: &str) -> String {
    format(day, match tongue { "ja" | "zh" => "yyyy年M月", "ko" => "yyyy년 M월", "es" | "pt" => "MMMM 'de' yyyy", _ => "MMMM yyyy" }, tongue)
}

pub fn day_name(day: Day, year: bool, tongue: &str) -> String {
    let short = match tongue { "en" => "MMMM d", "de" => "d. MMMM", "es" | "pt" => "d 'de' MMMM", "ja" | "zh" => "M月d日", "ko" => "M월 d일", _ => "d MMMM" };
    let pattern = if !year { short.to_string() } else { match tongue { "en" => format!("{short}, yyyy"), "es" | "pt" => format!("{short} 'de' yyyy"), "ja" | "zh" => format!("yyyy年{short}"), "ko" => format!("yyyy년 {short}"), _ => format!("{short} yyyy") } };
    let text = format(day, &pattern, tongue);
    if tongue == "fr" && civil(day).2 == 1 { format!("1er{}", &text[1..]) } else { text }
}

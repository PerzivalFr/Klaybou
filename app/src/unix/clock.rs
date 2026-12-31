mod calendar;

pub use calendar::written;

pub fn local(y: i32, m: u32, d: u32, hour: u32) -> Option<(i32, u32, u32, u32, u32)> {
    unsafe {
        let mut utc: libc::tm = std::mem::zeroed();
        (utc.tm_year, utc.tm_mon, utc.tm_mday, utc.tm_hour) = (y - 1900, m as i32 - 1, d as i32, hour as i32);
        let moment = libc::timegm(&mut utc);
        let mut here: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&moment, &mut here).is_null() { return None; }
        Some((here.tm_year + 1900, here.tm_mon as u32 + 1, here.tm_mday as u32, here.tm_hour as u32, here.tm_min as u32))
    }
}

#[cfg(target_os = "macos")]
fn chosen() -> Option<String> { objc2_foundation::NSLocale::preferredLanguages().firstObject().map(|l| l.to_string()) }

#[cfg(not(target_os = "macos"))]
fn chosen() -> Option<String> { None }

pub fn language() -> String {
    chosen().or_else(|| ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty())).unwrap_or_default()
}

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub type Handle = isize;

pub fn handle(w: HWND) -> Handle { w.0 as Handle }

pub fn raw(h: Handle) -> HWND { HWND(h as *mut _) }

pub fn tested() -> bool { crate::option("--script").is_some() }

pub fn aside() -> bool { tested() || crate::option("--data").is_some() || crate::option("--home").is_some() }

pub fn browse(address: &str) {
    if tested() { return; }
    unsafe { ShellExecuteW(None, windows::core::w!("open"), &HSTRING::from(address), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL); }
}

fn folder(ask: unsafe fn(Option<&mut [u16]>) -> u32) -> PathBuf {
    let mut text = [0u16; 1024];
    let size = unsafe { ask(Some(&mut text)) } as usize;
    if size == 0 || size >= text.len() { return PathBuf::from(r"C:\Windows"); }
    PathBuf::from(String::from_utf16_lossy(&text[..size]))
}

pub fn windows_folder() -> PathBuf { folder(windows::Win32::System::SystemInformation::GetSystemWindowsDirectoryW) }

pub fn system() -> PathBuf { windows_folder().join("System32") }

pub fn reveal(file: &str) {
    if tested() { return; }
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new(windows_folder().join("explorer.exe")).raw_arg(format!("/select,\"{file}\"")).spawn();
}

pub fn pids(name: &str) -> HashSet<u32> { crate::programs::Programs::now().ids(name) }

pub fn program_of(pid: u32) -> Option<PathBuf> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut name = [0u16; 1024];
        let mut size = name.len() as u32;
        let found = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(name.as_mut_ptr()), &mut size);
        let _ = CloseHandle(process);
        found.ok().map(|_| PathBuf::from(String::from_utf16_lossy(&name[..size as usize])))
    }
}

pub fn front() -> Handle { unsafe { GetForegroundWindow().0 as Handle } }

pub fn owner(h: Handle) -> u32 { let mut pid = 0; unsafe { GetWindowThreadProcessId(raw(h), Some(&mut pid)); } pid }

pub fn exists(h: Handle) -> bool { h != 0 && unsafe { IsWindow(raw(h)).as_bool() } }
pub fn visible(h: Handle) -> bool { unsafe { IsWindowVisible(raw(h)).as_bool() } }
pub fn minimized(h: Handle) -> bool { unsafe { IsIconic(raw(h)).as_bool() } }
pub fn resizable(h: Handle) -> bool { unsafe { GetWindowLongW(raw(h), GWL_STYLE) & 0x40000 != 0 } }
pub fn topmost(h: Handle) -> bool { unsafe { GetWindowLongW(raw(h), GWL_EXSTYLE) & 8 != 0 } }

pub fn title(h: Handle) -> String {
    let mut text = [0u16; 512];
    let length = unsafe { GetWindowTextW(raw(h), &mut text) };
    String::from_utf16_lossy(&text[..length.max(0) as usize])
}

pub fn class(h: Handle) -> String {
    let mut text = [0u16; 64];
    let length = unsafe { GetClassNameW(raw(h), &mut text) };
    String::from_utf16_lossy(&text[..length.max(0) as usize])
}

pub fn rect(h: Handle) -> Option<RECT> { let mut r = RECT::default(); unsafe { GetWindowRect(raw(h), &mut r).ok()?; } Some(r) }

unsafe extern "system" fn note(h: HWND, all: LPARAM) -> BOOL { (*(all.0 as *mut Vec<Handle>)).push(h.0 as Handle); TRUE }

pub fn windows() -> Vec<Handle> { let mut all: Vec<Handle> = Vec::new(); unsafe { let _ = EnumWindows(Some(note), LPARAM(&mut all as *mut _ as isize)); } all }

pub fn windows_of(pids: &HashSet<u32>, shown: bool) -> Vec<Handle> { if pids.is_empty() { return Vec::new(); } windows().into_iter().filter(|h| pids.contains(&owner(*h)) && visible(*h) == shown).collect() }

pub fn has_window(process: &str) -> bool { !windows_of(&pids(process), true).is_empty() }

pub fn activate(h: Handle) {
    unsafe {
        let _ = SetForegroundWindow(raw(h));
        if front() == h { return; }
        let _ = IsGUIThread(true);
        let (owner, own) = (GetWindowThreadProcessId(GetForegroundWindow(), None), GetCurrentThreadId());
        if !AttachThreadInput(own, owner, true).as_bool() { return; }
        let _ = SetForegroundWindow(raw(h));
        let _ = AttachThreadInput(own, owner, false);
    }
}

pub fn idle() -> u128 {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { if GetLastInputInfo(&mut last).as_bool() { windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(last.dwTime) as u128 } else { 0 } }
}

pub fn order(h: Handle, after: HWND) { unsafe { let _ = SetWindowPos(raw(h), after, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE); } }
pub fn move_to(h: Handle, after: HWND, x: i32, y: i32) { unsafe { let _ = SetWindowPos(raw(h), after, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE); } }
pub fn show(h: Handle, how: SHOW_WINDOW_CMD) { unsafe { let _ = ShowWindow(raw(h), how); } }

pub fn click(h: Handle, x: i32, y: i32) {
    unsafe {
        let mut p = POINT { x, y };
        let _ = ScreenToClient(raw(h), &mut p);
        let at = LPARAM((p.y << 16 | p.x & 0xFFFF) as isize);
        let _ = PostMessageW(raw(h), WM_MOUSEMOVE, WPARAM(0), at);
        std::thread::sleep(Duration::from_millis(30));
        let _ = PostMessageW(raw(h), WM_LBUTTONDOWN, WPARAM(1), at);
        std::thread::sleep(Duration::from_millis(40));
        let _ = PostMessageW(raw(h), WM_LBUTTONUP, WPARAM(0), at);
    }
}

pub fn let_focus(h: Handle, allowed: bool) {
    unsafe {
        let style = GetWindowLongW(raw(h), GWL_EXSTYLE);
        SetWindowLongW(raw(h), GWL_EXSTYLE, if allowed { style & !(WS_EX_NOACTIVATE.0 as i32) } else { style | WS_EX_NOACTIVATE.0 as i32 });
    }
}

unsafe extern "system" fn add(_: HMONITOR, _: HDC, bounds: *mut RECT, all: LPARAM) -> BOOL { (*(all.0 as *mut Vec<RECT>)).push(*bounds); TRUE }

pub fn screens() -> Vec<RECT> { let mut all: Vec<RECT> = Vec::new(); unsafe { let _ = EnumDisplayMonitors(None, None, Some(add), LPARAM(&mut all as *mut _ as isize)); } all }

fn overlap(a: &RECT, b: &RECT) -> i64 {
    let (w, h) = ((a.right.min(b.right) - a.left.max(b.left)) as i64, (a.bottom.min(b.bottom) - a.top.max(b.top)) as i64);
    if w > 0 && h > 0 { w * h } else { 0 }
}

pub fn hideout(screens: &[RECT], w: i32, h: i32) -> (i32, i32) {
    const PEEK: i32 = 2;
    let corners = screens.iter().flat_map(|s| [(s.right - PEEK, s.bottom - PEEK), (s.left + PEEK - w, s.bottom - PEEK), (s.right - PEEK, s.top + PEEK - h), (s.left + PEEK - w, s.top + PEEK - h)]);
    corners.min_by_key(|c| screens.iter().map(|s| overlap(s, &RECT { left: c.0, top: c.1, right: c.0 + w, bottom: c.1 + h })).sum::<i64>()).unwrap_or((0, 0))
}

pub fn on_screen(screens: &[RECT], r: &RECT) -> bool { screens.iter().any(|s| s.right.min(r.right) - s.left.max(r.left) >= 60 && s.bottom.min(r.bottom) - s.top.max(r.top) >= 60) }

#[derive(Clone, Copy)]
pub struct Parked { window: Handle, above: Handle, minimized: bool, original: RECT }

static CURRENT: Mutex<Option<Parked>> = Mutex::new(None);
static LAST_SEEN: Mutex<Option<HashMap<Handle, RECT>>> = Mutex::new(None);

fn home(window: Handle, lost: &RECT) -> RECT {
    let (w, h) = (lost.right - lost.left, lost.bottom - lost.top);
    let seen = LAST_SEEN.lock().unwrap().as_ref().and_then(|l| l.get(&window).copied());
    let (left, top) = seen.map(|r| (r.left, r.top)).unwrap_or_else(|| unsafe { (((GetSystemMetrics(SM_CXSCREEN) - w) / 2).max(0), ((GetSystemMetrics(SM_CYSCREEN) - h) / 2).max(0)) });
    RECT { left, top, right: left + w, bottom: top + h }
}

impl Parked {
    pub fn park(window: Handle) -> Option<Parked> {
        if front() == window { return None; }
        let minimized = minimized(window);
        let above = unsafe { GetWindow(raw(window), GW_HWNDPREV).map(|h| h.0 as Handle).unwrap_or(0) };
        if minimized { order(window, HWND_BOTTOM); show(window, SW_SHOWNOACTIVATE); }
        let mut original = rect(window)?;
        let screens = screens();
        if on_screen(&screens, &original) { LAST_SEEN.lock().unwrap().get_or_insert_default().insert(window, original); } else { original = home(window, &original); }
        let (x, y) = hideout(&screens, original.right - original.left, original.bottom - original.top);
        let parked = Parked { window, above, minimized, original };
        *CURRENT.lock().unwrap() = Some(parked);
        move_to(window, HWND_TOPMOST, x, y);
        Some(parked)
    }

    pub fn in_front(&self) -> bool { front() == self.window }

    pub fn place(&self) -> String { rect(self.window).map(|r| format!("{},{} {}x{}", r.left, r.top, r.right - r.left, r.bottom - r.top)).unwrap_or_default() }

    pub fn restore(self, keep_in_front: bool) {
        if !CURRENT.lock().unwrap().take_if(|c| c.window == self.window).is_some_and(|c| c.window == self.window) { return; }
        let ahead = keep_in_front && self.in_front();
        let reduced = minimized(self.window);
        if reduced { show(self.window, SW_SHOWNOACTIVATE); }
        move_to(self.window, HWND_NOTOPMOST, self.original.left, self.original.top);
        if ahead && !reduced { return; }
        order(self.window, if exists(self.above) { raw(self.above) } else { HWND_BOTTOM });
        if self.minimized || reduced { show(self.window, SW_SHOWMINNOACTIVE); }
    }
}

pub fn restore_any() { let held = CURRENT.try_lock().ok().and_then(|c| *c); if let Some(p) = held { p.restore(true); } }

pub fn rescue(window: Handle) {
    if window == 0 || CURRENT.lock().unwrap().is_some() || minimized(window) { return; }
    let Some(r) = rect(window) else { return };
    if on_screen(&screens(), &r) { LAST_SEEN.lock().unwrap().get_or_insert_default().insert(window, r); } else { let back = home(window, &r); move_to(window, HWND_NOTOPMOST, back.left, back.top); }
}

#[cfg(test)]
mod tests {
    #[test]
    fn starts_windows_programs_by_their_full_path() {
        assert!(super::windows_folder().is_absolute() && super::windows_folder().join("explorer.exe").is_file());
        assert!(super::system().join("cmd.exe").is_file() && super::system().join("ping.exe").is_file());
        let bare = ["Command::new", "(\""].concat();
        for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/windows")).unwrap().flatten() {
            assert!(!std::fs::read_to_string(file.path()).unwrap().contains(&bare), "{:?}", file.path());
        }
    }
}

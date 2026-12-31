use std::cell::RefCell;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::Instant;
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{GetDC, GetDeviceCaps, ReleaseDC, VREFRESH};
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub use crate::gfx::{Result, Window};
pub use windows::Win32::UI::WindowsAndMessaging::{WM_CHAR, WM_CLOSE, WM_DISPLAYCHANGE, WM_HOTKEY, WM_INPUT, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONUP, WM_SETTINGCHANGE};

pub struct Event(pub Window, pub u32, pub usize, pub isize);

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Overlay, Ghost, Dialog }

#[derive(Clone, Copy, PartialEq)]
pub enum Cursor { Arrow, Hand, Across, Down, Falling, Rising }

pub trait Quiet { fn quiet(&mut self) -> &mut Self; fn humble(&mut self) -> &mut Self; }

impl Quiet for Command {
    fn quiet(&mut self) -> &mut Command { self.creation_flags(0x0800_0000) }
    fn humble(&mut self) -> &mut Command { self.creation_flags(0x0800_4000) }
}

thread_local! { static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) }; }

fn tell(event: Event) { EVENTS.with(|e| e.borrow_mut().push(event)); }

extern "system" fn answer(window: HWND, message: u32, wide: WPARAM, long: LPARAM) -> LRESULT {
    unsafe {
        if matches!(message, WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_MOUSEWHEEL | 0x02A3 | WM_CHAR | WM_HOTKEY | crate::tray::CALLED | WM_KILLFOCUS | WM_CLOSE | WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_CAPTURECHANGED) {
            tell(Event(window, message, wide.0, long.0));
            if message == WM_CLOSE { return LRESULT(0); }
        }
        if message >= 0xC000 { tell(Event(window, message, 0, 0)); }
        if matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN) { let held = crate::grip::held_now(); tell(Event(window, WM_KEYDOWN, wide.0 | (held as usize) << 16, long.0)); if held & 1 > 0 { return LRESULT(0); } }
        if message == WM_INPUT { if let Some((key, down)) = crate::grip::heard(long) { tell(Event(window, message, key as usize, down as isize)); } }
        if message == WM_MOUSEACTIVATE && GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_NOACTIVATE.0 != 0 { return LRESULT(MA_NOACTIVATE as isize); }
        DefWindowProcW(window, message, wide, long)
    }
}

pub fn harden() { unsafe { let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS); } }

pub fn leave(code: u32) -> ! {
    unsafe { let _ = TerminateProcess(GetCurrentProcess(), code); }
    std::process::exit(code as i32)
}

pub fn start() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(answer), hInstance: GetModuleHandleW(None)?.into(), lpszClassName: w!("KlaybouRust"), hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
    }
    Ok(())
}

pub fn scale() -> f32 { unsafe { GetDpiForSystem() as f32 / 96.0 } }

pub fn create(kind: Kind, title: &str, size: (i32, i32), at: (i32, i32)) -> Result<Window> {
    let style = match kind { Kind::Dialog => WS_EX_APPWINDOW, Kind::Overlay => WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, Kind::Ghost => WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT };
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        CreateWindowExW(WS_EX_LAYERED | style, w!("KlaybouRust"), &HSTRING::from(title), WS_POPUP, at.0, at.1, size.0, size.1, None, None, instance, None)
    }
}

pub fn destroy(window: Window) { unsafe { let _ = DestroyWindow(window); } }

pub fn show(window: Window, on: bool) { unsafe { let _ = ShowWindow(window, if on { SW_SHOWNOACTIVATE } else { SW_HIDE }); } }

pub fn above(_window: Window, _parent: Window) {}

pub fn present(window: Window, focus: bool) { unsafe { let _ = ShowWindow(window, if focus { SW_SHOWNORMAL } else { SW_SHOWNOACTIVATE }); if focus { let _ = SetForegroundWindow(window); } } }

pub fn focus(window: Window) { unsafe { let _ = SetForegroundWindow(window); } }

pub fn keyboard(window: Window) { unsafe { let _ = SetFocus(window); } }

pub fn lift(window: Window) { unsafe { let _ = SetWindowPos(window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }

pub fn capture(window: Window) { unsafe { SetCapture(window); } }

pub fn release() { unsafe { let _ = ReleaseCapture(); } }

pub fn watch_leaving(window: Window) { unsafe { let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 }); } }

pub fn pointer() -> (i32, i32) { let mut at = POINT::default(); unsafe { let _ = GetCursorPos(&mut at); } (at.x, at.y) }

pub fn cursor(shape: Cursor) {
    let name = match shape { Cursor::Arrow => IDC_ARROW, Cursor::Hand => IDC_HAND, Cursor::Across => IDC_SIZEWE, Cursor::Down => IDC_SIZENS, Cursor::Falling => IDC_SIZENWSE, Cursor::Rising => IDC_SIZENESW };
    unsafe { SetCursor(LoadCursorW(None, name).unwrap_or_default()); }
}

pub fn work() -> (i32, i32, i32, i32) {
    let mut r = RECT::default();
    unsafe { let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    (r.left, r.top, r.right, r.bottom)
}

pub fn screen() -> (i32, i32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } }

pub fn refresh_rate() -> f64 {
    unsafe {
        let dc = GetDC(None);
        let rate = GetDeviceCaps(dc, VREFRESH);
        ReleaseDC(None, dc);
        (rate as f64).clamp(60.0, 142.0)
    }
}

pub fn gentle() { unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); } }

pub fn hush() { unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN); } }

pub fn bell() -> Result<usize> { unsafe { Ok(CreateEventW(None, false, false, None)?.0 as usize) } }

pub fn ring(bell: usize) { unsafe { let _ = SetEvent(HANDLE(bell as *mut _)); } }

pub struct Clock { bell: HANDLE, alarm: HANDLE }

impl Clock {
    pub fn new(bell: usize) -> Result<Clock> { Ok(Clock { bell: HANDLE(bell as *mut _), alarm: unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)? } }) }

    pub fn wait(&self, until: Instant) {
        let wait = -((until.saturating_duration_since(Instant::now()).as_nanos() as i64 / 100).max(1));
        unsafe {
            let _ = SetWaitableTimer(self.alarm, &wait, 0, None, None, false);
            MsgWaitForMultipleObjectsEx(Some(&[self.bell, self.alarm]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
}

pub fn pump() -> Option<Vec<Event>> {
    let mut message = MSG::default();
    unsafe {
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            if message.message == WM_QUIT { return None; }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Some(EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut())))
}

pub struct Gate(HANDLE);

impl Drop for Gate { fn drop(&mut self) { unsafe { let _ = ReleaseMutex(self.0); let _ = CloseHandle(self.0); } } }

pub fn alone() -> Option<Gate> {
    unsafe {
        let gate = CreateMutexW(None, true, w!("Klaybou")).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS { let _ = CloseHandle(gate); return None; }
        Some(Gate(gate))
    }
}

pub fn press(key: u16) {
    for flags in [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP] {
        let key = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(key), dwFlags: flags, ..Default::default() } } };
        unsafe { SendInput(&[key], size_of::<INPUT>() as i32); }
    }
}

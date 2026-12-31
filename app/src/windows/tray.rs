use crate::say::Say;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, POINT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const CALLED: u32 = WM_APP + 1;

pub struct Tray { data: NOTIFYICONDATAW, pub reborn: u32 }

impl Tray {
    pub fn new(window: HWND, name: &str) -> Tray {
        unsafe {
            let module: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let side = GetSystemMetrics(SM_CXSMICON);
            let icon = LoadImageW(module, PCWSTR(1 as *const u16), IMAGE_ICON, side, side, LR_DEFAULTCOLOR).map(|h| HICON(h.0)).unwrap_or_default();
            let mut tray = Tray { data: NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: CALLED, hIcon: icon, ..Default::default() }, reborn: RegisterWindowMessageW(w!("TaskbarCreated")) };
            tray.name(name);
            tray.show();
            tray
        }
    }

    fn name(&mut self, name: &str) { self.data.szTip = [0; 128]; for (to, unit) in self.data.szTip.iter_mut().zip(name.encode_utf16().take(127)) { *to = unit; } }

    pub fn show(&self) { unsafe { let _ = Shell_NotifyIconW(NIM_ADD, &self.data); } }

    pub fn rename(&mut self, name: &str) { self.name(name); unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &self.data); } }

    pub fn menu(&self, say: &Say, quiet: bool) -> usize {
        let items = ["Paramètres", "Voir mes tokens", "Que lui demander ?", "Lancer la démo", if quiet { "Réactiver les alertes" } else { "Couper les alertes" }, "", "Désinstaller…", "Quitter"];
        unsafe {
            let Ok(menu) = CreatePopupMenu() else { return 0 };
            for (i, item) in items.iter().enumerate() { let _ = if item.is_empty() { AppendMenuW(menu, MF_SEPARATOR, 0, None) } else { AppendMenuW(menu, MF_STRING, i + 1, &HSTRING::from(say.it(item))) }; }
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            let _ = SetForegroundWindow(self.data.hWnd);
            let chosen = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, at.x, at.y, 0, self.data.hWnd, None);
            let _ = PostMessageW(self.data.hWnd, WM_NULL, None, None);
            let _ = DestroyMenu(menu);
            chosen.0 as usize
        }
    }
}

impl Drop for Tray { fn drop(&mut self) { unsafe { let _ = Shell_NotifyIconW(NIM_DELETE, &self.data); } } }

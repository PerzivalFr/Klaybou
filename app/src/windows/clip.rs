use crate::ui::Picture;
use std::path::{Path, PathBuf};
use windows::core::PCWSTR;
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;

pub fn pictures() -> Option<PathBuf> {
    use windows::Win32::UI::Shell::{FOLDERID_Pictures, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    unsafe { let p = SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None).ok()?; let text = p.to_string().ok()?; windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _)); Some(PathBuf::from(text)) }
}

pub fn trash(place: &Path) -> bool {
    use windows::Win32::UI::Shell::{SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW};
    let name: Vec<u16> = place.to_string_lossy().encode_utf16().chain([0, 0]).collect();
    let mut order = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(name.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut order) == 0 }
}

pub fn pasted(most: usize) -> String {
    unsafe {
        let mut text = String::new();
        if OpenClipboard(None).is_err() { return text; }
        if let Ok(data) = GetClipboardData(13) {
            let block = HGLOBAL(data.0);
            let at = GlobalLock(block) as *const u16;
            if !at.is_null() {
                let length = (0..GlobalSize(block) / 2).take_while(|i| *at.add(*i) != 0).count().min(most);
                text = String::from_utf16_lossy(std::slice::from_raw_parts(at, length)).replace("\r\n", " ").replace(['\r', '\n', '\t'], " ");
                let _ = GlobalUnlock(block);
            }
        }
        let _ = CloseClipboard();
        text
    }
}

fn clip(parts: &[(u32, Vec<u8>)]) -> bool {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::*;
    unsafe {
        if OpenClipboard(None).is_err() { return false; }
        let _ = EmptyClipboard();
        let mut all = true;
        for (kind, bytes) in parts {
            let Ok(block) = GlobalAlloc(GMEM_MOVEABLE, bytes.len()) else { all = false; continue };
            let to = GlobalLock(block) as *mut u8;
            if to.is_null() { all = false; continue; }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), to, bytes.len());
            let _ = GlobalUnlock(block);
            all &= SetClipboardData(*kind, HANDLE(block.0)).is_ok();
        }
        let _ = CloseClipboard();
        all
    }
}

pub fn copy_picture(picture: &Picture, png: Vec<u8>) -> bool {
    let mut dib = Vec::with_capacity(40 + picture.pixels.len());
    dib.extend(40u32.to_le_bytes());
    dib.extend((picture.w as i32).to_le_bytes());
    dib.extend((picture.h as i32).to_le_bytes());
    dib.extend([1, 0, 32, 0]);
    dib.extend([0u8; 24]);
    for row in picture.pixels.chunks_exact(picture.w as usize * 4).rev() { dib.extend(row); }
    let kind = unsafe { windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::w!("PNG")) };
    clip(&[(8, dib), (kind, png)])
}

pub fn copy_file(file: &std::path::Path) -> bool {
    let mut drop = vec![0u8; 20];
    drop[0] = 20;
    drop[16] = 1;
    for unit in file.display().to_string().encode_utf16().chain([0, 0]) { drop.extend(unit.to_le_bytes()); }
    clip(&[(15, drop)])
}

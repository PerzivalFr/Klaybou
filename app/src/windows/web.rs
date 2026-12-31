use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

struct Open(*mut core::ffi::c_void);

impl Drop for Open { fn drop(&mut self) { if !self.0.is_null() { unsafe { let _ = WinHttpCloseHandle(self.0); } } } }

fn split(address: &str) -> Option<(bool, &str, u16, &str)> {
    let (safe, rest) = match address.strip_prefix("https://") { Some(rest) => (true, rest), None => (false, address.strip_prefix("http://")?) };
    let cut = rest.find('/')?;
    let (host, path) = rest.split_at(cut);
    let (host, port) = host.split_once(':').map_or((host, Some(if safe { 443 } else { 80 })), |(h, p)| (h, p.parse().ok()));
    (safe || host == "127.0.0.1" && crate::win::tested()).then_some((safe, host, port?, path))
}

pub fn get(address: &str, most: usize, mut step: impl FnMut(usize) -> bool) -> Option<Vec<u8>> {
    let (safe, host, port, path) = split(address)?;
    unsafe {
        let session = Open(WinHttpOpen(w!("Klaybou"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0));
        WinHttpSetTimeouts(session.0, 8000, 8000, 8000, 8000).ok()?;
        let line = Open(WinHttpConnect(session.0, &HSTRING::from(host), port, 0));
        let request = Open(WinHttpOpenRequest(line.0, w!("GET"), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if safe { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }));
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut code as *mut u32 as *mut _), &mut size, std::ptr::null_mut()).ok()?;
        if code != 200 { return None; }
        let mut body = Vec::new();
        let mut part = vec![0u8; 1 << 16];
        loop {
            let mut got = 0;
            WinHttpReadData(request.0, part.as_mut_ptr() as *mut _, part.len() as u32, &mut got).ok()?;
            if got == 0 { return Some(body); }
            body.extend_from_slice(&part[..got as usize]);
            if body.len() > most || !step(body.len()) { return None; }
        }
    }
}

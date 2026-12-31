use std::collections::HashMap;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::*;

pub struct Programs(HashMap<u32, String>);

impl Programs {
    pub fn now() -> Programs {
        let mut found = HashMap::new();
        unsafe {
            if let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
                let mut more = Process32FirstW(list, &mut entry).is_ok();
                while more {
                    let end = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
                    let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
                    found.insert(entry.th32ProcessID, name.strip_suffix(".exe").map(Into::into).unwrap_or(name));
                    more = Process32NextW(list, &mut entry).is_ok();
                }
                let _ = CloseHandle(list);
            }
        }
        Programs(found)
    }

    pub fn ids(&self, name: &str) -> std::collections::HashSet<u32> { self.0.iter().filter(|p| p.1.eq_ignore_ascii_case(name)).map(|p| *p.0).collect() }

    pub fn all(&self) -> impl Iterator<Item = (u32, &str)> { self.0.iter().map(|p| (*p.0, p.1.as_str())) }

    pub fn runs(&self, name: &str) -> bool { self.0.values().any(|n| n == name) }

    pub fn name(&self, id: u32) -> &str { self.0.get(&id).map(String::as_str).unwrap_or("") }
}

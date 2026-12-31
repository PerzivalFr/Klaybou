use std::collections::{HashMap, HashSet};
use std::path::{Component, PathBuf};

pub struct Programs(HashMap<u32, String>);

fn plain(name: &str, place: impl FnOnce() -> Option<PathBuf>) -> String {
    let numbered = |n: &str| n.starts_with(|c: char| c.is_ascii_digit());
    if !numbered(name) { return name.to_lowercase(); }
    let folder = place().and_then(|p| p.components().rev().filter_map(|c| match c { Component::Normal(n) => n.to_str().map(String::from), _ => None }).find(|n| !numbered(n) && n != "versions"));
    folder.unwrap_or_else(|| name.into()).to_lowercase()
}

#[cfg(target_os = "linux")]
fn read() -> HashMap<u32, String> {
    let one = |folder: PathBuf| {
        let id = folder.file_name()?.to_str()?.parse().ok()?;
        let mut name = std::fs::read_to_string(folder.join("comm")).ok()?.trim_end().to_string();
        if name.len() == 15 {
            let line = std::fs::read(folder.join("cmdline")).unwrap_or_default();
            let first = String::from_utf8_lossy(line.split(|b| *b == 0).next().unwrap_or_default()).into_owned();
            if let Some(whole) = std::path::Path::new(&first).file_name().and_then(|n| n.to_str()).filter(|n| n.starts_with(&name)) { name = whole.into(); }
        }
        Some((id, plain(&name, || std::fs::read_link(folder.join("exe")).ok())))
    };
    std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|f| one(f.path())).collect()
}

#[cfg(target_os = "macos")]
fn read() -> HashMap<u32, String> {
    let told = |ask: unsafe extern "C" fn(i32, *mut libc::c_void, u32) -> i32, id: i32| {
        let mut text = [0u8; 4096];
        let size = unsafe { ask(id, text.as_mut_ptr().cast(), text.len() as u32) };
        (size > 0).then(|| String::from_utf8_lossy(&text[..(size as usize).min(text.len())]).trim_end_matches('\0').to_string())
    };
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) }.max(0) as usize;
    let mut ids = vec![0i32; count + 64];
    let found = unsafe { libc::proc_listallpids(ids.as_mut_ptr().cast(), (ids.len() * size_of::<i32>()) as i32) }.max(0) as usize;
    ids.truncate(found);
    ids.into_iter().filter(|id| *id > 0).filter_map(|id| Some((id as u32, plain(&told(libc::proc_name, id)?, || told(libc::proc_pidpath, id).map(PathBuf::from))))).collect()
}

impl Programs {
    pub fn now() -> Programs { Programs(read()) }
    pub fn ids(&self, name: &str) -> HashSet<u32> { self.all().filter(|p| p.1.eq_ignore_ascii_case(name)).map(|p| p.0).collect() }
    pub fn all(&self) -> impl Iterator<Item = (u32, &str)> { self.0.iter().map(|p| (*p.0, p.1.as_str())) }
    pub fn runs(&self, name: &str) -> bool { self.0.values().any(|n| n == name) }
    pub fn name(&self, id: u32) -> &str { self.0.get(&id).map(String::as_str).unwrap_or("") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_a_numbered_program_after_its_folder() {
        let place = |p: &'static str| move || Some(PathBuf::from(p));
        assert_eq!(plain("2.1.50", place("/home/a/.local/share/claude/versions/2.1.50")), "claude");
        assert_eq!(plain("Claude", place("/x/y")), "claude");
        assert_eq!(plain("7z", || None), "7z");
    }

    #[test]
    fn sees_itself() { assert!(Programs::now().name(std::process::id()).contains("klaybou")); }
}

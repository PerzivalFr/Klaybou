use crate::sessions::{read_shared, text};
use crate::settings::folder;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

const NEEDED: [&str; 6] = ["work", "wave", "raise", "talk", "happy", "sleep"];
const CLIPS: [&str; 17] = ["work", "wave", "raise", "talk", "happy", "sleep", "wake", "dance", "play", "climb", "walk", "flat-walk", "flat-work", "flat-wave", "flat-talk", "flat-happy", "flat-sleep"];
pub const HEAVIEST: u64 = 80 << 20;
const MISWRITTEN: &str = "Son fichier extension.json est mal écrit.";

#[derive(Clone, PartialEq, Debug)]
pub struct Accessory { pub id: String, pub place: String, names: BTreeMap<String, String> }

impl Accessory { pub fn title(&self, tongue: &str) -> String { named(&self.names, tongue, &self.id) } }

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Extension {
    pub id: String,
    pub folder: PathBuf,
    pub problem: Option<(&'static str, String)>,
    pub author: String,
    pub tinted: bool,
    pub weight: u64,
    pub decor: bool,
    pub version: String,
    names: BTreeMap<String, String>,
    pub accessories: Vec<Accessory>,
    pub outfits: Vec<(BTreeMap<String, String>, Vec<String>)>,
    pub coats: Vec<Accessory>,
}

pub fn named(names: &BTreeMap<String, String>, tongue: &str, fallback: &str) -> String { names.get(tongue).or_else(|| names.get("en")).or_else(|| names.values().next()).cloned().unwrap_or_else(|| fallback.into()) }

pub fn tidy(source: &str) -> String { source.chars().filter(|c| !c.is_control() && !matches!(*c as u32, 0xAD | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFEFF)).collect::<String>().trim().chars().take(60).collect() }

pub fn texts(about: &Value, key: &str) -> BTreeMap<String, String> {
    let all: BTreeMap<String, String> = match about.get(key) {
        Some(Value::Object(map)) => map.iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), tidy(v)))).collect(),
        Some(Value::String(one)) => [("en".to_string(), tidy(one))].into(),
        _ => BTreeMap::new(),
    };
    all.into_iter().filter(|(_, v)| !v.is_empty()).collect()
}

pub fn simple(id: &str, least: usize, most: usize) -> bool { (least..=most).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') }

pub fn allowed(name: &str) -> bool {
    if name == "extension.json" { return true; }
    if let Some(stem) = name.strip_suffix(".png") {
        let parts: Vec<&str> = stem.split('.').collect();
        return parts.len() <= 2 && parts.iter().all(|p| simple(p, 1, 100));
    }
    name.strip_suffix(".md").or(name.strip_suffix(".txt")).is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
}

impl Extension {
    pub fn title(&self, tongue: &str) -> String { named(&self.names, tongue, &self.id) }

    pub fn load(folder: &Path) -> Extension {
        let mut e = Extension { id: folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), folder: folder.into(), ..Default::default() };
        e.problem = e.read().err();
        e
    }

    fn read(&mut self) -> Result<(), (&'static str, String)> {
        let no = |reason: &'static str| (reason, String::new());
        let unreadable = |_| no("Ses fichiers ne se lisent pas.");
        if !simple(&self.id, 2, 40) { return Err(no("Son dossier doit avoir un nom simple, en minuscules.")); }
        let link = |p: &Path| std::fs::symlink_metadata(p).map(|m| m.file_type().is_symlink()).unwrap_or(true);
        if link(&self.folder) { return Err(no("Elle contient un raccourci vers un autre dossier.")); }
        let mut files = HashSet::new();
        let mut heavy = 0;
        for entry in std::fs::read_dir(&self.folder).map_err(unreadable)? {
            let entry = entry.map_err(unreadable)?;
            if link(&entry.path()) { return Err(no("Elle contient un raccourci vers un autre dossier.")); }
            let name = entry.file_name().to_string_lossy().into_owned();
            let about = entry.metadata().map_err(unreadable)?;
            if about.is_dir() || !allowed(&name) { return Err(("Elle contient un fichier interdit : {0}", tidy(&name))); }
            heavy += about.len();
            self.weight = heavy;
            if about.len() > 6 << 20 || heavy > HEAVIEST { return Err(no("Elle est trop lourde.")); }
            files.insert(name);
        }
        if !files.contains("extension.json") { return Err(no("Il lui manque son fichier extension.json.")); }
        let about: Value = read_shared(&self.folder.join("extension.json"), 0).map_err(unreadable).and_then(|t| serde_json::from_str(&t).map_err(|_| no(MISWRITTEN)))?;
        self.decor = text(&about, "type") == "decor";
        if !self.decor && text(&about, "type") != "mascot" { return Err(no(MISWRITTEN)); }
        self.names = texts(&about, "name");
        self.author = tidy(text(&about, "author"));
        self.version = numbered(text(&about, "version"));
        if self.names.is_empty() { return Err(no("Il lui manque un nom.")); }
        for file in files.iter().filter(|f| f.ends_with(".png")) { if !measures(&self.folder.join(file), file) { return Err(("Une image n'a pas le bon format : {0}", file.clone())); } }
        let has = |clip: &str| files.contains(&format!("{clip}.png"));
        if self.decor { return if has("decor") { Ok(()) } else { Err(("Il lui manque des animations : {0}", "decor".into())) }; }
        let missing: Vec<&str> = NEEDED.into_iter().filter(|c| !has(c)).collect();
        if !missing.is_empty() { return Err(("Il lui manque des animations : {0}", missing.join(", "))); }
        self.tinted = CLIPS.iter().filter(|c| has(c)).all(|c| has(&format!("tint.{c}")));
        let list = |key: &str, most: usize| about.get(key).and_then(Value::as_array).map(|l| l.iter().filter(|v| v.is_object()).take(most).cloned().collect::<Vec<_>>()).unwrap_or_default();
        for (key, most) in [("coats", 20), ("accessories", 40)] {
            for one in list(key, most) {
                let id = text(&one, "id");
                if ["tint", "big", "tint-big"].contains(&id) || !simple(id, 2, 30) { return Err(no(MISWRITTEN)); }
                let found = has(&format!("{id}.wave"));
                let made = Accessory { id: id.into(), place: text(&one, "place").into(), names: texts(&one, "name") };
                if key == "coats" { if self.coats.is_empty() || found { self.coats.push(made); } } else if found { self.accessories.push(made); }
            }
        }
        for one in list("outfits", 40) {
            let wear: Vec<&str> = one.get("wear").and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let worn: Vec<String> = self.accessories.iter().filter(|a| wear.contains(&a.id.as_str())).map(|a| a.id.clone()).collect();
            let names = texts(&one, "name");
            if !worn.is_empty() && !names.is_empty() { self.outfits.push((names, worn)); }
        }
        Ok(())
    }

    pub fn toggle(&self, worn: &[String], id: &str) -> String {
        let place = self.accessories.iter().find(|a| a.id == id).map(|a| a.place.as_str()).unwrap_or("");
        let mut kept: Vec<&str> = self.accessories.iter().filter(|a| worn.contains(&a.id) && a.id != id && (a.place.is_empty() || a.place != place)).map(|a| a.id.as_str()).collect();
        if !worn.iter().any(|w| w == id) { kept.push(id); }
        kept.join(",")
    }
}

fn measures(path: &Path, name: &str) -> bool {
    use std::io::Read;
    let mut head = [0u8; 24];
    if std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_err() || head[0] != 0x89 || head[1] != b'P' { return false; }
    let number = |at: usize| u32::from_be_bytes(head[at..at + 4].try_into().unwrap());
    let (wide, tall) = (number(16), number(20));
    if name.starts_with("big.") || name.starts_with("tint-big.") || matches!(name, "decor.png" | "flat-decor.png") { return wide == 512 && tall == 512; }
    tall == 240 && wide % 240 == 0 && (240..=240 * 120).contains(&wide)
}

pub fn numbered(version: &str) -> String { if version.len() < 20 && version.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())) { version.into() } else { "0".into() } }

pub fn all() -> Vec<Extension> {
    crate::catalogue::mend();
    let mut folders: Vec<PathBuf> = std::fs::read_dir(folder().join("extensions")).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.is_dir()).collect();
    folders.sort_by_key(|f| f.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    folders.iter().map(|f| Extension::load(f)).collect()
}

pub fn megabytes(weight: u64) -> String { weight.div_ceil(1 << 20).max(1).to_string() }

pub fn remove(place: &Path) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW};
    let home = folder().join("extensions");
    let Ok(home) = std::path::absolute(home) else { return false };
    let Ok(place) = std::path::absolute(place) else { return false };
    if place.parent() != Some(home.as_path()) || !place.is_dir() { return false; }
    let name: Vec<u16> = place.to_string_lossy().encode_utf16().chain([0, 0]).collect();
    let mut order = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(name.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16, ..Default::default() };
    let done = unsafe { SHFileOperationW(&mut order) };
    done == 0 && !place.exists()
}

pub fn official(id: &str) -> Option<&'static str> { include_str!("../../art/certified.txt").lines().filter_map(|l| l.trim().split_once(' ')).find(|(known, _)| *known == id).map(|(_, print)| print) }

pub fn certified(e: &Extension) -> bool { e.problem.is_none() && official(&e.id).is_some_and(|known| print(&e.folder).as_deref() == Some(known)) }

pub fn seal(bytes: &[u8]) -> String {
    let mut sha = Sha::new();
    sha.add(bytes);
    sha.done()
}

fn print(folder: &Path) -> Option<String> {
    let mut files: Vec<(String, PathBuf)> = std::fs::read_dir(folder).ok()?.flatten().map(|f| (f.file_name().to_string_lossy().into_owned(), f.path())).collect();
    files.sort();
    let mut sha = Sha::new();
    for (name, path) in files {
        let mut bytes = std::fs::read(path).ok()?;
        if !name.ends_with(".png") { bytes.retain(|b| *b != 13); }
        sha.add(format!("{name}\n{}\n", bytes.len()).as_bytes());
        sha.add(&bytes);
    }
    Some(sha.done())
}

struct Sha { state: [u32; 8], held: Vec<u8>, length: u64 }

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Sha {
    fn new() -> Sha { Sha { state: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19], held: Vec::new(), length: 0 } }

    fn add(&mut self, bytes: &[u8]) {
        self.length += bytes.len() as u64;
        let mut rest = bytes;
        if !self.held.is_empty() {
            let take = (64 - self.held.len()).min(rest.len());
            self.held.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
            if self.held.len() < 64 { return; }
            let block = std::mem::take(&mut self.held);
            self.block(&block);
        }
        let blocks = rest.chunks_exact(64);
        self.held = blocks.remainder().to_vec();
        for b in blocks { self.block(b); }
    }

    fn block(&mut self, b: &[u8]) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()); }
        for i in 16..64 {
            let a = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ w[i - 15] >> 3;
            let c = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ w[i - 2] >> 10;
            w[i] = w[i - 16].wrapping_add(a).wrapping_add(w[i - 7]).wrapping_add(c);
        }
        let mut s = self.state;
        for i in 0..64 {
            let a = s[7].wrapping_add(s[4].rotate_right(6) ^ s[4].rotate_right(11) ^ s[4].rotate_right(25)).wrapping_add(s[4] & s[5] ^ !s[4] & s[6]).wrapping_add(K[i]).wrapping_add(w[i]);
            let c = (s[0].rotate_right(2) ^ s[0].rotate_right(13) ^ s[0].rotate_right(22)).wrapping_add(s[0] & s[1] ^ s[0] & s[2] ^ s[1] & s[2]);
            s = [a.wrapping_add(c), s[0], s[1], s[2], s[3].wrapping_add(a), s[4], s[5], s[6]];
        }
        for (t, v) in self.state.iter_mut().zip(s) { *t = t.wrapping_add(v); }
    }

    fn done(mut self) -> String {
        let bits = self.length * 8;
        let mut end = vec![0x80u8];
        while (self.held.len() + end.len()) % 64 != 56 { end.push(0); }
        end.extend_from_slice(&bits.to_be_bytes());
        self.add(&end);
        self.state.iter().map(|s| format!("{s:08x}")).collect()
    }
}

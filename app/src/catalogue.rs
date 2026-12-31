use crate::ext::{self, Extension};
use crate::sessions::text;
use crate::settings::folder;
use crate::ui::Picture;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

const PLACE: &str = "https://github.com/PerzivalFr/Klaybou/releases/download/extensions/";
const STOPPED: &str = "Le téléchargement s'est arrêté.";
const WRONG: &str = "Le fichier reçu n'est pas le bon.";
const STUCK: &str = "Klaybou n'arrive pas à écrire dans son dossier.";

#[derive(Clone)]
pub struct Offer { pub id: String, pub names: BTreeMap<String, String>, pub author: String, pub weight: u64, pub version: String, pub certified: bool, pub decor: bool, pub picture: Option<Arc<Picture>>, seal: String }

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Reading { #[default] Never, Now, Failed, Done }

#[derive(Clone, Default)]
pub struct Shop { pub reading: Reading, pub offers: Vec<Offer>, pub coming: Vec<(String, u32, Arc<AtomicBool>)>, pub missed: Option<(String, &'static str)> }

static SWAPPING: AtomicUsize = AtomicUsize::new(0);

impl Shop {
    pub fn step(&self, id: &str) -> Option<u32> { self.coming.iter().find(|c| c.0 == id).map(|c| c.1) }

    pub fn newer(&self, mine: &Extension) -> Option<&Offer> { self.offers.iter().find(|o| o.id == mine.id && crate::update::is_newer(&o.version, &mine.version)) }
}

fn place() -> Option<String> { if crate::win::tested() { crate::option("--catalogue") } else { Some(PLACE.into()) } }

fn sealed(value: &str) -> bool { value.len() == 64 && value.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }

pub fn read(side: usize) -> Option<Vec<Offer>> {
    let place = place()?;
    let index: Value = serde_json::from_slice(&crate::web::get(&format!("{place}catalogue.json"), 1 << 20, |_| true)?).ok()?;
    let mut seen = HashSet::new();
    Some(index.get("extensions")?.as_array()?.iter().take(60).filter_map(|one| {
        let (id, seal) = (text(one, "id").to_string(), text(one, "sha256").to_string());
        let weight = one.get("weight").and_then(Value::as_u64).filter(|w| *w > 0 && *w <= ext::HEAVIEST + (1 << 20))?;
        let names = ext::texts(one, "name");
        if !ext::simple(&id, 2, 40) || !sealed(&seal) || names.is_empty() || !seen.insert(id.clone()) { return None; }
        let picture = crate::web::get(&format!("{place}{id}.png"), 1 << 20, |_| true).and_then(|b| crate::sprites::portrait(&b, side)).map(Arc::new);
        Some(Offer { version: ext::numbered(text(one, "version")), decor: text(one, "type") == "decor", certified: ext::official(&id).is_some_and(|print| print == text(one, "print")), author: ext::tidy(text(one, "author")), names, weight, seal, picture, id })
    }).collect())
}

pub fn install(offer: &Offer, stop: &AtomicBool, mut tell: impl FnMut(u32)) -> Result<(), &'static str> {
    let place = place().ok_or(STOPPED)?;
    let mut told = 0;
    let bytes = crate::web::get(&format!("{place}{}.zip", offer.id), offer.weight as usize, |got| {
        let now = (got as u64 * 100 / offer.weight) as u32;
        if now != told { told = now; tell(now); }
        !stop.load(Ordering::SeqCst)
    });
    if stop.load(Ordering::SeqCst) { return Ok(()); }
    let bytes = bytes.ok_or(STOPPED)?;
    if bytes.len() as u64 != offer.weight || ext::seal(&bytes) != offer.seal { return Err(WRONG); }
    let files = unpack(&bytes).ok_or(WRONG)?;
    let hall = folder().join("arrivees");
    let fresh = hall.join(&offer.id);
    let _ = std::fs::remove_dir_all(&fresh);
    let done = settle(&offer.id, &files, &fresh);
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir(&hall);
    done
}

fn settle(id: &str, files: &[(String, &[u8])], fresh: &Path) -> Result<(), &'static str> {
    std::fs::create_dir_all(fresh).map_err(|_| STUCK)?;
    for (name, bytes) in files { std::fs::write(fresh.join(name), bytes).map_err(|_| STUCK)?; }
    if Extension::load(fresh).problem.is_some() { return Err(WRONG); }
    let home = folder().join("extensions");
    std::fs::create_dir_all(&home).map_err(|_| STUCK)?;
    SWAPPING.fetch_add(1, Ordering::SeqCst);
    let done = swap(&home.join(id), fresh, &folder().join("arrivees").join(format!("{id}.avant")));
    SWAPPING.fetch_sub(1, Ordering::SeqCst);
    done
}

fn swap(mine: &Path, fresh: &Path, aside: &Path) -> Result<(), &'static str> {
    if !mine.exists() { return std::fs::rename(fresh, mine).map_err(|_| STUCK); }
    let _ = std::fs::remove_dir_all(aside);
    let patient = |from: &Path, to: &Path| (0..20).any(|n| { if n > 0 { std::thread::sleep(std::time::Duration::from_millis(150)); } std::fs::rename(from, to).is_ok() });
    if !patient(mine, aside) { return Err(STUCK); }
    if !patient(fresh, mine) { let _ = patient(aside, mine); return Err(STUCK); }
    let _ = std::fs::remove_dir_all(aside);
    Ok(())
}

pub fn mend() {
    if SWAPPING.load(Ordering::SeqCst) > 0 { return; }
    let hall = folder().join("arrivees");
    for left in std::fs::read_dir(&hall).into_iter().flatten().flatten().map(|f| f.path()) {
        let Some(id) = left.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".avant")) else { continue };
        let mine = folder().join("extensions").join(id);
        if ext::simple(id, 2, 40) && !mine.exists() { let _ = std::fs::rename(&left, mine); }
    }
}

fn unpack(zip: &[u8]) -> Option<Vec<(String, &[u8])>> {
    let short = |at: usize| Some(u16::from_le_bytes(zip.get(at..at + 2)?.try_into().ok()?) as usize);
    let long = |at: usize| Some(u32::from_le_bytes(zip.get(at..at + 4)?.try_into().ok()?) as usize);
    let end = (0..=zip.len().checked_sub(22)?).rev().take(1 << 16).find(|at| zip[*at..].starts_with(b"PK\x05\x06"))?;
    let (count, mut at) = (short(end + 10)?, long(end + 16)?);
    let (mut files, mut names) = (Vec::new(), HashSet::new());
    for _ in 0..count {
        if !zip.get(at..)?.starts_with(b"PK\x01\x02") || short(at + 10)? != 0 { return None; }
        let (size, named, extra, noted, from) = (long(at + 24)?, short(at + 28)?, short(at + 30)?, short(at + 32)?, long(at + 42)?);
        let name = std::str::from_utf8(zip.get(at + 46..at + 46 + named)?).ok()?.to_string();
        if long(at + 20)? != size || !ext::allowed(&name) || !names.insert(name.to_lowercase()) { return None; }
        if !zip.get(from..)?.starts_with(b"PK\x03\x04") { return None; }
        let start = from + 30 + short(from + 26)? + short(from + 28)?;
        files.push((name, zip.get(start..start.checked_add(size)?)?));
        at += 46 + named + extra + noted;
    }
    (!files.is_empty()).then_some(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swapping_keeps_the_old_one_on_failure() {
        let hall = std::env::temp_dir().join(format!("klaybou-essai-{}", std::process::id()));
        let (mine, fresh, aside) = (hall.join("mienne"), hall.join("neuve"), hall.join("mienne.avant"));
        for (place, word) in [(&mine, "vieux"), (&fresh, "neuf")] { std::fs::create_dir_all(place).unwrap(); std::fs::write(place.join("a.txt"), word).unwrap(); }
        assert!(swap(&mine, &fresh, &aside).is_ok());
        assert_eq!(std::fs::read_to_string(mine.join("a.txt")).unwrap(), "neuf");
        assert!(!aside.exists());
        assert!(swap(&mine, &fresh, &aside).is_err());
        assert_eq!(std::fs::read_to_string(mine.join("a.txt")).unwrap(), "neuf");
        std::fs::remove_dir_all(hall).unwrap();
    }
}

use crate::archive;
use crate::dates::{local_day, moment, start_of, today, Day};
use crate::sessions::text;
use crate::settings::folder;
use crate::usage::{self, contains, find, Found};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::io::{Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

pub const PERIODS: [i32; 3] = [1, 7, 30];
const PAUSE: f64 = 600.0;
const BIG: usize = 64 << 10;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Turn { start: f64, length: f64, asked: bool }

#[derive(Clone, Default, PartialEq, Debug)]
struct Diary { position: u64, last: f64, turns: Vec<Turn> }

#[derive(Clone, PartialEq, Debug)]
pub struct Recap { pub days: i32, pub work: f64, pub bars: Vec<f64>, pub asked: usize, pub chats: usize, pub peak: Option<u32>, pub longest: f64, pub tokens: i64, pub model: String }

enum Line { Start(f64, bool), Goes(f64) }

fn started(entry: &Value) -> Option<bool> {
    let content = &entry["message"]["content"];
    let blocks = content.as_array();
    if blocks.is_some_and(|b| b.iter().any(|x| text(x, "type") == "tool_result")) { return None; }
    let said = content.as_str().or_else(|| blocks.and_then(|b| b.iter().find(|x| text(x, "type") == "text")).map(|x| text(x, "text"))).unwrap_or("").trim_start();
    let kind = text(&entry["origin"], "kind");
    Some(kind == "human" || kind.is_empty() && entry["isMeta"] != true && entry["isCompactSummary"] != true && !said.is_empty() && !said.starts_with(['<', '[']))
}

fn learn(line: &[u8]) -> Option<Line> {
    if !contains(line, b"\"isSidechain\":false") { return None; }
    if line.len() < BIG {
        let entry: Value = serde_json::from_slice(line).ok()?;
        let at = moment(text(&entry, "timestamp"))?;
        return match text(&entry, "type") { "assistant" => Some(Line::Goes(at)), "user" => Some(started(&entry).map_or(Line::Goes(at), |asked| Line::Start(at, asked))), _ => None };
    }
    let head = &line[..400];
    if !contains(head, b"\"type\":\"user\"") && !contains(head, b"\"role\":\"assistant\"") && !contains(head, b"\"type\":\"message\"") { return None; }
    if contains(head, b"\"type\":\"user\"") && find(line, b"\"type\":\"tool_result\"").is_none() {
        let entry: Value = serde_json::from_slice(line).ok()?;
        return Some(Line::Start(moment(text(&entry, "timestamp"))?, started(&entry).unwrap_or(false)));
    }
    let from = memchr::memmem::rfind(line, b"\"timestamp\":\"")? + 13;
    Some(Line::Goes(moment(std::str::from_utf8(line.get(from..from + 24)?).ok()?)?))
}

impl Diary {
    fn note(&mut self, line: Line) {
        match line {
            Line::Start(at, asked) => { self.turns.push(Turn { start: at, length: 0.0, asked }); self.last = at; }
            Line::Goes(at) => {
                if let Some(t) = self.turns.last_mut() { t.length += (at - self.last).clamp(0.0, PAUSE); }
                self.last = self.last.max(at);
            }
        }
    }

    fn read(&mut self, file: &Found) -> std::io::Result<()> {
        let mut from = std::fs::File::open(&file.path)?;
        if from.metadata()?.len() < self.position { *self = Diary::default(); }
        from.seek(SeekFrom::Start(self.position))?;
        let read = usage::lines(&mut from, |line| if let Some(l) = learn(line) { self.note(l); })?;
        self.position += read;
        Ok(())
    }
}

fn load() -> HashMap<String, Diary> {
    let kept = std::fs::read_to_string(folder().join("carnet.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or_default();
    let n = |v: &Value| v.as_f64().unwrap_or(0.0);
    kept.as_object().into_iter().flatten().map(|(name, d)| (name.clone(), Diary {
        position: d["position"].as_u64().unwrap_or(0), last: n(&d["last"]),
        turns: d["turns"].as_array().into_iter().flatten().map(|t| Turn { start: n(&t[0]), length: n(&t[1]), asked: t[2] == 1 }).collect(),
    })).collect()
}

fn save(all: &HashMap<String, Diary>) {
    let kept: serde_json::Map<String, Value> = all.iter().map(|(name, d)| (name.clone(), json!({ "position": d.position, "last": d.last, "turns": d.turns.iter().map(|t| json!([t.start, (t.length * 1000.0).round() / 1000.0, t.asked as u8])).collect::<Vec<_>>() }))).collect();
    let fresh = folder().join("carnet.json.new");
    if std::fs::write(&fresh, Value::Object(kept).to_string()).is_ok() { let _ = std::fs::rename(fresh, folder().join("carnet.json")); }
}

fn poll(root: &Path, since: f64, progress: &(dyn Fn(f64) + Sync)) -> HashMap<String, Diary> {
    let mut all = load();
    let name = |f: &Found| f.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let files: Vec<Found> = usage::files(root, since).into_iter().filter(|f| !f.path.components().any(|c| c.as_os_str() == "subagents")).collect();
    let mut fresh: Vec<(String, Found, Diary)> = files.into_iter().map(|f| { let n = name(&f); let d = all.get(&n).cloned().unwrap_or_default(); (n, f, d) }).filter(|(_, f, d)| f.length != d.position).collect();
    if fresh.is_empty() { return all; }
    let left = |f: &Found, d: &Diary| f.length.saturating_sub(d.position).max(1);
    fresh.sort_by_key(|(_, f, d)| std::cmp::Reverse(left(f, d)));
    let total: u64 = fresh.iter().map(|(_, f, d)| left(f, d)).sum();
    let (waiting, done, read) = (Mutex::new(VecDeque::from(fresh)), Mutex::new(Vec::new()), AtomicU64::new(0));
    std::thread::scope(|scope| for _ in 0..4 {
        scope.spawn(|| loop {
            let Some((n, f, mut d)) = waiting.lock().unwrap().pop_front() else { return };
            let size = left(&f, &d);
            let fine = d.read(&f).is_ok();
            progress((read.fetch_add(size, Ordering::Relaxed) + size) as f64 / total as f64);
            if fine { done.lock().unwrap().push((n, d)); }
        });
    });
    all.extend(done.into_inner().unwrap());
    save(&all);
    all
}

fn sum(all: &HashMap<String, Diary>, days: i32, now: Day) -> Recap {
    let first = now + 1 - days;
    let since = start_of(first);
    let mut turns: HashMap<u64, Turn> = HashMap::new();
    let mut chats = 0;
    for d in all.values() {
        let mine: Vec<&Turn> = d.turns.iter().filter(|t| t.start >= since).collect();
        if mine.iter().any(|t| t.asked) { chats += 1; }
        for t in mine { turns.entry((t.start * 1000.0).round() as u64).and_modify(|k| if t.length > k.length { *k = *t; }).or_insert(*t); }
    }
    let mut bars = vec![0.0; if days == 1 { 24 } else { days as usize }];
    let mut hours = [0usize; 24];
    for t in turns.values() {
        let day = local_day(t.start);
        let hour = (((t.start - start_of(day)) / 3600.0) as usize).min(23);
        if let Some(sum) = bars.get_mut(if days == 1 { hour } else { (day - first).max(0) as usize }) { *sum += t.length; }
        if t.asked { hours[hour] += 1; }
    }
    let most = hours.iter().copied().max().unwrap_or(0);
    Recap {
        days, work: turns.values().map(|t| t.length).sum::<f64>().max(0.0), bars, asked: turns.values().filter(|t| t.asked).count(), chats,
        peak: (most > 0).then(|| hours.iter().position(|h| *h == most).unwrap_or(0) as u32), longest: turns.values().map(|t| t.length).fold(0.0, f64::max), tokens: 0, model: String::new(),
    }
}

pub fn count(progress: &(dyn Fn(f64) + Sync)) -> Vec<Recap> {
    let now = today();
    let home = crate::sessions::home();
    let all = poll(&usage::root(&home), start_of(now - 29), &|p| progress(p * 0.9));
    let books = archive::count(false, "", &|p| progress(0.9 + p * 0.1));
    PERIODS.iter().map(|days| {
        let ledger = books.of(*days);
        let model = ledger.models.iter().filter(|m| m.0.starts_with("claude")).max_by_key(|m| m.1.all()).map(|m| archive::nickname(m.0)).unwrap_or_default();
        Recap { tokens: ledger.total.all(), model, ..sum(&all, *days, now) }
    }).collect()
}

pub fn tell() {
    let start = std::time::Instant::now();
    let all = count(&|_| {});
    println!("{} ms", start.elapsed().as_millis());
    for r in all { println!("{} jours : travail {:.0} s, demandes {}, discussions {}, pointe {:?}, plus longue {:.0} s, tokens {}, {}", r.days, r.work, r.asked, r.chats, r.peak, r.longest, r.tokens, r.model); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(kind: &str, at: &str, more: &str) -> Vec<u8> { format!(r#"{{"parentUuid":null,"isSidechain":false,"type":"{kind}","timestamp":"2026-12-30T10:{at}.000Z",{more}}}"#).into_bytes() }

    fn diary(lines: &[Vec<u8>]) -> Diary { let mut d = Diary::default(); for l in lines { if let Some(l) = learn(l) { d.note(l); } } d }

    #[test]
    fn counts_work_but_not_rest() {
        let ask = r#""origin":{"kind":"human"},"message":{"content":"Salut"}"#;
        let d = diary(&[
            line("user", "00:00", ask), line("assistant", "00:30", r#""message":{"content":[]}"#), line("user", "01:00", r#""message":{"content":[{"type":"tool_result"}]}"#), line("assistant", "02:00", r#""message":{"content":[]}"#),
            line("user", "30:00", ask), line("assistant", "45:00", r#""message":{"content":[]}"#),
        ]);
        assert_eq!(d.turns.iter().map(|t| (t.length, t.asked)).collect::<Vec<_>>(), [(120.0, true), (600.0, true)]);
    }

    #[test]
    fn tells_real_requests_apart() {
        let asked = |more: &str| match learn(&line("user", "00:00", more)) { Some(Line::Start(_, a)) => Some(a), _ => None };
        assert_eq!(asked(r#""message":{"content":"Bonjour"}"#), Some(true));
        assert_eq!(asked(r#""message":{"content":"<command-name>/clear</command-name>"}"#), Some(false));
        assert_eq!(asked(r#""isMeta":true,"message":{"content":"Bonjour"}"#), Some(false));
        assert_eq!(asked(r#""origin":{"kind":"task-notification"},"message":{"content":"fini"}"#), Some(false));
        assert_eq!(asked(r#""message":{"content":[{"type":"tool_result","content":"ok"}]}"#), None);
        assert!(learn(br#"{"isSidechain":true,"type":"user"}"#).is_none());
    }

    #[test]
    fn a_forked_chat_counts_once() {
        let day = today();
        let t = Turn { start: start_of(day) + 36000.0, length: 60.0, asked: true };
        let one = Diary { turns: vec![t], ..Default::default() };
        let two = Diary { turns: vec![Turn { length: 90.0, ..t }], ..Default::default() };
        let r = sum(&HashMap::from([("a".into(), one), ("b".into(), two)]), 7, day);
        assert_eq!((r.asked, r.chats, r.work, r.longest, r.peak, r.bars[6]), (1, 2, 90.0, 90.0, Some(10), 90.0));
    }
}

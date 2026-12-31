use crate::codex;
use crate::dates::moment;
use crate::sessions::text;
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Usage { pub read: i64, pub written: i64, pub cached: i64, pub cost: f64 }

impl Usage {
    pub fn fresh(&self) -> i64 { self.read + self.written }
    pub fn all(&self) -> i64 { self.fresh() + self.cached }
    pub fn add(&mut self, o: &Usage) { self.read += o.read; self.written += o.written; self.cached += o.cached; self.cost += o.cost; }
}

fn grouped(value: f64, decimals: usize, tongue: &str) -> String {
    let (point, group) = match tongue { "fr" => (",", "\u{202f}"), "de" | "es" | "it" | "pt" | "id" => (",", "."), _ => (".", ",") };
    let plain = format!("{value:.decimals$}");
    let (whole, part) = plain.split_once('.').unwrap_or((&plain, ""));
    let digits: Vec<char> = whole.chars().collect();
    let least = if tongue == "es" { 5 } else { 4 };
    let mut out = String::new();
    for (i, d) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 && digits.len() >= least { out.push_str(group); }
        out.push(*d);
    }
    if part.is_empty() { out } else { out + point + part }
}

pub fn short(tokens: i64, tongue: &str) -> String { rounded(tokens, 9.95, tongue) }
pub fn fine(tokens: i64, tongue: &str) -> String { rounded(tokens, 99.95, tongue) }

fn rounded(tokens: i64, decimal_below: f64, tongue: &str) -> String {
    let units = match tongue {
        "fr" => [" k", " M", " Md"], "de" => [" Tsd.", " Mio.", " Mrd."], "es" => [" mil", " M", " mil M"], "it" => [" mila", " mln", " mld"], "pt" => [" mil", " mi", " bi"],
        "id" => [" rb", " jt", " M"], "ja" => ["万", "億", "兆"], "ko" => ["만", "억", "조"], "zh" => ["万", "亿", "万亿"], _ => [" k", " M", " B"],
    };
    let ratio: f64 = if units[0].chars().count() == 1 { 1e4 } else { 1e3 };
    if (tokens as f64) < ratio { return tokens.to_string(); }
    let mut rank = 0;
    while rank < 2 && tokens as f64 >= ratio.powi(rank + 2) * 0.9995 { rank += 1; }
    let value = tokens as f64 / ratio.powi(rank + 1);
    let shown = if value < decimal_below { let t = grouped((value * 10.0).round() / 10.0, 1, tongue); t.strip_suffix(",0").or(t.strip_suffix(".0")).map(Into::into).unwrap_or(t) } else { grouped(value.round(), 0, tongue) };
    shown + units[rank as usize]
}

const TABLE: [(&str, [f64; 3]); 34] = [
    ("claude-fable-5-2", [8.0, 0.20, 40.0]), ("claude-mythos-5-2", [8.0, 0.20, 40.0]), ("claude-fable-5-1", [10.0, 0.25, 50.0]), ("claude-mythos-5-1", [10.0, 0.25, 50.0]), ("claude-fable-5", [10.0, 1.0, 50.0]), ("claude-mythos-5", [10.0, 1.0, 50.0]),
    ("claude-opus-5-6", [4.0, 0.20, 20.0]), ("claude-opus-5-5", [4.0, 0.20, 20.0]), ("claude-opus-5", [5.0, 0.50, 25.0]), ("claude-opus-4-8", [5.0, 0.50, 25.0]), ("claude-opus-4-7", [5.0, 0.50, 25.0]), ("claude-opus-4-6", [5.0, 0.50, 25.0]), ("claude-opus-4-5", [5.0, 0.50, 25.0]), ("claude-opus-4", [15.0, 1.50, 75.0]),
    ("claude-sonnet-5-6", [2.0, 0.10, 10.0]), ("claude-sonnet-5-5", [2.0, 0.10, 10.0]), ("claude-sonnet-5", [2.0, 0.20, 10.0]), ("claude-sonnet-4", [3.0, 0.30, 15.0]),
    ("claude-haiku-5-5", [0.10, 0.01, 0.50]), ("claude-haiku-4-5", [1.0, 0.10, 5.0]),
    ("gpt-6.3-astra", [8.0, 0.40, 40.0]), ("gpt-6.2-astra", [8.0, 0.40, 40.0]), ("gpt-6-astra", [10.0, 1.0, 50.0]), ("gpt-6.2-sol", [2.0, 0.10, 10.0]), ("gpt-6.1-sol", [2.0, 0.10, 10.0]), ("gpt-6-sol", [2.0, 0.20, 10.0]), ("gpt-6.1-terra", [1.0, 0.05, 5.0]), ("gpt-6-luna", [0.10, 0.01, 0.50]),
    ("gpt-5.6-sol", [5.0, 0.50, 30.0]), ("gpt-5.6-terra", [2.0, 0.20, 12.0]), ("gpt-5.6-luna", [0.20, 0.02, 1.20]), ("gpt-5.5-pro", [30.0, 30.0, 180.0]), ("gpt-5.5", [5.0, 0.50, 30.0]), ("gpt-5.4-pro", [30.0, 30.0, 180.0]),
];
const REST: [(&str, [f64; 3]); 2] = [("gpt-5.4", [2.50, 0.25, 15.0]), ("gpt-5.3-codex", [1.75, 0.175, 14.0])];

fn price(model: &str) -> Option<(&'static str, [f64; 3])> {
    let all = || TABLE.iter().chain(&REST);
    let known = all().filter(|(k, _)| model == *k || model.strip_prefix(k).is_some_and(|r| r.starts_with('-'))).max_by_key(|(k, _)| k.len());
    let family: Vec<&str> = model.split('-').collect();
    if known.is_some() || family.len() < 2 { return known.copied(); }
    let end = format!("-{}", family[family.len() - 1]);
    let start = format!("claude-{}-", family[1]);
    if family[0] == "gpt" { all().find(|(k, _)| k.starts_with("gpt-") && k.ends_with(&end)) } else { all().find(|(k, _)| k.starts_with(&start)) }.copied()
}

#[derive(Default)]
pub struct Bill { pub input: i64, pub short: i64, pub long: i64, pub cached: i64, pub written: i64, pub fast: bool, pub american: bool }

pub fn dollars(model: &str, b: &Bill) -> f64 {
    let Some((name, [input, cache, output])) = price(model) else { return 0.0 };
    let read = input * (b.input as f64 + 1.25 * b.short as f64 + 2.0 * b.long as f64) + cache * b.cached as f64;
    let size = b.input + b.short + b.long + b.cached;
    let mut sum = read + output * b.written as f64;
    if name.starts_with("gpt-") && size > 272_000 { sum = 2.0 * read + 1.5 * output * b.written as f64; }
    if name == "claude-haiku-5-5" && size > 100_000 { sum *= 5.0; }
    sum * if b.fast { 2.0 } else { 1.0 } * if b.american { 1.1 } else { 1.0 } / 1e6
}

pub fn currency(money: &str, tongue: &str) -> &'static str {
    match money { "EUR" => "EUR", "USD" => "USD", "none" => "none", _ => if ["fr", "de", "es", "it"].contains(&tongue) { "EUR" } else { "USD" } }
}

pub fn money(dollars: f64, currency: &str, tongue: &str) -> String {
    let (amount, sign) = if currency == "EUR" { (dollars / 1.0695, "€") } else { (dollars, "$") };
    let number = grouped(amount, if amount < 99.5 { 2 } else { 0 }, tongue);
    match tongue { "fr" | "de" | "es" | "it" => format!("≈ {number}\u{a0}{sign}"), "pt" => format!("≈ {sign}\u{a0}{number}"), _ => format!("≈ {sign}{number}") }
}

pub struct Spent { pub id: String, pub session: String, pub model: String, pub folder: String, pub at: f64, pub usage: Usage }

fn number(v: &Value, key: &str) -> i64 { v.get(key).and_then(Value::as_i64).unwrap_or(0) }

pub fn from_claude(line: &str) -> Option<Spent> {
    let entry: Value = serde_json::from_str(line).ok()?;
    if text(&entry, "type") != "assistant" { return None; }
    let message = entry.get("message")?;
    let usage = message.get("usage").filter(|u| u.is_object())?;
    let at = moment(text(&entry, "timestamp"))?;
    let id = text(message, "id");
    if id.is_empty() { return None; }
    let (input, stored, written, cached) = (number(usage, "input_tokens"), number(usage, "cache_creation_input_tokens"), number(usage, "output_tokens"), number(usage, "cache_read_input_tokens"));
    let long = usage.get("cache_creation").map(|c| stored.min(number(c, "ephemeral_1h_input_tokens"))).unwrap_or(0);
    let model = text(message, "model");
    let cost = dollars(model, &Bill { input, short: stored - long, long, cached, written, fast: text(usage, "speed") == "fast", american: text(usage, "inference_geo") == "us" });
    Some(Spent { id: id.into(), session: text(&entry, "sessionId").into(), model: model.into(), folder: text(&entry, "cwd").into(), at, usage: Usage { read: input + stored, written, cached, cost } })
}

pub fn from_codex(line: &str, thread: &str, recorded: &mut bool) -> Option<Spent> {
    let entry: Value = serde_json::from_str(line).ok()?;
    let payload = entry.get("payload")?;
    let (usage, sum) = if text(&entry, "type") == "token_usage_record" {
        *recorded = true;
        (payload.get("usage")?, payload.get("thread_token_usage")?)
    } else {
        if text(payload, "type") != "token_count" || *recorded { return None; }
        let info = payload.get("info")?;
        (info.get("last_token_usage")?, info.get("total_token_usage")?)
    };
    if !usage.is_object() || !sum.is_object() { return None; }
    let at = moment(text(&entry, "timestamp"))?;
    let (model, root) = (text(payload, "model"), text(payload, "session_id"));
    let (cached, stored, written) = (number(usage, "cached_input_tokens"), number(usage, "cache_write_input_tokens"), number(usage, "output_tokens"));
    let read = (number(usage, "input_tokens") - cached).max(0);
    let cost = dollars(model, &Bill { input: (read - stored).max(0), short: stored, cached, written, ..Default::default() });
    Some(Spent { id: format!("{thread}/{}", number(sum, "total_tokens")), session: if root.is_empty() { thread.into() } else { root.into() }, model: if model.is_empty() { "codex".into() } else { model.into() }, folder: String::new(), at, usage: Usage { read, written, cached, cost } })
}

#[cfg(windows)]
pub fn root(home: &Path) -> PathBuf { PathBuf::from(format!(r"\\?\{}", home.join("projects").display())) }
#[cfg(unix)]
pub fn root(home: &Path) -> PathBuf { home.join("projects") }

pub struct Found { pub path: PathBuf, pub length: u64, pub changed: f64 }

pub fn found(path: PathBuf) -> Option<Found> {
    let about = std::fs::metadata(&path).ok()?;
    let changed = about.modified().ok()?.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs_f64();
    Some(Found { length: about.len(), changed, path })
}

fn under(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) { under(&path, files); } else if path.extension().is_some_and(|e| e == "jsonl") { files.push(path); }
    }
}

pub fn everything(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    under(folder, &mut files);
    files
}

pub fn files(root: &Path, since: f64) -> Vec<Found> {
    let mut all = Vec::new();
    for project in std::fs::read_dir(root).into_iter().flatten().flatten().map(|p| p.path()) {
        for entry in std::fs::read_dir(&project).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "jsonl") { all.push(path); } else { under(&path.join("subagents"), &mut all); }
        }
    }
    all.into_iter().filter_map(found).filter(|f| f.changed >= since).collect()
}

pub fn session_of(file: &Path) -> String {
    let parts: Vec<_> = file.iter().map(|p| p.to_string_lossy()).collect();
    match parts.iter().rposition(|p| p == "subagents") { Some(i) if i > 0 => parts[i - 1].to_string(), _ => file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default() }
}

struct Source { session: String, recorded: bool, position: u64 }

#[derive(Default)]
struct Side { sources: HashMap<PathBuf, Source>, replies: HashMap<String, (String, Usage)> }

pub struct Counter { home: PathBuf, day: i32, claude: Side, codex: Side }

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Today { pub claude: Usage, pub codex: Usage, pub sessions: HashMap<String, Usage> }

impl Today {
    pub fn all(&self) -> Usage { let mut a = self.claude; a.add(&self.codex); a }
}

impl Counter {
    pub fn new(home: PathBuf) -> Counter { Counter { home, day: i32::MAX, claude: Side::default(), codex: Side::default() } }

    pub fn poll(&mut self, with_codex: bool) -> Today {
        let day = crate::dates::today();
        if day != self.day { self.day = day; self.claude = Side::default(); self.codex = Side::default(); }
        let since = crate::dates::start_of(day);
        for file in files(&root(&self.home), since) { let _ = self.claude.read(&file.path, since, false); }
        if with_codex { for file in codex::files(true).into_iter().filter(|f| f.changed >= since - 7.0 * 86400.0) { let _ = self.codex.read(&file.path, since, true); } } else { self.codex = Side::default(); }
        let mut today = Today::default();
        for (side, total) in [(&self.claude, &mut today.claude), (&self.codex, &mut today.codex)] {
            for (session, usage) in side.replies.values() {
                total.add(usage);
                today.sessions.entry(session.clone()).or_default().add(usage);
            }
        }
        today
    }
}

impl Side {
    fn read(&mut self, path: &Path, since: f64, of_codex: bool) -> std::io::Result<()> {
        let mut file = File::open(path)?;
        let length = file.metadata()?.len();
        if !self.sources.contains_key(path) {
            let session = if of_codex { codex::thread_of(path) } else { session_of(path) };
            let position = start(&mut file, length, since)?;
            self.sources.insert(path.into(), Source { session, recorded: false, position });
        }
        let source = self.sources.get_mut(path).unwrap();
        if length < source.position { source.position = 0; }
        if length == source.position { return Ok(()); }
        file.seek(SeekFrom::Start(source.position))?;
        let replies = &mut self.replies;
        let (session, recorded) = (source.session.clone(), &mut source.recorded);
        let read = lines(&mut file, |line| {
            let spent = if of_codex {
                if !contains(&line[..line.len().min(codex::HEAD)], b"\"token_") { return; }
                from_codex(&String::from_utf8_lossy(line), &session, recorded)
            } else {
                if !contains(line, b"\"type\":\"assistant\"") || !contains(line, b"\"usage\"") { return; }
                from_claude(&String::from_utf8_lossy(line))
            };
            let Some(spent) = spent.filter(|s| s.at >= since) else { return };
            let owner = if spent.session.is_empty() { session.clone() } else { spent.session };
            let known = replies.entry(spent.id).or_insert((owner, spent.usage));
            if spent.usage.written > known.1.written { known.1 = spent.usage; }
        })?;
        source.position += read;
        Ok(())
    }
}

pub fn contains(text: &[u8], needle: &[u8]) -> bool { find(text, needle).is_some() }

pub fn find(text: &[u8], needle: &[u8]) -> Option<usize> { memchr::memmem::find(text, needle) }

pub fn lines(file: &mut impl Read, mut each: impl FnMut(&[u8])) -> std::io::Result<u64> {
    let mut held: Vec<u8> = Vec::new();
    let mut buffer = vec![0u8; 1 << 17];
    let mut done = 0u64;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 { return Ok(done); }
        let mut from = 0;
        while let Some(end) = memchr::memchr(b'\n', &buffer[from..read]) {
            let part = &buffer[from..from + end];
            if held.is_empty() { done += part.len() as u64 + 1; if !part.is_empty() { each(part); } } else {
                held.extend_from_slice(part);
                done += held.len() as u64 + 1;
                each(&held);
                held.clear();
            }
            from += end + 1;
        }
        held.extend_from_slice(&buffer[from..read]);
    }
}

fn start(file: &mut File, length: u64, since: f64) -> std::io::Result<u64> {
    let (mut low, mut high) = (0u64, length);
    while high - low > 1 << 20 {
        let middle = low + (high - low) / 2;
        match stamp_after(file, middle, high)? { Some(at) if at < since => low = middle, _ => high = middle }
    }
    if low == 0 { return Ok(0); }
    file.seek(SeekFrom::Start(low))?;
    let mut buffer = vec![0u8; 1 << 16];
    let mut at = low;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 { return Ok(length); }
        if let Some(end) = memchr::memchr(b'\n', &buffer[..read]) { return Ok(at + end as u64 + 1); }
        at += read as u64;
    }
}

fn stamp_after(file: &mut File, position: u64, limit: u64) -> std::io::Result<Option<f64>> {
    file.seek(SeekFrom::Start(position))?;
    let mut buffer = vec![0u8; 1 << 18];
    let mut held: Vec<u8> = Vec::new();
    let mut at = position;
    while at < limit {
        let read = file.read(&mut buffer)?;
        if read == 0 { break; }
        at += read as u64;
        held.extend_from_slice(&buffer[..read]);
        let mut from = 0;
        while let Some(i) = find(&held[from..], b"\"timestamp\":\"") {
            let begin = from + i + 13;
            if let Some(found) = held.get(begin..begin + 24).and_then(|s| std::str::from_utf8(s).ok()).and_then(moment) { return Ok(Some(found)); }
            from = begin;
        }
        let keep = held.len().saturating_sub(64);
        held.drain(..keep);
    }
    Ok(None)
}

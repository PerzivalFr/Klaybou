use crate::codex;
use crate::dates::{day_of, local_day, Day};
use crate::sessions::text;
use crate::settings::folder;
use crate::usage::{self, contains, dollars, find, from_claude, from_codex, Bill, Found, Spent, Usage};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs::File;
use std::io::{BufReader, BufWriter, Error, ErrorKind, Read, Result, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

const VERSION: &str = "klaybou-2";

pub static GENTLE: AtomicBool = AtomicBool::new(false);

pub fn hush() {
    use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN};
    unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN); }
}

#[derive(Clone, Default)]
pub struct Ledger {
    pub total: Usage,
    pub models: BTreeMap<String, Usage>,
    pub days: BTreeMap<Day, i64>,
    pub sessions: Vec<(String, i64, f64, bool)>,
    pub codex: Option<Box<Ledger>>,
    pub forgotten: bool,
    pub since: Option<Day>,
}

impl Ledger {
    fn model(&mut self, name: &str, usage: &Usage) { self.models.entry(name.into()).or_default().add(usage); self.total.add(usage); }

    fn day(&mut self, day: Day, tokens: i64) {
        *self.days.entry(day).or_default() += tokens;
        self.since = Some(self.since.map_or(day, |s| s.min(day)));
    }

    fn add(&mut self, later: &Ledger) {
        for (m, u) in &later.models { self.model(m, u); }
        for (d, t) in &later.days { self.day(*d, *t); }
    }

    fn join(claude: &Ledger, codex: &Ledger) -> Ledger {
        let mut both = Ledger { forgotten: claude.forgotten, codex: Some(Box::new(codex.clone())), ..Default::default() };
        both.add(claude);
        both.add(codex);
        both.sessions = claude.sessions.clone();
        for (name, tokens, cost, _) in &codex.sessions {
            let taken = claude.sessions.iter().any(|s| s.0 == *name);
            both.sessions.push((if taken { format!("{name} (Codex)") } else { name.clone() }, *tokens, *cost, true));
        }
        both.sessions.sort_by_key(|s| std::cmp::Reverse(s.1));
        both
    }
}

pub fn nickname(model: &str) -> String {
    let digits = |w: &str| w.chars().all(|c| c.is_ascii_digit());
    let words: Vec<&str> = model.split('-').filter(|w| *w != "claude" && !w.is_empty() && !(w.len() > 5 && digits(w))).collect();
    let family: Vec<String> = words.iter().filter(|w| !digits(w)).map(|w| if *w == "gpt" { "GPT".into() } else { w[..1].to_uppercase() + &w[1..] }).collect();
    let version: Vec<&str> = words.iter().filter(|w| digits(w)).copied().collect();
    format!("{} {}", family.join(" "), version.join(".")).trim().into()
}

#[derive(Clone)]
pub struct Books { pub all: Ledger, pub day: Ledger, pub week: Ledger, pub month: Ledger }

impl Books {
    pub fn of(&self, days: i32) -> &Ledger { match days { 1 => &self.day, 7 => &self.week, 30 => &self.month, _ => &self.all } }
}

struct Source { session: String, recorded: bool, position: u64 }

struct Entry { day: Day, session: u32, model: u32, usage: Usage }

#[derive(Default)]
struct Shelf {
    entries: HashMap<u64, Entry>,
    names: HashMap<String, (String, i32)>,
    sessions: Vec<String>,
    models: Vec<String>,
    session_ranks: HashMap<String, u32>,
    model_ranks: HashMap<String, u32>,
    changed: bool,
}

pub struct Archive { root: String, file: PathBuf, of_codex: bool, sources: HashMap<String, Source>, shelf: Shelf }

fn hash(bytes: &[u8]) -> u64 { bytes.iter().fold(14695981039346656037, |h, b| (h ^ *b as u64).wrapping_mul(1099511628211)) }

fn rank(name: &str, all: &mut Vec<String>, ranks: &mut HashMap<String, u32>) -> u32 {
    if let Some(r) = ranks.get(name) { return *r; }
    all.push(name.into());
    ranks.insert(name.into(), all.len() as u32 - 1);
    all.len() as u32 - 1
}

impl Shelf {
    fn call(&mut self, session: &str, name: &str, rank: i32) {
        let known = self.names.entry(session.into()).or_default();
        if rank < known.1 || rank == 1 && known.1 == 1 { return; }
        *known = (name.into(), rank);
    }

    fn keep(&mut self, spent: Spent) {
        let key = hash(spent.id.as_bytes());
        if let Some(known) = self.entries.get_mut(&key) {
            if spent.usage.written > known.usage.written { known.usage = spent.usage; }
        } else {
            let session = rank(&spent.session, &mut self.sessions, &mut self.session_ranks);
            let model = rank(&spent.model, &mut self.models, &mut self.model_ranks);
            self.entries.insert(key, Entry { day: local_day(spent.at), session, model, usage: spent.usage });
        }
        if !spent.folder.is_empty() { let name = spent.folder.split(['/', '\\']).rfind(|p| !p.is_empty()).unwrap_or("").to_string(); self.call(&spent.session, &name, 1); }
    }

    fn knows(&self, line: &[u8]) -> bool {
        let at = |from: usize, what: &[u8]| find(&line[from..], what).map(|i| from + i);
        let Some(id) = at(0, b"\"message\":{").and_then(|m| at(m, b"\"id\":\"")).map(|i| i + 6) else { return false };
        let Some(end) = memchr::memchr(b'"', &line[id..]).map(|e| id + e) else { return false };
        let Some(written) = at(0, b"\"usage\":{").and_then(|u| at(u, b"\"output_tokens\":")).map(|w| w + 16) else { return false };
        let tokens = line[written..].iter().take_while(|c| c.is_ascii_digit()).fold(0i64, |t, c| t * 10 + (*c - b'0') as i64);
        self.entries.get(&hash(&line[id..end])).is_some_and(|e| e.usage.written == tokens)
    }
}

impl Archive {
    pub fn claude(home: &Path) -> Archive { Archive::load(usage::root(home).display().to_string(), folder().join("sessions.dat"), false) }
    pub fn codex() -> Archive { Archive::load(codex::home().display().to_string(), folder().join("codex.dat"), true) }

    fn load(root: String, file: PathBuf, of_codex: bool) -> Archive {
        let mut a = Archive { root, file, of_codex, sources: HashMap::new(), shelf: Shelf::default() };
        if a.fill().is_err() { a.sources.clear(); a.shelf = Shelf::default(); }
        a
    }

    fn fill(&mut self) -> Result<()> {
        let mut r = BufReader::with_capacity(1 << 18, File::open(&self.file)?);
        let bad = || Error::from(ErrorKind::InvalidData);
        if string(&mut r)? != VERSION || string(&mut r)? != self.root { return Err(bad()); }
        for _ in 0..int(&mut r)? {
            let (path, session, position) = (string(&mut r)?, string(&mut r)?, long(&mut r)? as u64);
            let recorded = self.of_codex && bytes::<1>(&mut r)?[0] != 0;
            self.sources.insert(path, Source { session, recorded, position });
        }
        for _ in 0..int(&mut r)? { let (k, t, n) = (string(&mut r)?, string(&mut r)?, int(&mut r)?); self.shelf.names.insert(k, (t, n)); }
        for _ in 0..int(&mut r)? { let s = string(&mut r)?; rank(&s, &mut self.shelf.sessions, &mut self.shelf.session_ranks); }
        for _ in 0..int(&mut r)? { let s = string(&mut r)?; rank(&s, &mut self.shelf.models, &mut self.shelf.model_ranks); }
        for _ in 0..int(&mut r)? {
            let key = long(&mut r)? as u64;
            let (day, session, model) = (int(&mut r)?, int(&mut r)? as u32, int(&mut r)? as u32);
            let usage = Usage { read: long(&mut r)?, written: long(&mut r)?, cached: long(&mut r)?, cost: f64::from_le_bytes(bytes(&mut r)?) };
            if session as usize >= self.shelf.sessions.len() || model as usize >= self.shelf.models.len() { return Err(bad()); }
            self.shelf.entries.insert(key, Entry { day, session, model, usage });
        }
        if string(&mut r)? != VERSION { return Err(bad()); }
        Ok(())
    }

    pub fn save(&mut self) -> Result<()> {
        if !self.shelf.changed { return Ok(()); }
        let draft = self.file.with_extension("dat.tmp");
        {
            let mut w = BufWriter::with_capacity(1 << 18, File::create(&draft)?);
            put(&mut w, VERSION)?;
            put(&mut w, &self.root)?;
            w.write_all(&(self.sources.len() as i32).to_le_bytes())?;
            for (path, s) in &self.sources {
                put(&mut w, path)?;
                put(&mut w, &s.session)?;
                w.write_all(&s.position.to_le_bytes())?;
                if self.of_codex { w.write_all(&[s.recorded as u8])?; }
            }
            w.write_all(&(self.shelf.names.len() as i32).to_le_bytes())?;
            for (k, (t, n)) in &self.shelf.names { put(&mut w, k)?; put(&mut w, t)?; w.write_all(&n.to_le_bytes())?; }
            for list in [&self.shelf.sessions, &self.shelf.models] {
                w.write_all(&(list.len() as i32).to_le_bytes())?;
                for t in list { put(&mut w, t)?; }
            }
            w.write_all(&(self.shelf.entries.len() as i32).to_le_bytes())?;
            for (k, e) in &self.shelf.entries {
                w.write_all(&k.to_le_bytes())?;
                for n in [e.day, e.session as i32, e.model as i32] { w.write_all(&n.to_le_bytes())?; }
                for n in [e.usage.read, e.usage.written, e.usage.cached] { w.write_all(&n.to_le_bytes())?; }
                w.write_all(&e.usage.cost.to_le_bytes())?;
            }
            put(&mut w, VERSION)?;
            w.flush()?;
        }
        std::fs::rename(draft, &self.file)?;
        self.shelf.changed = false;
        Ok(())
    }

    fn relative(&self, path: &Path) -> String { path.display().to_string().get(self.root.len() + 1..).unwrap_or("").into() }

    pub fn poll(&mut self, progress: &(dyn Fn(f64) + Sync)) {
        let of_codex = self.of_codex;
        if of_codex { for (id, name) in codex::names() { self.shelf.call(&id, &name, 3); } }
        let mut fresh: Vec<Found> = if of_codex { codex::files(true) } else { usage::files(Path::new(&self.root), 0.0) };
        fresh.retain(|f| f.length > 0 && self.sources.get(&self.relative(&f.path)).is_none_or(|s| s.position != f.length));
        if fresh.is_empty() { return; }
        fresh.sort_by(|a, b| b.changed.total_cmp(&a.changed));
        let total: u64 = fresh.iter().map(|f| f.length).sum::<u64>().max(1);
        let done = AtomicU64::new(0);
        let mut waiting = VecDeque::new();
        for f in fresh {
            let key = self.relative(&f.path);
            let source = self.sources.remove(&key).unwrap_or_else(|| Source { session: if of_codex { codex::thread_of(&f.path) } else { usage::session_of(&f.path) }, recorded: false, position: 0 });
            waiting.push_back((key, f, source));
        }
        let gentle = GENTLE.load(Ordering::SeqCst);
        let count = waiting.len().min(if gentle { 1 } else { 4 });
        let (waiting, finished, shelf) = (Mutex::new(waiting), Mutex::new(Vec::new()), Mutex::new(&mut self.shelf));
        std::thread::scope(|scope| {
            for _ in 0..count {
                scope.spawn(|| { if gentle { hush(); } loop {
                    let Some((key, f, mut source)) = waiting.lock().unwrap().pop_front() else { return };
                    let _ = read(&f, &mut source, of_codex, &shelf);
                    progress(done.fetch_add(f.length, Ordering::Relaxed) as f64 / total as f64);
                    finished.lock().unwrap().push((key, source));
                } });
            }
        });
        self.shelf.changed = true;
        self.sources.extend(finished.into_inner().unwrap());
    }

    pub fn since(&self, from: Day, nameless: &str) -> Ledger {
        let mut ledger = Ledger::default();
        let mut models: HashMap<u32, Usage> = HashMap::new();
        let mut days: HashMap<Day, i64> = HashMap::new();
        let mut sessions: HashMap<u32, Usage> = HashMap::new();
        for e in self.shelf.entries.values().filter(|e| e.day >= from) {
            models.entry(e.model).or_default().add(&e.usage);
            *days.entry(e.day).or_default() += e.usage.all();
            sessions.entry(e.session).or_default().add(&e.usage);
        }
        for (m, u) in &models { ledger.model(&self.shelf.models[*m as usize], u); }
        for (d, t) in days { ledger.day(d, t); }
        let mut names: HashMap<&str, (i64, f64)> = HashMap::new();
        for (s, u) in &sessions {
            let name = self.shelf.names.get(&self.shelf.sessions[*s as usize]).map(|n| n.0.as_str()).filter(|n| !n.is_empty()).unwrap_or(nameless);
            let sum = names.entry(name).or_default();
            sum.0 += u.all();
            sum.1 += u.cost;
        }
        ledger.sessions = names.into_iter().map(|(n, (t, c))| (n.to_string(), t, c, self.of_codex)).collect();
        ledger.sessions.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        ledger
    }
}

fn read(f: &Found, source: &mut Source, of_codex: bool, shelf: &Mutex<&mut Shelf>) -> Result<()> {
    let mut file = File::open(&f.path)?;
    if file.metadata()?.len() < source.position { source.position = 0; }
    file.seek(SeekFrom::Start(source.position))?;
    let session = source.session.clone();
    let recorded = &mut source.recorded;
    source.position += usage::lines(&mut file, |line| {
        if of_codex {
            let head = &line[..line.len().min(codex::HEAD)];
            if contains(head, b"\"session_meta\"") {
                if let Some(cwd) = serde_json::from_slice::<Value>(line).ok().and_then(|v| v.get("payload").map(|p| text(p, "cwd").to_string())).filter(|c| !c.is_empty()) { shelf.lock().unwrap().call(&session, &codex::folder_name(&cwd), 1); }
            }
            if !contains(head, b"\"token_") { return; }
            if let Some(spent) = from_codex(&String::from_utf8_lossy(line), &session, recorded).filter(|s| s.usage.all() > 0) { shelf.lock().unwrap().keep(spent); }
            return;
        }
        if line.len() < 4096 && (contains(line, b"\"type\":\"custom-title\"") || contains(line, b"\"type\":\"ai-title\"")) {
            if let Ok(entry) = serde_json::from_slice::<Value>(line) {
                let chosen = text(&entry, "type") == "custom-title";
                let title = text(&entry, if chosen { "customTitle" } else { "aiTitle" });
                if !title.is_empty() && text(&entry, "sessionId") == session { shelf.lock().unwrap().call(&session, title, if chosen { 3 } else { 2 }); }
            }
        }
        if !contains(line, b"\"type\":\"assistant\"") || !contains(line, b"\"usage\":{") || shelf.lock().unwrap().knows(line) { return; }
        if let Some(mut spent) = from_claude(&String::from_utf8_lossy(line)).filter(|s| s.usage.all() > 0) {
            if spent.session.is_empty() { spent.session = session.clone(); }
            shelf.lock().unwrap().keep(spent);
        }
    })?;
    Ok(())
}

fn bytes<const N: usize>(r: &mut impl Read) -> Result<[u8; N]> { let mut b = [0; N]; r.read_exact(&mut b)?; Ok(b) }
fn int(r: &mut impl Read) -> Result<i32> { bytes(r).map(i32::from_le_bytes) }
fn long(r: &mut impl Read) -> Result<i64> { bytes(r).map(i64::from_le_bytes) }

fn string(r: &mut impl Read) -> Result<String> {
    let (mut length, mut shift) = (0usize, 0);
    loop {
        let b = bytes::<1>(r)?[0];
        length |= ((b & 127) as usize) << shift;
        shift += 7;
        if b & 128 == 0 { break; }
        if shift > 28 { return Err(ErrorKind::InvalidData.into()); }
    }
    if length > 1 << 20 { return Err(ErrorKind::InvalidData.into()); }
    let mut text = vec![0; length];
    r.read_exact(&mut text)?;
    String::from_utf8(text).map_err(|_| ErrorKind::InvalidData.into())
}

fn put(w: &mut impl Write, text: &str) -> Result<()> {
    let mut length = text.len();
    while length >= 128 { w.write_all(&[length as u8 | 128])?; length >>= 7; }
    w.write_all(&[length as u8])?;
    w.write_all(text.as_bytes())
}

fn date(text: &str) -> Option<Day> { Some(day_of(text.get(0..4)?.parse().ok()?, text.get(5..7)?.parse().ok()?, text.get(8..10)?.parse().ok()?)) }

fn past(home: &Path) -> Option<(Ledger, Day)> {
    let stats: Value = serde_json::from_str(&std::fs::read_to_string(home.join("stats-cache.json")).ok()?).ok()?;
    let last = date(text(&stats, "lastComputedDate"))?;
    let number = |v: &Value, k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
    let mut ledger = Ledger::default();
    for (model, s) in stats.get("modelUsage")?.as_object()? {
        ledger.model(model, &Usage { read: number(s, "inputTokens") + number(s, "cacheCreationInputTokens"), written: number(s, "outputTokens"), cached: number(s, "cacheReadInputTokens"), cost: 0.0 });
    }
    for entry in stats.get("dailyModelTokens")?.as_array()? {
        let used: i64 = entry.get("tokensByModel")?.as_object()?.values().filter_map(Value::as_i64).sum();
        if let Some(day) = date(text(entry, "date")) { ledger.day(day, used); }
    }
    let days: i64 = ledger.days.values().sum();
    if (days - ledger.total.all()).abs() as f64 > ledger.total.all() as f64 * 0.05 { return None; }
    if let Some(first) = date(text(&stats, "firstSessionDate")) { ledger.since = Some(ledger.since.map_or(first, |s| s.min(first))); }
    Some((ledger, last + 1))
}

pub fn count(with_codex: bool, nameless: &str, progress: &(dyn Fn(f64) + Sync)) -> Books {
    let home = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join(".claude");
    let today = crate::dates::today();
    let mut archive = Archive::claude(&home);
    archive.poll(progress);
    let _ = archive.save();
    let known = archive.since(Day::MIN, nameless);
    let all = match past(&home) {
        None => known,
        Some((mut ledger, from)) => {
            let mut cost = 0.0;
            for (model, spent) in ledger.models.iter_mut() {
                spent.cost = match known.models.get(model).filter(|s| s.all() > 0) {
                    Some(seen) => seen.cost / seen.all() as f64 * spent.all() as f64,
                    None => dollars(model, &Bill { long: spent.read, cached: spent.cached, written: spent.written, ..Default::default() }),
                };
                cost += spent.cost;
            }
            ledger.total.cost += cost;
            ledger.add(&archive.since(from, nameless));
            ledger.forgotten = (known.total.all() as f64) < ledger.total.all() as f64 * 0.98;
            ledger.sessions = known.sessions;
            ledger
        }
    };
    let mut books = Books { all, day: archive.since(today, nameless), week: archive.since(today - 6, nameless), month: archive.since(today - 29, nameless) };
    drop(archive);
    if with_codex && codex::present() {
        let mut archive = Archive::codex();
        archive.poll(progress);
        let _ = archive.save();
        let whole = archive.since(Day::MIN, nameless);
        if whole.total.all() > 0 {
            books = Books {
                all: Ledger::join(&books.all, &whole), day: Ledger::join(&books.day, &archive.since(today, nameless)),
                week: Ledger::join(&books.week, &archive.since(today - 6, nameless)), month: Ledger::join(&books.month, &archive.since(today - 29, nameless)),
            };
        }
    }
    books
}

pub struct Bars { pub starts: Vec<Day>, pub amounts: Vec<i64>, pub codex: Vec<i64>, pub by_month: bool }

pub fn chart(books: &Books, days: i32, today: Day) -> Bars {
    use crate::dates::civil;
    let days = if days == 1 { 7 } else { days };
    let shown = books.of(days);
    let (y, m, _) = civil(today);
    let (fy, fm, _) = civil(books.all.since.unwrap_or(today));
    let months = ((y - fy) * 12 + m as i32 - fm as i32 + 1).clamp(1, 36);
    let by_month = days == 0 && months > 2;
    let starts: Vec<Day> = if by_month { (1 - months..=0).map(|i| { let n = y * 12 + m as i32 - 1 + i; day_of(n.div_euclid(12), n.rem_euclid(12) as u32 + 1, 1) }).collect() } else { let n = if days == 7 { 7 } else { 30 }; (0..n).rev().map(|b| today - b).collect() };
    let amounts = |l: Option<&Ledger>| starts.iter().map(|s| l.map_or(0, |l| if by_month { let (a, b, _) = civil(*s); l.days.iter().filter(|(d, _)| { let c = civil(**d); (c.0, c.1) == (a, b) }).map(|(_, t)| t).sum() } else { l.days.get(s).copied().unwrap_or(0) })).collect();
    Bars { amounts: amounts(Some(shown)), codex: amounts(shown.codex.as_deref()), by_month, starts: starts.clone() }
}

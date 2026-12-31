use crate::dates::{format, local_day, moment, start_of};
use crate::sessions::{now, read_shared, text};
use crate::settings::{folder, Settings};
use crate::uia::{Com, Node, Uia};
use crate::usage::Found;
use crate::{claude_app, codex, usage, win};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use windows::Win32::UI::Accessibility::{UIA_ButtonControlTypeId, UIA_ProgressBarControlTypeId, UIA_CONTROLTYPE_ID};

pub const NAMES: [&str; 4] = ["Claude Code", "Codex", "Gemini", "Vibe"];
pub const FOLLOWED: [usize; 3] = [0, 1, 3];
const KEYS: [&str; 4] = ["claude", "codex", "gemini", "mistral"];
const HOURS: [&str; 11] = ["5-hour", "5 heures", "5-Stunden", "5 horas", "5 ore", "5 jam", "5 घंटे", "5 時間", "5시간", "5 小时", "5 小時"];
const WEEKS: [&str; 11] = ["Weekly", "Hebdomadaire", "Wöchentlich", "Semanal", "Settimanale", "Mingguan", "साप्ताहिक", "週間", "주간", "每周", "每週"];
const MONTHS: [&str; 10] = ["mensuel", "month", "monat", "mensual", "mensile", "mensal", "bulan", "मासिक", "月", "월"];
const EVERYTHING: [&str; 12] = ["all models", "tous les modèles", "alle Modelle", "todos los modelos", "todos os modelos", "tutti i modelli", "semua model", "सभी मॉडल", "すべてのモデル", "모든 모델", "所有模型", "所有模型"];
const TONGUES: [&str; 11] = ["fr", "en", "de", "es", "it", "pt", "id", "hi", "ja", "ko", "zh"];
const TAIL: u64 = 256 << 10;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Span { Hours, Week, Month }

#[derive(Clone, PartialEq, Debug)]
pub struct Gauge { pub span: Span, pub only: String, pub used: f64, pub back: f64, pub seen: f64, told: u32 }

#[derive(Clone, PartialEq, Debug)]
pub struct Limit { pub brand: u8, pub gauges: Vec<Gauge>, pub blocked: Option<(f64, Span)> }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step { Near(u32), Blocked, Back }

#[derive(Clone, PartialEq, Debug)]
pub struct Notice { pub brand: u8, pub step: Step, pub gauge: Gauge }

#[derive(Clone, Default, PartialEq, Debug)]
struct Side { gauges: Vec<Gauge>, refused: Option<(f64, f64, Span)>, answered: f64, held: f64 }

#[derive(Default)]
struct Book { sides: [Side; 4] }

impl Span {
    fn of(minutes: f64) -> Span { if minutes < 1500.0 { Span::Hours } else if minutes < 15000.0 { Span::Week } else { Span::Month } }
    fn code(self) -> u64 { self as u64 }
    pub fn from(code: u64) -> Span { [Span::Hours, Span::Week, Span::Month][code.min(2) as usize] }
}

impl Gauge {
    pub fn new(span: Span, used: f64, back: f64, seen: f64) -> Gauge { Gauge { span, only: String::new(), used: used.clamp(0.0, 100.0), back, seen, told: 0 } }
}

impl Limit {
    pub fn worst(&self) -> Option<&Gauge> { self.gauges.iter().max_by(|a, b| a.used.total_cmp(&b.used)) }
}

pub fn key(brand: usize, part: &str) -> &'static str {
    match (brand, part) {
        (0, "") => "claude-limit", (0, "warns") => "claude-limit-warns", (0, _) => "claude-limit-back",
        (1, "") => "codex-limit", (1, "warns") => "codex-limit-warns", (1, _) => "codex-limit-back",
        (_, "") => "mistral-limit", (_, "warns") => "mistral-limit-warns", _ => "mistral-limit-back",
    }
}

fn followed(s: &Settings, brand: usize) -> bool {
    s.yes(["follows", "codex-follows", "gemini-follows", "mistral-follows"][brand]) && ["", "warns", "back"].iter().any(|p| s.yes(key(brand, p)))
}

pub fn shown(s: &Settings, all: &[Limit]) -> Vec<Limit> { all.iter().filter(|l| followed(s, l.brand as usize) && s.yes(key(l.brand as usize, "")) && !l.gauges.is_empty()).cloned().collect() }

impl Side {
    fn learn(&mut self, fresh: Gauge) {
        let Some(old) = self.gauges.iter_mut().find(|g| g.span == fresh.span && g.only == fresh.only) else { self.gauges.push(fresh); return };
        if fresh.seen < old.seen { return; }
        let renewed = fresh.back > 0.0 && old.back > 0.0 && (fresh.back - old.back).abs() > 3600.0;
        let told = if renewed || fresh.used < 80.0 { 0 } else { old.told };
        let back = if fresh.back > 0.0 { fresh.back } else { old.back };
        *old = Gauge { told, back, ..fresh };
    }

    fn settle(&mut self, now: f64) {
        for g in self.gauges.iter_mut().filter(|g| g.back > 0.0 && g.back <= now) { (g.used, g.back, g.told) = (0.0, 0.0, 0); }
    }

    fn blocked(&self, now: f64) -> Option<(f64, Span)> {
        let refused = self.refused.filter(|r| r.0 > self.answered && r.1 > now).map(|r| (r.1, r.2));
        refused.or(self.gauges.iter().filter(|g| g.used >= 100.0 && g.back > now).max_by(|a, b| a.back.total_cmp(&b.back)).map(|g| (g.back, g.span)))
    }

    fn turn(&mut self, now: f64, warns: bool, back: bool) -> Option<(Step, Gauge)> {
        if let Some((until, span)) = self.blocked(now) {
            if (self.held - until).abs() < 90.0 { return None; }
            if !warns && !back { return None; }
            self.held = until;
            for g in &mut self.gauges { if g.used >= 80.0 { g.told = 95; } }
            return warns.then(|| (Step::Blocked, Gauge::new(span, 100.0, until, now)));
        }
        let held = std::mem::take(&mut self.held);
        if held > 0.0 && held <= now && now - held < 3600.0 && back { return Some((Step::Back, Gauge::new(Span::Hours, 0.0, 0.0, now))); }
        if !warns { return None; }
        let level = |g: &Gauge| if g.used >= 95.0 { 95 } else if g.used >= 80.0 { 80 } else { 0 };
        let worst = self.gauges.iter().filter(|g| level(g) > g.told).max_by(|a, b| a.used.total_cmp(&b.used)).cloned()?;
        for g in &mut self.gauges { g.told = g.told.max(level(g)); }
        Some((Step::Near(level(&worst)), worst))
    }
}

impl Book {
    fn load() -> Book {
        let mut book = Book::default();
        let Some(kept) = std::fs::read_to_string(folder().join("limites.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return book };
        for (side, one) in book.sides.iter_mut().zip(kept.as_array().into_iter().flatten()) {
            let n = |v: &Value, k: &str| v[k].as_f64().unwrap_or(0.0);
            let span = |v: &Value| Span::from(v["span"].as_u64().unwrap_or(0));
            side.gauges = one["gauges"].as_array().into_iter().flatten().map(|g| Gauge { only: text(g, "only").into(), told: n(g, "told") as u32, ..Gauge::new(span(g), n(g, "used"), n(g, "back"), n(g, "seen")) }).collect();
            side.refused = one["refused"].is_object().then(|| (n(&one["refused"], "at"), n(&one["refused"], "until"), span(&one["refused"])));
            (side.answered, side.held) = (n(one, "answered"), n(one, "held"));
        }
        book
    }

    fn save(&self) {
        let sides: Vec<Value> = self.sides.iter().map(|s| json!({
            "gauges": s.gauges.iter().map(|g| json!({ "span": g.span.code(), "only": g.only, "used": g.used, "back": g.back, "seen": g.seen, "told": g.told })).collect::<Vec<_>>(),
            "refused": s.refused.map(|r| json!({ "at": r.0, "until": r.1, "span": r.2.code() })), "answered": s.answered, "held": s.held,
        })).collect();
        let fresh = folder().join("limites.json.new");
        if std::fs::write(&fresh, Value::Array(sides).to_string()).is_ok() { let _ = std::fs::rename(fresh, folder().join("limites.json")); }
    }

    fn told(&self, now: f64) -> Vec<Limit> {
        FOLLOWED.iter().map(|b| (b, &self.sides[*b])).filter(|(_, s)| !s.gauges.is_empty() || s.blocked(now).is_some()).map(|(b, s)| {
            let mut gauges = s.gauges.clone();
            let blocked = s.blocked(now);
            if let Some((until, span)) = blocked { match gauges.iter_mut().find(|g| g.span == span) { Some(g) => (g.used, g.back) = (100.0, until), None => gauges.push(Gauge::new(span, 100.0, until, now)) } }
            gauges.sort_by_key(|g| (g.span.code(), g.only.clone()));
            Limit { brand: *b as u8, gauges, blocked }
        }).collect()
    }
}

fn percent(label: &str) -> Option<(&str, f64, &str)> {
    let at = label.find('%')?;
    let before = label[..at].trim_end();
    let from = before.rfind(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').map_or(0, |i| i + before[i..].chars().next().map_or(1, char::len_utf8));
    Some((&label[..from], before[from..].replace(',', ".").parse().ok()?, &label[at + 1..]))
}

fn claude_gauge(label: &str, now: f64) -> Option<Gauge> {
    let label = label.replace(['\u{a0}', '\u{202f}'], " ");
    let (named, used, tail) = percent(&label)?;
    let span = if HOURS.iter().any(|h| named.contains(h)) { Span::Hours } else if WEEKS.iter().any(|w| named.contains(w)) { Span::Week } else { return None };
    let only = named.split_once('·').map(|p| p.1.trim().trim_end_matches([':', '：', ' ', ',']).to_string()).filter(|o| !EVERYTHING.iter().any(|e| o.starts_with(e))).unwrap_or_default();
    Some(Gauge { only, ..Gauge::new(span, used, returning(tail, now), now) })
}

fn returning(tail: &str, now: f64) -> f64 {
    let sane = |at: f64| if at > now && at < now + 8.0 * 86400.0 { at } else { 0.0 };
    let digits = |t: &str| t.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<f64>().ok();
    if let Some(colon) = tail.char_indices().find(|(i, c)| *c == ':' && tail[..*i].ends_with(|c: char| c.is_ascii_digit()) && tail[i + 1..].starts_with(|c: char| c.is_ascii_digit())).map(|p| p.0) {
        let from = tail[..colon].rfind(|c: char| !c.is_ascii_digit()).map_or(0, |i| i + tail[i..].chars().next().map_or(1, char::len_utf8));
        let (Ok(mut hour), Some(minute)) = (tail[from..colon].parse::<f64>(), digits(&tail[colon + 1..])) else { return 0.0 };
        let low = tail.to_lowercase();
        if ["pm", "p.m", "p. m", "오후", "午後", "下午"].iter().any(|p| low.contains(p)) { if hour < 12.0 { hour += 12.0; } } else if hour == 12.0 && ["am", "a.m", "a. m", "오전", "午前", "上午"].iter().any(|p| low.contains(p)) { hour = 0.0; }
        let words: Vec<&str> = tail.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
        let today = local_day(now);
        let named = |ahead: &i32| TONGUES.iter().any(|t| ["ddd", "dddd"].iter().any(|p| words.contains(&format(today + ahead, p, t).trim_end_matches('.'))));
        let at = |ahead: i32| start_of(today + ahead) + hour * 3600.0 + minute * 60.0;
        return sane(match (0..7).find(named) { Some(0) if at(0) <= now => at(7), Some(d) => at(d), None if at(0) <= now => at(1), None => at(0) });
    }
    let mut left = 0.0;
    let mut rest = tail;
    while let Some(i) = rest.find(|c: char| c.is_ascii_digit()) {
        let count = digits(&rest[i..]).unwrap_or(0.0);
        rest = rest[i..].trim_start_matches(|c: char| c.is_ascii_digit());
        let unit = rest.trim_start().to_lowercase();
        let is = |all: &[&str]| all.iter().any(|u| unit.starts_with(u));
        left += count * if is(&["hari"]) { 86400.0 } else if is(&["h", "st", "ore", "ora", "時", "시", "小时", "小時", "jam", "घ"]) { 3600.0 } else if is(&["m", "分", "분", "मि"]) { 60.0 } else if is(&["d", "j", "t", "g", "日", "일", "天", "दि"]) { 86400.0 } else { return 0.0 };
    }
    sane(now + left)
}

fn codex_gauges(line: &str) -> Vec<Gauge> {
    let Ok(event) = serde_json::from_str::<Value>(line) else { return Vec::new() };
    let load = &event["payload"];
    let rates = if load["rate_limits"].is_object() { &load["rate_limits"] } else { &load["info"]["rate_limits"] };
    if !matches!(text(rates, "limit_id"), "" | "codex") { return Vec::new(); }
    let Some(seen) = moment(text(&event, "timestamp")) else { return Vec::new() };
    ["primary", "secondary"].iter().filter_map(|k| {
        let one = &rates[*k];
        let back = one["resets_at"].as_f64().or(one["resets_in_seconds"].as_f64().map(|s| seen + s)).unwrap_or(0.0);
        Some(Gauge::new(Span::of(one["window_minutes"].as_f64()?), one["used_percent"].as_f64()?, back, seen))
    }).collect()
}

fn refusal(line: &str) -> Option<(f64, f64, Span)> {
    let event: Value = serde_json::from_str(line).ok()?;
    let quota = &event["quotaLimits"];
    if event["isApiErrorMessage"] != true || text(quota, "status") != "rejected" { return None; }
    Some((moment(text(&event, "timestamp"))?, quota["resetsAt"].as_f64()?, if text(quota, "rateLimitType").starts_with("five") { Span::Hours } else { Span::Week }))
}

fn reply(line: &str) -> Option<f64> {
    if !line.contains("\"assistant\"") || !line.contains("\"model\":\"claude") { return None; }
    let event: Value = serde_json::from_str(line).ok()?;
    (text(&event, "type") == "assistant" && text(&event["message"], "model").starts_with("claude") && event["isApiErrorMessage"] != true).then(|| moment(text(&event, "timestamp")))?
}

fn read_claude(files: &[Found], side: &mut Side) {
    for file in files {
        let Ok(tail) = read_shared(&file.path, TAIL) else { continue };
        for r in tail.lines().filter(|l| l.contains("\"quotaLimits\"")).filter_map(refusal) { if side.refused.is_none_or(|o| r.0 > o.0) { side.refused = Some(r); } }
        if let Some(at) = tail.lines().rev().find_map(reply) { side.answered = side.answered.max(at); }
    }
}

fn read_codex(files: &[Found], side: &mut Side) {
    for file in files {
        let Ok(tail) = read_shared(&file.path, TAIL) else { continue };
        for g in tail.lines().rev().filter(|l| l.contains("\"rate_limits\"")).map(codex_gauges).find(|g| !g.is_empty()).unwrap_or_default() { side.learn(g); }
    }
}

#[derive(Default)]
struct Eye { kept: Option<Node> }

impl Eye {
    fn look<T>(&mut self, uia: &Uia, window: win::Handle, kind: UIA_CONTROLTYPE_ID, tell: impl Fn(&Node) -> Option<T>) -> Option<T> {
        if window == 0 { return None; }
        if self.kept.as_ref().and_then(|n| uia.again(n).ok()).is_none_or(|n| tell(&n).is_none()) { self.kept = uia.all(&uia.window(window).ok()?, Some(kind), false).ok()?.into_iter().find(|n| tell(n).is_some()); }
        let node = self.kept.as_ref()?;
        node.scroll_into_view();
        std::thread::sleep(Duration::from_millis(300));
        tell(&uia.again(node).ok()?)
    }
}

fn vibe_window() -> win::Handle { win::windows_of(&win::pids("vibe"), true).into_iter().find(|h| win::class(*h) == "Chrome_WidgetWin_1" && win::resizable(*h)).unwrap_or(0) }

fn monthly(node: &Node) -> Option<f64> { let name = node.name.to_lowercase(); if name.contains('%') && MONTHS.iter().any(|m| name.contains(m)) { node.progress() } else { None } }

const HIDDEN: u32 = 0x0800_0000;
const PACE: Duration = Duration::from_secs(120);
const QUESTION: &str = r#"{"type":"control_request","request_id":"klaybou","request":{"subtype":"get_usage","skip_behaviors":true}}"#;

fn program() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let listed = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).filter(|p| p.is_absolute()).collect::<Vec<_>>()).unwrap_or_default();
    let inside = |folder: &PathBuf| [folder.join("claude.exe"), folder.join(r"node_modules\@anthropic-ai\claude-code\bin\claude.exe")];
    listed.iter().flat_map(inside).chain(var("APPDATA").iter().flat_map(|a| inside(&a.join("npm")))).chain(var("USERPROFILE").map(|h| h.join(r".local\bin\claude.exe"))).find(|p| p.is_file())
}

fn ask_claude() -> Option<Vec<Gauge>> {
    let mut order = Command::new(program()?);
    for (name, _) in std::env::vars_os() { if name.to_str().is_some_and(|n| n.starts_with("CLAUDE") || n.starts_with("ANTHROPIC")) { order.env_remove(name); } }
    order.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--no-session-persistence", "--setting-sources", "", "--strict-mcp-config"]);
    let mut run = order.current_dir(folder()).creation_flags(HIDDEN).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let (mut asks, answers) = (run.stdin.take()?, run.stdout.take()?);
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || { if let Some(line) = BufReader::new(answers).lines().map_while(Result::ok).find(|l| l.contains("\"control_response\"")) { let _ = tell.send(line); } });
    let found = writeln!(asks, "{QUESTION}").and_then(|_| asks.flush()).ok().and_then(|_| told.recv_timeout(Duration::from_secs(20)).ok());
    drop(asks);
    let since = Instant::now();
    while run.try_wait().is_ok_and(|s| s.is_none()) {
        if since.elapsed() > Duration::from_secs(4) { let _ = run.kill(); let _ = run.wait(); break; }
        std::thread::sleep(Duration::from_millis(50));
    }
    answered(&found?, now())
}

fn answered(line: &str, seen: f64) -> Option<Vec<Gauge>> {
    let answer: Value = serde_json::from_str(line).ok()?;
    let rates = &answer["response"]["response"]["rate_limits"];
    let back = |v: &Value| moment(text(v, "resets_at")).unwrap_or(0.0);
    let mut all: Vec<Gauge> = rates["limits"].as_array().into_iter().flatten().filter_map(|l| {
        let span = match text(l, "group") { "session" => Span::Hours, "weekly" => Span::Week, _ => return None };
        Some(Gauge { only: text(&l["scope"]["model"], "display_name").into(), ..Gauge::new(span, l["percent"].as_f64()?, back(l), seen) })
    }).collect();
    if all.is_empty() { all = [("five_hour", Span::Hours), ("seven_day", Span::Week)].into_iter().filter_map(|(k, span)| Some(Gauge::new(span, rates[k]["utilization"].as_f64()?, back(&rates[k]), seen))).collect(); }
    (!all.is_empty()).then_some(all)
}

struct Reader { book: Book, claude: Eye, vibe: Eye, since: [f64; 2], asked: Option<Instant>, answers: bool }

impl Reader {
    fn new() -> Reader { let start = now(); Reader { book: Book::load(), claude: Eye::default(), vibe: Eye::default(), since: [start - 86400.0, start - 8.0 * 86400.0], asked: None, answers: false } }

    fn read(&mut self, uia: Option<&Uia>, s: &Settings) {
        let start = now();
        if followed(s, 0) {
            read_claude(&usage::files(&usage::root(&crate::sessions::home()), self.since[0]), &mut self.book.sides[0]);
            if self.asked.is_none_or(|a| a.elapsed() >= if self.answers { PACE } else { 5 * PACE }) {
                self.asked = Some(Instant::now());
                let found = ask_claude();
                self.answers = found.is_some();
                if let Some(all) = found {
                    self.book.sides[0].gauges.retain(|g| all.iter().any(|f| f.span == g.span && f.only == g.only));
                    for g in all { self.book.sides[0].learn(g); }
                }
            }
            if self.answers { self.claude = Eye::default(); }
            else if let Some(g) = uia.and_then(|u| self.claude.look(u, claude_app::main_window(), UIA_ButtonControlTypeId, |n| claude_gauge(&n.name, now()))) { self.book.sides[0].learn(g); }
            self.since[0] = start - 2.0;
        }
        if followed(s, 1) && codex::present() {
            let files: Vec<Found> = codex::files(false).into_iter().filter(|f| f.changed >= self.since[1]).collect();
            read_codex(&files[files.len().saturating_sub(40)..], &mut self.book.sides[1]);
            self.since[1] = start - 2.0;
        }
        if followed(s, 3) && crate::vibe::present() {
            if let Some(used) = uia.and_then(|u| self.vibe.look(u, vibe_window(), UIA_ProgressBarControlTypeId, monthly)) { self.book.sides[3].learn(Gauge::new(Span::Month, used, 0.0, now())); }
        }
    }

    fn turn(&mut self, s: &Settings) -> Vec<Notice> {
        let at = now();
        FOLLOWED.into_iter().filter_map(|b| {
            self.book.sides[b].settle(at);
            if !followed(s, b) { return None; }
            self.book.sides[b].turn(at, s.yes(key(b, "warns")), s.yes(key(b, "back"))).map(|(step, gauge)| Notice { brand: b as u8, step, gauge })
        }).collect()
    }
}

pub fn watch(shared: Arc<RwLock<Settings>>, tell: impl Fn(Vec<Limit>, Vec<Notice>) -> bool + Send + 'static) {
    std::thread::spawn(move || {
        let _com = Com::start();
        let uia = Uia::new().ok();
        let mut reader = Reader::new();
        let mut before = reader.book.sides.clone();
        let mut told = reader.book.told(now());
        if !tell(told.clone(), Vec::new()) { return; }
        let (mut wants, mut looked) = (String::new(), None::<Instant>);
        loop {
            let s = shared.read().unwrap().with(&[]);
            let asked = FOLLOWED.iter().map(|b| if followed(&s, *b) { '1' } else { '0' }).collect::<String>();
            if asked != wants || looked.is_none_or(|l| l.elapsed() > Duration::from_secs(30)) { reader.read(uia.as_ref(), &s); (wants, looked) = (asked, Some(Instant::now())); }
            let notices = reader.turn(&s);
            if reader.book.sides != before { before = reader.book.sides.clone(); reader.book.save(); }
            let fresh = reader.book.told(now());
            if (fresh != told || !notices.is_empty()) && !tell(fresh.clone(), notices) { return; }
            told = fresh;
            std::thread::sleep(Duration::from_secs(3));
        }
    });
}

pub fn look_once() {
    let _com = Com::start();
    let uia = Uia::new().ok();
    let mut reader = Reader::new();
    reader.book = Book::default();
    let start = Instant::now();
    reader.read(uia.as_ref(), &Settings::load());
    println!("{} ms", start.elapsed().as_millis());
    for l in reader.book.told(now()) { println!("{} bloque {:?}", KEYS[l.brand as usize], l.blocked); for g in &l.gauges { println!("  {:?} {} {:.2} % repart {} vu {}", g.span, g.only, g.used, crate::dates::clock(g.back, "fr"), crate::dates::clock(g.seen, "fr")); } }
    let start = Instant::now();
    reader.read(uia.as_ref(), &Settings::load());
    println!("deuxieme lecture {} ms", start.elapsed().as_millis());
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: f64 = 86400.0;

    fn near(used: f64, back: f64, seen: f64) -> Gauge { Gauge::new(Span::Week, used, back, seen) }

    #[test]
    fn reads_the_claude_button() {
        let start = now();
        let g = claude_gauge("Utilisation\u{a0}: Hebdomadaire · tous les modèles\u{a0}: 59\u{a0}% et Réinitialisation le lun. 17:00", start).unwrap();
        assert_eq!((g.span, g.used, g.only.as_str()), (Span::Week, 59.0, ""));
        assert!(g.back > start && g.back <= start + 7.0 * DAY);
        assert_eq!((format(local_day(g.back), "ddd", "fr").as_str(), crate::dates::clock(g.back, "fr").as_str()), ("lun.", "17 h"));
        let g = claude_gauge("Usage: 5-hour limit: 82% and Resets in 1h 17m", start).unwrap();
        assert_eq!((g.span, g.used), (Span::Hours, 82.0));
        assert!((g.back - start - 4620.0).abs() < 1.0);
        let g = claude_gauge("Usage: Weekly · Fable: 7% and Resets Mon 5:00 PM", start).unwrap();
        assert_eq!((g.only.as_str(), format(local_day(g.back), "ddd", "en").as_str(), crate::dates::clock(g.back, "fr").as_str()), ("Fable", "Mon", "17 h"));
        assert_eq!(claude_gauge("Contexte 214,2 k / 1 M (21%)", start), None);
    }

    #[test]
    fn reads_the_answer_of_claude_code() {
        let line = r#"{"type":"control_response","response":{"subtype":"success","response":{"rate_limits":{"five_hour":{"utilization":17,"resets_at":"2026-12-30T22:20:00+00:00"},"limits":[{"kind":"session","group":"session","percent":17,"resets_at":"2026-12-30T22:20:00+00:00","scope":null},{"kind":"weekly_scoped","group":"weekly","percent":5,"resets_at":"2027-01-04T16:00:00+00:00","scope":{"model":{"display_name":"Fable"}}}]}}}}"#;
        let all = answered(line, 7.0).unwrap();
        assert_eq!(all.iter().map(|g| (g.span, g.only.as_str(), g.used, g.back)).collect::<Vec<_>>(), [(Span::Hours, "", 17.0, 1798669200.0), (Span::Week, "Fable", 5.0, 1799078400.0)]);
        assert_eq!(answered(&line.replace("limits\":[", "autre\":["), 7.0).unwrap().len(), 1);
        assert_eq!(answered(r#"{"response":{"response":{"rate_limits":null}}}"#, 7.0), None);
    }

    #[test]
    fn reads_codex() {
        let line = r#"{"timestamp":"2026-12-30T16:22:55.848Z","payload":{"rate_limits":{"limit_id":"codex","primary":{"used_percent":62.0,"window_minutes":300,"resets_at":1798657642},"secondary":{"used_percent":14.0,"window_minutes":10080,"resets_at":1799205231}}}}"#;
        let all = codex_gauges(line);
        assert_eq!(all.iter().map(|g| (g.span, g.used, g.back)).collect::<Vec<_>>(), [(Span::Hours, 62.0, 1798657642.0), (Span::Week, 14.0, 1799205231.0)]);
        assert!(codex_gauges(&line.replace("\"codex\"", "\"autre\"")).is_empty());
    }

    #[test]
    fn warns_once_per_level() {
        let mut s = Side::default();
        s.learn(near(59.0, 5.0 * DAY, 1.0));
        assert_eq!(s.turn(1.0, true, true), None);
        s.learn(near(81.0, 5.0 * DAY, 2.0));
        assert_eq!(s.turn(2.0, true, true).map(|t| t.0), Some(Step::Near(80)));
        s.learn(near(84.0, 5.0 * DAY, 3.0));
        assert_eq!(s.turn(3.0, true, true), None);
        s.learn(near(96.0, 5.0 * DAY, 4.0));
        assert_eq!(s.turn(4.0, true, true).map(|t| t.0), Some(Step::Near(95)));
        assert_eq!(s.turn(5.0, true, true), None);
        s.settle(5.0 * DAY);
        assert_eq!(s.gauges[0].used, 0.0);
        s.learn(near(85.0, 12.0 * DAY, 6.0 * DAY));
        assert_eq!(s.turn(6.0 * DAY, true, true).map(|t| t.0), Some(Step::Near(80)));
    }

    #[test]
    fn follows_a_block_until_it_ends() {
        let mut s = Side { refused: Some((10.0, 5000.0, Span::Hours)), ..Default::default() };
        assert_eq!(s.turn(20.0, true, true).map(|t| t.0), Some(Step::Blocked));
        assert_eq!(s.turn(30.0, true, true), None);
        assert_eq!(s.turn(5001.0, true, true).map(|t| t.0), Some(Step::Back));
        assert_eq!(s.turn(5002.0, true, true), None);
        let mut s = Side { refused: Some((10.0, 5000.0, Span::Hours)), ..Default::default() };
        s.turn(20.0, true, true);
        s.answered = 40.0;
        assert_eq!((s.blocked(50.0), s.turn(50.0, true, true)), (None, None));
        let mut s = Side { refused: Some((10.0, 5000.0, Span::Hours)), ..Default::default() };
        s.turn(20.0, true, true);
        assert_eq!(s.turn(5000.0 + 2.0 * 3600.0, true, true), None);
    }

    #[test]
    fn reads_a_refusal() {
        let line = r#"{"type":"assistant","timestamp":"2026-11-30T11:29:19.327Z","isApiErrorMessage":true,"message":{"model":"<synthetic>"},"quotaLimits":{"status":"rejected","resetsAt":1796054400,"rateLimitType":"seven_day"}}"#;
        assert_eq!(refusal(line).map(|r| (r.1, r.2)), Some((1796054400.0, Span::Week)));
        assert_eq!(reply(line), None);
        assert!(reply(r#"{"type":"assistant","timestamp":"2026-11-30T11:30:19.327Z","message":{"model":"claude-opus-5-6"}}"#).is_some());
    }
}

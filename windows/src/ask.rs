use crate::changes;
use crate::say::Say;
use crate::sessions::{now, text, Session};
use serde_json::{Map, Value};
use std::sync::{Arc, Mutex};

const TOO_FAST: f64 = 0.8;
const MOST_SHOWN: usize = 20000;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Question { pub text: String, pub several: bool, pub options: Vec<(String, String)> }

impl Question {
    pub fn read(input: &Value) -> Vec<Question> {
        let mut all = Vec::new();
        for asked in input.get("questions").and_then(Value::as_array).into_iter().flatten().filter(|q| q.is_object()) {
            let several = match asked.get("multiSelect") { Some(Value::Bool(b)) => *b, Some(Value::String(s)) => s.eq_ignore_ascii_case("true"), _ => false };
            let options: Vec<_> = asked.get("options").and_then(Value::as_array).into_iter().flatten().filter(|o| o.is_object()).map(|o| (text(o, "label").to_string(), text(o, "description").to_string())).collect();
            let question = Question { text: text(asked, "question").into(), several, options };
            if question.text.is_empty() || question.options.is_empty() { return Vec::new(); }
            all.push(question);
        }
        all
    }
}

#[derive(Clone, Default, Debug)]
pub struct Sending { pub status: String, pub busy: bool, pub sent: bool }

pub type Shared = Arc<Mutex<Sending>>;

#[derive(Clone, Debug)]
pub struct Ask {
    pub session: Session,
    pub answers: Vec<Vec<usize>>,
    pub picked: Vec<usize>,
    pub sending: Shared,
    shown: f64,
}

impl Ask {
    pub fn new(session: Session) -> Ask { Ask { session, answers: Vec::new(), picked: Vec::new(), sending: Shared::default(), shown: now() } }

    pub fn state(&self) -> Sending { self.sending.lock().unwrap().clone() }
    pub fn questions(&self) -> &[Question] { &self.session.questions }
    pub fn complete(&self) -> bool { self.answers.len() >= self.questions().len() }
    pub fn current(&self) -> &Question { &self.questions()[self.answers.len().min(self.questions().len() - 1)] }
    pub fn ready(&self) -> bool { !self.state().busy && !self.complete() && now() - self.shown > TOO_FAST }
    pub fn key(&self) -> String { let s = self.state(); format!("{}|{:?}|{:?}|{}{}", self.session.ask_id, self.answers, self.picked, s.busy, s.status) }

    pub fn pick(&mut self, option: usize) {
        if self.state().busy || self.complete() || option >= self.current().options.len() { return; }
        if !self.current().several { self.give(vec![option]); return; }
        match self.picked.iter().position(|p| *p == option) { Some(i) => { self.picked.remove(i); } None => { self.picked.push(option); self.picked.sort_unstable(); } }
    }

    pub fn confirm(&mut self) { if !self.state().busy && !self.complete() && !self.picked.is_empty() { let picked = std::mem::take(&mut self.picked); self.give(picked); } }
    pub fn skip(&mut self) { if !self.state().busy && !self.complete() { self.give(Vec::new()); } }

    pub fn back(&mut self) {
        if self.state().busy || self.answers.pop().is_none() { return; }
        self.sending.lock().unwrap().status.clear();
        self.picked.clear();
    }

    fn give(&mut self, options: Vec<usize>) { self.answers.push(options); self.shown = now(); self.picked.clear(); }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Request {
    pub id: String,
    pub title: String,
    pub about: String,
    pub body: String,
    pub proofs: Vec<String>,
    pub whole: bool,
    pub ambiguous: bool,
    pub rivals: Vec<Request>,
    pub compared: bool,
}

fn flag(input: &Value, key: &str) -> bool { match input.get(key) { Some(Value::Bool(b)) => *b, Some(Value::String(s)) => s.eq_ignore_ascii_case("true"), _ => false } }

fn last(path: &str) -> String { path.rsplit(['/', '\\']).next().unwrap_or("").into() }

fn plain(text: &str) -> String { text.chars().filter(|c| !c.is_whitespace()).collect() }

impl Request {
    pub fn complete(&self) -> bool { !self.ambiguous && !self.proofs.is_empty() && self.body.chars().count() <= MOST_SHOWN }

    pub fn shown(&self) -> String { if self.body.chars().count() <= MOST_SHOWN { self.body.clone() } else { self.body.chars().take(MOST_SHOWN).collect::<String>() + "…" } }

    pub fn read(id: &str, tool: &str, input: &Value, say: &Say) -> Request {
        let mut r = Request { id: id.into(), ..Default::default() };
        let get = |k: &str| text(input, k).to_string();
        let file = get("file_path") + &get("notebook_path");
        if !get("command").is_empty() {
            r.title = say.it("Lancer cette commande ?").into();
            r.about = get("description");
            r.body = get("command");
            r.proofs.push(get("command"));
            r.whole = true;
        } else if !file.is_empty() {
            let writes = ["Edit", "Write", "MultiEdit", "NotebookEdit"].contains(&tool);
            r.title = say.it(if writes { "Modifier ce fichier ?" } else { "Lire ce fichier ?" }).into();
            r.about = file.clone();
            if flag(input, "replace_all") { r.about += &format!(" · {}", say.it("partout dans le fichier")); }
            r.compared = tool == "Edit" || tool == "Write" && input.get("content").is_some();
            r.body = if tool == "Edit" { changes::between(&get("old_string"), &get("new_string"), say).join("\n") }
                else if r.compared { changes::between(&changes::on_disk(&file), &get("content"), say).join("\n") }
                else if writes { others(input, &["file_path", "notebook_path"]) } else { String::new() };
            r.proofs.push(last(&file));
        } else {
            r.title = say.with("Utiliser {0} ?", &[&named(tool)]);
            r.body = others(input, &[]);
            if !get("url").is_empty() { r.proofs.push(get("url")); }
            r.whole = true;
        }
        r.about = visible(&r.about);
        r.body = visible(&r.body);
        r
    }

    pub fn from_codex(id: &str, tool: &str, input: &Value, say: &Say) -> Request {
        let mut r = Request::read(id, tool, input, say);
        if tool == "apply_patch" {
            let patch = text(input, "command").replace("\r\n", "\n");
            let lines: Vec<&str> = patch.split('\n').filter(|l| !l.is_empty() && *l != "*** Begin Patch" && *l != "*** End Patch").collect();
            let after = |l: &str| l.split_once(": ").map(|p| p.1).unwrap_or(l).to_string();
            r.title = say.it("Modifier ce fichier ?").into();
            r.about = visible(&lines.iter().filter(|l| l.starts_with("*** ")).map(|l| after(l)).collect::<Vec<_>>().join(", "));
            r.compared = true;
            r.body = visible(&lines.iter().map(|l| {
                if l.starts_with("*** ") { format!("= {}", after(l)) } else if let Some(rest) = l.strip_prefix("@@") { format!("= {}", rest.trim()) }
                else if l.starts_with(['+', '-']) { format!("{} {}", &l[..1], &l[1..]) } else { format!("  {}", l.strip_prefix(' ').unwrap_or(l)) }
            }).collect::<Vec<_>>().join("\n"));
        }
        r.proofs.push(id.into());
        r
    }

    pub fn same(shown: &str, proof: &str) -> bool {
        let shown = plain(shown);
        let lines: Vec<String> = proof.trim().split('\n').map(plain).collect();
        let bare = lines.concat();
        shown == bare || shown == format!("${bare}") || lines.len() > 1 && shown == lines.iter().enumerate().map(|(i, l)| format!("{}{l}", i + 1)).collect::<String>()
    }

    pub fn names(words: &[String], file: &str) -> bool {
        let edge = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || "_.-".contains(c));
        let within = |all: &str| all.match_indices(file).any(|(i, _)| edge(all[..i].chars().next_back()) && edge(all[i + file.len()..].chars().next()));
        within(&words.concat()) || within(&words.join(" "))
    }
}

fn named(tool: &str) -> String {
    let parts: Vec<&str> = tool.split("__").filter(|p| !p.is_empty()).collect();
    if parts.len() > 2 && parts[0] == "mcp" { format!("{} ({})", parts[parts.len() - 1], parts[1]) } else { tool.into() }
}

fn others(input: &Value, known: &[&str]) -> String {
    let none = Map::new();
    let left: Vec<_> = input.as_object().unwrap_or(&none).iter().filter(|(k, _)| !known.contains(&k.as_str())).collect();
    if let [(_, Value::String(only))] = left[..] { return only.clone(); }
    left.iter().map(|(k, v)| format!("{k} : {}", flat(v))).collect::<Vec<_>>().join("\n")
}

fn flat(value: &Value) -> String {
    match value {
        Value::Object(map) => format!("{{ {} }}", map.iter().map(|(k, v)| format!("{k} : {}", flat(v))).collect::<Vec<_>>().join(", ")),
        Value::Array(list) => format!("[ {} ]", list.iter().map(flat).collect::<Vec<_>>().join(", ")),
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(b) => if *b { "True".into() } else { "False".into() },
        other => other.to_string(),
    }
}

pub fn hides(c: char) -> bool { c.is_control() || matches!(c as u32, 0xAD | 0x600..=0x605 | 0x61C | 0x6DD | 0x70F | 0x180E | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB | 0x1D173..=0x1D17A | 0xE0001..=0xE007F) }

fn visible(source: &str) -> String {
    let mut shown = String::new();
    for c in source.replace("\r\n", "\n").chars() { if c != '\n' && c != '\t' && hides(c) { shown += &format!("[U+{:04X}]", c as u32); } else { shown.push(c); } }
    shown
}

#[derive(Clone, Debug)]
pub struct Permit { pub session: Session, pub request: Request, pub sending: Shared, shown: f64 }

impl Permit {
    pub fn new(session: Session, request: Request) -> Permit { Permit { session, request, sending: Shared::default(), shown: now() } }
    pub fn state(&self) -> Sending { self.sending.lock().unwrap().clone() }
    pub fn key(&self) -> String { let s = self.state(); format!("{}|{}{}", self.request.id, s.busy, s.status) }
    pub fn ready(&self) -> bool { let s = self.state(); !s.busy && !s.sent && now() - self.shown > TOO_FAST }
}

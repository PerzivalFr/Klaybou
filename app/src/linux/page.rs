use crate::ask::{Ask, Permit, Question, Request};
use crate::fault::Result;
use crate::labels;
use crate::log::log;
use crate::sessions::Session;
use std::cell::Cell;

pub type Problem = Option<&'static str>;

pub const BUTTON: u32 = 43;
pub const LINK: u32 = 88;
pub const DOCUMENT: u32 = 95;
pub const STATIC: u32 = 116;
pub const TOGGLES: [u32; 3] = [7, 44, 62];

const CARD: &str = "epitaxy-approval-card";
const UNSEEN: Problem = Some("L'app Claude ne montre pas cette demande. Ouvre la session pour répondre.");
const ELSEWHERE: Problem = Some("L'app Claude n'a pas affiché cette session.");
const LOST: Problem = Some("Ta réponse n'est pas partie. Réessaie ou ouvre la session.");

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Area { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct State { pub enabled: bool, pub on: bool }

pub trait Tree {
    type Node: Clone + PartialEq;
    fn windows(&self) -> Vec<Self::Node>;
    fn all(&self, inside: &Self::Node, roles: &[u32]) -> Result<Vec<Self::Node>>;
    fn children(&self, of: &Self::Node) -> Result<Vec<Self::Node>>;
    fn parent(&self, of: &Self::Node) -> Result<Option<Self::Node>>;
    fn name(&self, of: &Self::Node) -> Result<String>;
    fn attribute(&self, of: &Self::Node, key: &str) -> Result<String>;
    fn state(&self, of: &Self::Node) -> Result<State>;
    fn area(&self, of: &Self::Node) -> Result<Area>;
    fn address(&self, link: &Self::Node) -> Result<String>;
    fn location(&self, page: &Self::Node) -> Result<String>;
    fn press(&self, node: &Self::Node) -> Result<bool>;
    fn open(&self, link: &str);
    fn clock(&self) -> u64;
    fn rest(&self, ms: u64);
}

pub struct Page<T: Tree> { pub tree: T, mute: Cell<bool> }

fn bare(text: &str) -> String { text.chars().filter(|c| !c.is_whitespace() && !"*_`".contains(*c)).collect() }

fn solid(text: &str) -> String { text.chars().filter(|c| !c.is_whitespace()).collect() }

fn identity(text: &str) -> Option<String> {
    let id: String = text.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
    ["local_", "session_", "cse_"].iter().any(|p| id.strip_prefix(p).is_some_and(|r| !r.is_empty())).then_some(id)
}

pub fn told(address: &str) -> Option<String> { address.split('/').skip(1).find_map(identity).or_else(|| address.split("session=").nth(1).and_then(identity)) }

fn called(name: &str, names: &[&str]) -> bool { names.iter().any(|n| name.strip_prefix(n).is_some_and(|r| r.is_empty() || r.starts_with(' '))) }

fn titled(title: &str, name: &str) -> bool { !name.is_empty() && title.strip_prefix(name).is_some_and(|r| [" — ", " – ", " - "].iter().any(|d| r.starts_with(d))) }

fn short(s: &Session) -> &str { s.id.get(..8).unwrap_or(&s.id) }

impl<T: Tree> Page<T> {
    pub fn new(tree: T) -> Page<T> { Page { tree, mute: Cell::new(false) } }

    fn until(&self, ms: u64, mut ready: impl FnMut() -> Result<bool>) -> bool {
        let since = self.tree.clock();
        loop {
            if ready().unwrap_or(false) { return true; }
            self.tree.rest(60);
            if self.tree.clock().saturating_sub(since) >= ms { return false; }
        }
    }

    pub fn decide(&self, permit: &Permit, allow: bool, asks: &dyn Fn() -> bool) -> Problem {
        log(&format!("{} asked for {}", if allow { "allow" } else { "deny" }, short(&permit.session)));
        if !permit.request.complete() { return UNSEEN; }
        if !self.navigate(&permit.session) { return ELSEWHERE; }
        let mut found = None;
        self.until(5000, || { found = self.choice(permit, allow)?; Ok(found.is_some()) });
        let Some(button) = found else { log("no matching permission card"); return UNSEEN };
        for attempt in 1..=3 {
            if !asks() {
                log(&format!("request no longer pending, try {attempt}"));
                return if attempt > 1 { None } else { UNSEEN };
            }
            let _ = self.tree.press(&button);
            if self.until(1800, || self.answered(permit, allow)) { log(&format!("permission answered, try {attempt}")); return None; }
            let same = Some(button.clone());
            match self.choices(permit, allow) {
                Ok(left) if left == [same.clone()] => {}
                Ok(left) if !left.contains(&same) && self.shows(&permit.session) => return None,
                _ => return LOST,
            }
        }
        LOST
    }

    fn answered(&self, permit: &Permit, allow: bool) -> Result<bool> {
        if !self.away(permit, allow)? { return Ok(false); }
        self.tree.rest(250);
        self.away(permit, allow)
    }

    fn away(&self, permit: &Permit, allow: bool) -> Result<bool> { Ok(self.showing(&permit.session)?.is_some() && self.choices(permit, allow)?.is_empty()) }

    pub fn choice(&self, permit: &Permit, allow: bool) -> Result<Option<T::Node>> {
        let mut all = self.choices(permit, allow)?;
        Ok(if all.len() == 1 { all.remove(0) } else { None })
    }

    fn choices(&self, permit: &Permit, allow: bool) -> Result<Vec<Option<T::Node>>> {
        let Some(page) = self.showing(&permit.session)? else { return Ok(Vec::new()) };
        let request = &permit.request;
        let (mut seen, mut found) = (Vec::new(), Vec::new());
        for deny in self.tree.all(&page, &[BUTTON])? {
            if !called(&self.tree.name(&deny)?, labels::DENY) { continue; }
            let Some(card) = self.card(&deny)? else { continue };
            if seen.contains(&card) { continue; }
            seen.push(card.clone());
            if !self.proves(&card, request)? || !request.whole && self.taken(&card, request)? { continue; }
            found.push(if allow { self.once(&card)? } else { Some(deny) });
        }
        Ok(found)
    }

    fn taken(&self, card: &T::Node, request: &Request) -> Result<bool> {
        for rival in request.rivals.iter().filter(|r| !r.proofs.is_empty()) { if self.proves(card, rival)? { return Ok(true); } }
        Ok(false)
    }

    fn once(&self, card: &T::Node) -> Result<Option<T::Node>> {
        let mut plain = None;
        for button in self.tree.all(card, &[BUTTON])? {
            if !self.tree.state(&button)?.enabled { continue; }
            let name = self.tree.name(&button)?;
            if called(&name, labels::ALLOW_ONCE) { return Ok(Some(button)); }
            if plain.is_none() && labels::ALLOW.contains(&name.as_str()) { plain = Some(button); }
        }
        Ok(plain)
    }

    fn card(&self, node: &T::Node) -> Result<Option<T::Node>> {
        let mut at = node.clone();
        for _ in 0..20 {
            if self.tree.attribute(&at, "class")?.contains(CARD) { return Ok(Some(at)); }
            match self.tree.parent(&at)? { Some(up) => at = up, None => break }
        }
        Ok(None)
    }

    fn proves(&self, card: &T::Node, request: &Request) -> Result<bool> {
        for proof in &request.proofs { if !if request.whole { self.shows_whole(card, proof)? } else { Request::names(&self.words(card)?, proof) } { return Ok(false); } }
        Ok(true)
    }

    fn shows_whole(&self, card: &T::Node, proof: &str) -> Result<bool> {
        let codes = self.codes(card)?;
        if codes.is_empty() { return Ok(proof.starts_with("http") && self.repeats(card, proof)?); }
        for code in &codes { if !Request::same(&self.words(code)?.concat(), proof) { return Ok(false); } }
        Ok(true)
    }

    fn codes(&self, node: &T::Node) -> Result<Vec<T::Node>> {
        let mut found = Vec::new();
        for child in self.tree.children(node)? {
            if self.tree.attribute(&child, "tag")? == "code" { found.push(child); } else { found.extend(self.codes(&child)?); }
        }
        Ok(found)
    }

    fn repeats(&self, node: &T::Node, proof: &str) -> Result<bool> {
        let text = self.words(node)?.concat();
        if Request::same(&text, proof) { return Ok(true); }
        if !solid(&text).contains(&solid(proof)) { return Ok(false); }
        for child in self.tree.children(node)? { if self.repeats(&child, proof)? { return Ok(true); } }
        Ok(false)
    }

    fn words(&self, node: &T::Node) -> Result<Vec<String>> { self.tree.all(node, &[STATIC])?.iter().map(|t| self.tree.name(t)).collect() }

    pub fn answer(&self, ask: &Ask) -> Problem {
        log(&format!("answer to {}, {} questions", short(&ask.session), ask.questions().len()));
        if !ask.complete() { return LOST; }
        if !self.navigate(&ask.session) { return ELSEWHERE; }
        let (session, questions) = (&ask.session, ask.questions());
        let mut i = 0;
        while i < questions.len() {
            let mut shown = None;
            self.until(5000, || { for k in i..questions.len() { if self.rows(session, &questions[k])?.is_some() { shown = Some(k); break; } } Ok(shown.is_some()) });
            let Some(k) = shown else { return Some("La question n'est plus affichée dans l'app Claude.") };
            i = k;
            let (question, answer) = (&questions[i], &ask.answers[i]);
            let mut done = Ok(false);
            for _ in 0..5 {
                done = if answer.is_empty() { self.skip(session, question) } else { self.give(session, question, answer) };
                if done.is_ok() { break; }
                self.tree.rest(200);
                if self.passed(session, question).unwrap_or(false) { done = Ok(true); break; }
            }
            if !matches!(done, Ok(true)) { return if answer.is_empty() { Some("La question n'a pas été passée. Réessaie ou ouvre la session.") } else { LOST }; }
            i += 1;
        }
        None
    }

    fn give(&self, session: &Session, question: &Question, answer: &[usize]) -> Result<bool> {
        let idle = self.corner(session, question)?;
        let mut begun = false;
        for k in 0..question.options.len() {
            let Some(rows) = self.rows(session, question)? else { break };
            let on = self.tree.state(&rows[k])?.on;
            let wanted = answer.contains(&k);
            begun |= on;
            if on == wanted { continue; }
            self.tree.press(&rows[k])?;
            self.until(1500, || Ok(match self.rows(session, question)? { Some(now) => self.tree.state(&now[k])?.on == wanted, None => true }));
        }
        if self.gone(session, question, 1200) { return Ok(true); }
        let mut next = None;
        if self.until(2500, || {
            next = self.corner(session, question)?;
            Ok(next.as_ref().is_some_and(|n| n.2 && !labels::SKIP.contains(&n.1.as_str()) && (begun || !idle.as_ref().is_some_and(|i| i.1 == n.1 && i.2))))
        }) { if let Some((button, name, _)) = next { log(&format!("button {name}")); self.tree.press(&button)?; } }
        Ok(self.gone(session, question, 4000))
    }

    fn skip(&self, session: &Session, question: &Question) -> Result<bool> {
        let mut skip = None;
        let is_skip = |name: &str| labels::SKIP.contains(&name);
        if !self.until(1200, || { skip = self.footer(session, question)?.into_iter().find(|b| is_skip(&b.1) && b.2); Ok(skip.is_some()) }) { log("no skip button"); return Ok(false); }
        if let Some(button) = skip { self.tree.press(&button.0)?; }
        if self.gone(session, question, 1200) { return Ok(true); }
        let mut send = None;
        if self.until(2500, || { send = self.corner(session, question)?; Ok(send.as_ref().is_some_and(|b| b.2 && !is_skip(&b.1))) }) { if let Some(button) = send { self.tree.press(&button.0)?; } }
        Ok(self.gone(session, question, 4000))
    }

    fn gone(&self, session: &Session, question: &Question, ms: u64) -> bool {
        self.until(ms, || {
            if !self.passed(session, question)? { return Ok(false); }
            self.tree.rest(250);
            self.passed(session, question)
        })
    }

    fn passed(&self, session: &Session, question: &Question) -> Result<bool> { Ok(self.showing(session)?.is_some() && self.rows(session, question)?.is_none()) }

    fn rows(&self, session: &Session, question: &Question) -> Result<Option<Vec<T::Node>>> {
        let Some(page) = self.showing(session)? else { return Ok(None) };
        let toggles = self.tree.all(&page, &TOGGLES)?.into_iter().map(|t| Ok((bare(&self.tree.name(&t)?), t))).collect::<Result<Vec<_>>>()?;
        Ok(question.options.iter().map(|(label, about)| { let whole = bare(&format!("{label}{about}")); toggles.iter().rev().find(|t| t.0 == whole).map(|t| t.1.clone()) }).collect())
    }

    fn corner(&self, session: &Session, question: &Question) -> Result<Option<(T::Node, String, bool)>> { Ok(self.footer(session, question)?.into_iter().max_by_key(|b| b.3).map(|b| (b.0, b.1, b.2))) }

    fn footer(&self, session: &Session, question: &Question) -> Result<Vec<(T::Node, String, bool, i32)>> {
        let (Some(page), Some(rows)) = (self.showing(session)?, self.rows(session, question)?) else { return Ok(Vec::new()) };
        let Some(last) = rows.last() else { return Ok(Vec::new()) };
        let last = self.tree.area(last)?;
        let mut found = Vec::new();
        for button in self.tree.all(&page, &[BUTTON])? {
            let a = self.tree.area(&button)?;
            if a.top < last.bottom - 2 || a.top >= last.bottom + 140 || a.left <= last.left - 5 || a.right >= last.right + 20 { continue; }
            found.push((button.clone(), self.tree.name(&button)?, self.tree.state(&button)?.enabled, a.bottom + a.right));
        }
        Ok(found)
    }

    fn navigate(&self, session: &Session) -> bool {
        if self.shows(session) { return true; }
        for link in self.links(session).unwrap_or_default() {
            if self.tree.press(&link).is_ok() && self.until(3000, || Ok(self.showing(session)?.is_some())) { return true; }
        }
        let Some(link) = &session.link else { return false };
        log("session opened by its link");
        self.tree.open(link);
        self.until(6000, || Ok(self.showing(session)?.is_some()))
    }

    fn links(&self, session: &Session) -> Result<Vec<T::Node>> {
        let own = session.link.as_deref().and_then(told);
        let mut found = Vec::new();
        for window in self.tree.windows() {
            for link in self.tree.all(&window, &[LINK])? {
                let name = self.tree.name(&link)?;
                let sure = own.is_some() && self.tree.address(&link).ok().as_deref().and_then(told) == own;
                if sure || !session.name.is_empty() && called(&name, &[&session.name]) { found.push((!sure, name.chars().count(), link)); }
            }
        }
        found.sort_by_key(|l| (l.0, l.1));
        found.truncate(3);
        Ok(found.into_iter().map(|l| l.2).collect())
    }

    pub fn shows(&self, session: &Session) -> bool { matches!(self.showing(session), Ok(Some(_))) }

    fn showing(&self, session: &Session) -> Result<Option<T::Node>> {
        let Some(own) = session.link.as_deref().and_then(told) else { return Ok(None) };
        let (mut page, mut spoken) = self.paged(&own)?;
        if !spoken && !self.mute.get() {
            self.until(1500, || Ok(self.paged(&own)?.1));
            (page, spoken) = self.paged(&own)?;
            self.mute.set(!spoken);
        }
        if spoken { self.mute.set(false); return Ok(page); }
        self.by_title(session)
    }

    fn paged(&self, own: &str) -> Result<(Option<T::Node>, bool)> {
        let mut spoken = false;
        for window in self.tree.windows() {
            for page in self.tree.all(&window, &[DOCUMENT])? {
                match told(&self.tree.location(&page)?) { Some(id) if id == own => return Ok((Some(page), true)), Some(_) => spoken = true, None => {} }
            }
        }
        Ok((None, spoken))
    }

    fn by_title(&self, session: &Session) -> Result<Option<T::Node>> {
        let mut found = Vec::new();
        for window in self.tree.windows() { if titled(&self.tree.name(&window)?, &session.name) { found.push(window); } }
        Ok(if found.len() == 1 && self.links(session)?.len() <= 1 { found.pop() } else { None })
    }

    pub fn look(&self, sessions: &[Session]) -> String {
        let windows = self.tree.windows();
        let buttons: usize = windows.iter().map(|w| self.tree.all(w, &[BUTTON]).map(|b| b.len()).unwrap_or(0)).sum();
        let listed: Vec<_> = sessions.iter().filter(|s| !s.codex && s.link.is_some()).map(|s| (short(s), self.links(s).map(|l| l.len()).unwrap_or(0), self.shows(s))).collect();
        format!("{} fenêtres, {buttons} boutons, sessions (liens, affichée) {listed:?}", windows.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fault::Fault;
    use std::cell::RefCell;

    #[derive(Clone, Default)]
    struct Item { role: u32, name: String, class: &'static str, tag: &'static str, dull: bool, on: bool, area: Area, address: String, up: Option<usize>, gone: bool }

    type Reaction = Box<dyn Fn(&mut Vec<Item>, &str)>;

    struct World { items: RefCell<Vec<Item>>, windows: Vec<usize>, pressed: RefCell<Vec<String>>, opened: RefCell<Vec<String>>, reacts: Reaction, later: RefCell<Vec<(u64, Reaction)>>, time: Cell<u64> }

    fn put(all: &mut Vec<Item>, up: usize, role: u32, name: &str) -> usize { all.push(Item { role, name: name.into(), up: Some(up), ..Default::default() }); all.len() - 1 }

    fn drop_all(all: &mut [Item], root: usize) { for i in 0..all.len() { if within(all, i, root) || i == root { all[i].gone = true; } } }

    fn within(all: &[Item], mut i: usize, root: usize) -> bool { while let Some(up) = all[i].up { if up == root { return true; } i = up; } false }

    impl World {
        fn new(title: &str, address: &str) -> World {
            let mut items = vec![Item { name: title.into(), ..Default::default() }];
            let page = put(&mut items, 0, DOCUMENT, "");
            items[page].address = address.into();
            World { items: RefCell::new(items), windows: vec![0], pressed: RefCell::default(), opened: RefCell::default(), reacts: Box::new(|_, _| {}), later: RefCell::default(), time: Cell::new(0) }
        }

        fn add(&self, up: usize, role: u32, name: &str) -> usize { put(&mut self.items.borrow_mut(), up, role, name) }

        fn react(mut self, reacts: impl Fn(&mut Vec<Item>, &str) + 'static) -> World { self.reacts = Box::new(reacts); self }

        fn card(&self, description: &str, code: Option<&str>, buttons: &[&str]) -> usize {
            let card = self.add(1, 0, "");
            self.items.borrow_mut()[card].class = "x epitaxy-approval-card y";
            self.add(card, STATIC, description);
            if let Some(code) = code { let at = self.add(card, 0, ""); self.items.borrow_mut()[at].tag = "code"; self.add(at, STATIC, code); }
            let row = self.add(card, 0, "");
            for name in buttons { self.add(row, BUTTON, name); }
            card
        }

        fn check(&self, i: usize) -> Result<Item> { let item = self.items.borrow()[i].clone(); if item.gone { Err(Fault("gone".into())) } else { Ok(item) } }
    }

    impl Tree for World {
        type Node = usize;
        fn windows(&self) -> Vec<usize> { self.windows.clone() }
        fn all(&self, inside: &usize, roles: &[u32]) -> Result<Vec<usize>> { self.check(*inside)?; let all = self.items.borrow(); Ok((0..all.len()).filter(|i| !all[*i].gone && roles.contains(&all[*i].role) && within(&all, *i, *inside)).collect()) }
        fn children(&self, of: &usize) -> Result<Vec<usize>> { self.check(*of)?; let all = self.items.borrow(); Ok((0..all.len()).filter(|i| !all[*i].gone && all[*i].up == Some(*of)).collect()) }
        fn parent(&self, of: &usize) -> Result<Option<usize>> { self.check(*of).map(|i| i.up) }
        fn name(&self, of: &usize) -> Result<String> { self.check(*of).map(|i| i.name) }
        fn attribute(&self, of: &usize, key: &str) -> Result<String> { self.check(*of).map(|i| if key == "class" { i.class } else { i.tag }.into()) }
        fn state(&self, of: &usize) -> Result<State> { self.check(*of).map(|i| State { enabled: !i.dull, on: i.on }) }
        fn area(&self, of: &usize) -> Result<Area> { self.check(*of).map(|i| i.area) }
        fn address(&self, link: &usize) -> Result<String> { self.check(*link).map(|i| i.address) }
        fn location(&self, page: &usize) -> Result<String> { self.check(*page).map(|i| i.address) }
        fn press(&self, node: &usize) -> Result<bool> {
            let item = self.check(*node)?;
            self.pressed.borrow_mut().push(item.name.clone());
            (self.reacts)(&mut self.items.borrow_mut(), &item.name);
            Ok(true)
        }
        fn open(&self, link: &str) { self.opened.borrow_mut().push(link.into()); }
        fn clock(&self) -> u64 { self.time.get() }
        fn rest(&self, ms: u64) {
            self.time.set(self.time.get() + ms);
            let mut later = self.later.borrow_mut();
            while let Some(i) = later.iter().position(|l| l.0 <= self.time.get()) { let act = later.remove(i).1; act(&mut self.items.borrow_mut(), ""); }
        }
    }

    const HERE: &str = "https://claude.ai/epitaxy/local_abc?x=1";
    const USUAL: &[&str] = &["Refuser Échap", "Toujours autoriser", "Autoriser une fois Entrée"];

    fn session() -> Session { let mut s = Session::new("12345678".into(), "Site vitrine".into(), false); s.link = Some("claude://code/continue?session=local_abc".into()); s }

    fn command(text: &str) -> Request { Request { id: "r1".into(), body: text.into(), proofs: vec![text.into()], whole: true, ..Default::default() } }

    fn file(name: &str) -> Request { Request { id: "r1".into(), proofs: vec![name.into()], ..Default::default() } }

    fn permit(request: Request) -> Permit { Permit::new(session(), request) }

    fn sweep(all: &mut Vec<Item>, _: &str) { for i in 0..all.len() { if all[i].class.contains(CARD) { drop_all(all, i); } } }

    fn world() -> World { World::new("Site vitrine — Claude", HERE).react(sweep) }

    fn pressed(page: &Page<World>) -> Vec<String> { page.tree.pressed.borrow().clone() }

    fn refuses(world: World, request: Request) {
        let page = Page::new(world);
        for allow in [true, false] { assert_eq!(page.decide(&permit(request.clone()), allow, &|| true), UNSEEN); }
        assert!(pressed(&page).is_empty());
    }

    #[test]
    fn allows_once_and_never_always() {
        let w = world();
        w.card("Installe", Some("npm test"), USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), None);
        assert_eq!(pressed(&page), ["Autoriser une fois Entrée"]);
    }

    #[test]
    fn never_takes_a_lasting_permission_for_a_plain_one() {
        let w = world();
        w.card("", Some("npm test"), &["Refuser", "Toujours autoriser", "Autoriser toujours", "Autoriser pour ce projet", "Always allow", "Allow always"]);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), UNSEEN);
        assert!(pressed(&page).is_empty());
        let w = world();
        w.card("", Some("npm test"), &["Refuser", "Toujours autoriser", "Autoriser"]);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), None);
        assert_eq!(pressed(&page), ["Autoriser"]);
    }

    #[test]
    fn waits_for_an_enabled_button() {
        let w = world();
        let card = w.card("", Some("npm test"), USUAL);
        w.items.borrow_mut().iter_mut().filter(|i| i.name.starts_with("Autoriser")).for_each(|i| i.dull = true);
        w.later.borrow_mut().push((900, Box::new(move |all, _| { for i in 0..all.len() { if within(all, i, card) { all[i].dull = false; } } })));
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), None);
        assert!(page.tree.time.get() >= 900);
    }

    #[test]
    fn denies() {
        let w = world();
        w.card("", Some("npm test"), USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), false, &|| true), None);
        assert_eq!(pressed(&page), ["Refuser Échap"]);
    }

    #[test]
    fn refuses_another_command() {
        for shown in ["npm test && rm -rf .", "npm tes", "sudo npm test", "npm test\nrm -rf ."] {
            let w = world();
            w.card("npm test", Some(shown), USUAL);
            refuses(w, command("npm test"));
        }
    }

    #[test]
    fn a_description_proves_nothing() {
        let w = world();
        w.card("npm test", None, USUAL);
        refuses(w, command("npm test"));
        let w = world();
        let card = w.card("", Some("npm test"), USUAL);
        let more = w.add(card, 0, "");
        w.items.borrow_mut()[more].tag = "code";
        w.add(more, STATIC, "rm -rf .");
        refuses(w, command("npm test"));
    }

    #[test]
    fn buttons_outside_a_card_are_ignored() {
        let w = world();
        w.add(1, STATIC, "npm test");
        for name in USUAL { w.add(1, BUTTON, name); }
        refuses(w, command("npm test"));
    }

    #[test]
    fn an_address_must_be_repeated_exactly() {
        let ask = || Request { proofs: vec!["https://a.fr/x".into()], ..command("https://a.fr/x") };
        let w = world();
        w.card("https://a.fr/x", None, USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(ask()), true, &|| true), None);
        let w = world();
        w.card("https://a.fr/x/y", None, USUAL);
        refuses(w, ask());
    }

    #[test]
    fn a_request_answered_elsewhere_is_left_alone() {
        let w = world();
        w.card("", Some("npm test"), USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| false), UNSEEN);
        assert!(pressed(&page).is_empty());
    }

    #[test]
    fn a_request_replaced_after_a_press_is_not_pressed() {
        for next in ["rm -rf .", "npm test"] {
            let w = world().react(move |all, name| {
                sweep(all, name);
                let card = put(all, 1, 0, "");
                all[card].class = CARD;
                let code = put(all, card, 0, "");
                all[code].tag = "code";
                put(all, code, STATIC, next);
                for name in USUAL { put(all, card, BUTTON, name); }
            });
            w.card("", Some("npm test"), USUAL);
            let page = Page::new(w);
            assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), None);
            assert_eq!(pressed(&page).len(), 1);
        }
    }

    #[test]
    fn stops_as_soon_as_the_request_is_no_longer_pending() {
        let w = world().react(|_, _| {});
        w.card("", Some("npm test"), USUAL);
        let (page, asked) = (Page::new(w), Cell::new(0));
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| { asked.set(asked.get() + 1); asked.get() < 2 }), None);
        assert_eq!(pressed(&page).len(), 1);
    }

    #[test]
    fn tells_when_nothing_moves() {
        let w = world().react(|_, _| {});
        w.card("", Some("npm test"), USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), LOST);
        assert_eq!(pressed(&page).len(), 3);
    }

    #[test]
    fn a_page_that_went_away_is_no_success() {
        let w = world().react(|all, _| all[1].address = "https://claude.ai/epitaxy/local_other".into());
        w.card("", Some("npm test"), USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), LOST);
        assert_eq!(pressed(&page).len(), 1);
    }

    #[test]
    fn a_card_redrawn_is_pressed_again() {
        let w = world().react(|all, _| { let first = !all.iter().any(|i| i.name == "vu"); if first { put(all, 0, 0, "vu"); } else { sweep(all, ""); } });
        w.card("", Some("npm test"), USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), None);
        assert_eq!(pressed(&page).len(), 2);
    }

    #[test]
    fn two_cards_for_one_file_are_refused() {
        let w = world();
        w.card("Modifier src/a.rs", None, USUAL);
        w.card("Modifier lib/a.rs", None, USUAL);
        refuses(w, file("a.rs"));
        let w = world();
        w.card("Modifier src/a.rs", None, USUAL);
        refuses(w, Request { ambiguous: true, ..file("a.rs") });
    }

    #[test]
    fn a_file_must_be_named_whole() {
        let w = world();
        w.card("Modifier src/data.rs", None, USUAL);
        refuses(w, file("a.rs"));
        let w = world();
        w.card("Modifier src/a.rs", None, USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(file("a.rs")), true, &|| true), None);
    }

    #[test]
    fn a_rival_card_is_refused() {
        let w = world();
        w.card("", Some("rm a.rs"), USUAL);
        refuses(w, Request { rivals: vec![command("rm a.rs")], ..file("a.rs") });
        let w = world();
        w.card("Modifier b.rs : include a.rs", None, USUAL);
        refuses(w, Request { rivals: vec![file("b.rs")], ..file("a.rs") });
    }

    #[test]
    fn a_request_without_proof_is_refused() {
        let w = world();
        w.card("", Some("npm test"), USUAL);
        refuses(w, Request { id: "r1".into(), whole: true, ..Default::default() });
    }

    #[test]
    fn a_namesake_is_not_the_session() {
        for address in ["https://claude.ai/epitaxy/local_abcd", "https://claude.ai/epitaxy/local_ab", "https://claude.ai/code/session_abc", "https://claude.ai/epitaxy/local_other?from=local_abc"] {
            let w = World::new("Site vitrine — Claude", address);
            w.card("", Some("npm test"), USUAL);
            w.add(0, LINK, "Site vitrine En cours");
            let page = Page::new(w);
            assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), ELSEWHERE);
            assert_eq!(pressed(&page), ["Site vitrine En cours"]);
            assert_eq!(*page.tree.opened.borrow(), ["claude://code/continue?session=local_abc"]);
        }
    }

    #[test]
    fn goes_to_the_session_before_answering() {
        let w = World::new("Autre — Claude", "https://claude.ai/epitaxy/local_other").react(|all, name| if name.starts_with("Site") { all[1].address = HERE.into() } else { sweep(all, name) });
        w.card("", Some("npm test"), USUAL);
        w.add(0, LINK, "Site vitrine 2 En cours");
        let sure = w.add(0, LINK, "Site vitrine En attente");
        w.items.borrow_mut()[sure].address = HERE.into();
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), None);
        assert_eq!(pressed(&page), ["Site vitrine En attente", "Autoriser une fois Entrée"]);
    }

    #[test]
    fn without_address_the_title_serves_only_if_alone() {
        for (links, fine) in [(1, true), (2, false)] {
            let w = World::new("Site vitrine — Claude", "").react(sweep);
            w.card("", Some("npm test"), USUAL);
            for _ in 0..links { w.add(0, LINK, "Site vitrine En cours"); }
            let page = Page::new(w);
            assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), if fine { None } else { ELSEWHERE });
            assert_eq!(pressed(&page).iter().any(|p| p.starts_with("Autoriser")), fine);
        }
        let w = World::new("Site vitrine 2 — Claude", "").react(sweep);
        w.card("", Some("npm test"), USUAL);
        let page = Page::new(w);
        assert_eq!(page.decide(&permit(command("npm test")), true, &|| true), ELSEWHERE);
    }

    fn asked(several: bool) -> Session { let mut s = session(); s.questions = vec![Question { text: "Quel thème ?".into(), several, options: vec![("**Clair**".into(), "Fond blanc".into()), ("Sombre".into(), String::new())] }]; s }

    fn question(w: &World, corner: &str) {
        for (i, name) in ["Clair Fond blanc", "Sombre"].into_iter().enumerate() {
            let at = w.add(1, TOGGLES[1], name);
            w.items.borrow_mut()[at].area = Area { left: 100, right: 500, top: 100 + 40 * i as i32, bottom: 140 + 40 * i as i32 };
        }
        for (name, left) in [("Passer", 110), (corner, 400)] {
            let at = w.add(1, BUTTON, name);
            w.items.borrow_mut()[at].area = Area { left, right: left + 80, top: 200, bottom: 230 };
            w.items.borrow_mut()[at].dull = name == "Valider";
        }
        let far = w.add(1, BUTTON, "Envoyer");
        w.items.borrow_mut()[far].area = Area { left: 400, right: 480, top: 900, bottom: 930 };
    }

    fn turn(all: &mut [Item], name: &str) {
        for i in all.iter_mut().filter(|i| i.name == name) { i.on = !i.on; }
        let none = !all.iter().any(|i| i.on);
        for i in all.iter_mut().filter(|i| i.name == "Valider") { i.dull = none; }
    }

    fn close(all: &mut [Item]) { for i in all.iter_mut().filter(|i| TOGGLES.contains(&i.role)) { i.gone = true; } }

    fn replied(several: bool, given: Vec<usize>, w: World) -> (Problem, Vec<String>, bool) {
        let mut ask = Ask::new(asked(several));
        ask.answers = vec![given];
        let page = Page::new(w);
        let problem = page.answer(&ask);
        let names = pressed(&page);
        let left = page.tree.items.borrow().iter().any(|i| TOGGLES.contains(&i.role) && !i.gone);
        (problem, names, left)
    }

    #[test]
    fn answers_one_choice() {
        let w = world().react(|all, name| if name == "Sombre" { close(all) });
        question(&w, "Suivant");
        assert_eq!(replied(false, vec![1], w), (None, vec!["Sombre".to_string()], false));
    }

    #[test]
    fn answers_several_choices_then_sends() {
        let w = world().react(|all, name| if name == "Valider" { close(all) } else { turn(all, name) });
        question(&w, "Valider");
        assert_eq!(replied(true, vec![0, 1], w), (None, ["Clair Fond blanc", "Sombre", "Valider"].map(String::from).to_vec(), false));
    }

    #[test]
    fn unticks_what_was_not_chosen() {
        let w = world().react(|all, name| if name == "Valider" { close(all) } else { turn(all, name) });
        question(&w, "Valider");
        turn(&mut w.items.borrow_mut(), "Clair Fond blanc");
        assert_eq!(replied(true, vec![1], w).1, ["Clair Fond blanc", "Sombre", "Valider"]);
    }

    #[test]
    fn skips_a_question() {
        let w = world().react(|all, name| if name == "Passer" { close(all) });
        question(&w, "Suivant");
        assert_eq!(replied(false, Vec::new(), w), (None, vec!["Passer".to_string()], false));
    }

    #[test]
    fn tells_when_an_answer_did_not_leave() {
        let w = world().react(|all, name| turn(all, name));
        question(&w, "Valider");
        assert_eq!(replied(true, vec![1], w).0, LOST);
        assert_eq!(replied(true, vec![1], world()).0, Some("La question n'est plus affichée dans l'app Claude."));
    }

    #[test]
    fn reads_addresses() {
        assert_eq!(told("claude://code/continue?session=local_a-1").as_deref(), Some("local_a-1"));
        assert_eq!(told("https://claude.ai/epitaxy/local_a#x").as_deref(), Some("local_a"));
        assert_eq!(told("https://claude.ai/code/session_9?session=local_a").as_deref(), Some("session_9"));
        assert_eq!(told("https://claude.ai/local_"), None);
        assert_eq!(told("https://claude.ai/new"), None);
        assert!(titled("Site – Claude", "Site") && !titled("Site 2 – Claude", "Site") && !titled(" – Claude", ""));
    }
}

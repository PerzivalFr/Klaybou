use crate::ask::{Ask, Permit, Question, Request};
use crate::audio::mic_used;
use crate::labels;
use crate::log::log;
use crate::say::Say;
use crate::sessions::Session;
use crate::uia::{Node, Uia};
use crate::win::{self, Handle, Parked};
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::UI::Accessibility::*;

type Problem = Option<&'static str>;

const SETTLES: u128 = 1500;

pub struct ClaudeApp { uia: Uia, window: Handle, root: Node, parked: Option<Parked>, taken: bool, discreet: bool, called: Option<Session>, before: Handle, touched: Instant, tongue: String }

pub fn main_window() -> Handle {
    let pids = win::pids("claude");
    win::windows_of(&pids, true).into_iter().find(|h| win::class(*h) == "Chrome_WidgetWin_1" && !win::title(*h).is_empty() && unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindow(win::raw(*h), windows::Win32::UI::WindowsAndMessaging::GW_OWNER).is_err() }).unwrap_or(0)
}

pub fn is_open() -> bool { let pids = win::pids("claude"); !pids.is_empty() && win::windows().into_iter().any(|h| pids.contains(&win::owner(h)) && win::class(h) == "Chrome_WidgetWin_1") }

pub fn in_front() -> bool { let window = main_window(); window != 0 && win::front() == window }

fn short(s: &Session) -> &str { s.id.get(..8).unwrap_or(&s.id) }

fn until(ms: u64, mut ready: impl FnMut() -> Result<bool>) -> bool {
    let since = Instant::now();
    loop {
        if ready().unwrap_or(false) { return true; }
        std::thread::sleep(Duration::from_millis(60));
        if since.elapsed() >= Duration::from_millis(ms) { return false; }
    }
}

fn came_alone(touched: u128, idle: u128) -> bool { touched < SETTLES || idle + 60 > touched }

fn plain(text: &str) -> String { text.chars().filter(|c| !c.is_whitespace() && !"*_`".contains(*c)).collect() }

fn blank(value: &str) -> bool { value.trim_matches(['\n', '\r', ' ', '\u{feff}', '\u{200b}']).is_empty() }

fn named(node: &Node, names: &[&str]) -> bool { names.iter().any(|n| node.name.strip_prefix(n).is_some_and(|r| r.is_empty() || r.starts_with(' '))) }

fn is(node: &Node, names: &[&str]) -> bool { names.contains(&node.name.as_str()) }

impl ClaudeApp {
    pub fn connect(before: Handle, tongue: &str) -> Option<ClaudeApp> {
        if win::tested() { return None; }
        let window = main_window();
        if window == 0 { return None; }
        let uia = Uia::new().ok()?;
        let root = uia.window(window).ok()?;
        let parked = if before == window { None } else { Parked::park(window) };
        if let Some(p) = &parked { log(&format!("parked at {}", p.place())); }
        Some(ClaudeApp { uia, window, root, parked, taken: false, discreet: false, called: None, before, touched: Instant::now(), tongue: tongue.into() })
    }

    pub fn look(sessions: &[Session]) -> String {
        let window = main_window();
        let Ok(uia) = Uia::new() else { return "pas d'accès".into() };
        let Ok(root) = uia.window(window) else { return "pas de fenêtre".into() };
        let app = ClaudeApp { uia, window, root, parked: None, taken: false, discreet: true, called: None, before: win::front(), touched: Instant::now(), tongue: "fr".into() };
        let since = Instant::now();
        let buttons = app.page_buttons().map(|b| b.len()).unwrap_or(0);
        let took = since.elapsed().as_millis();
        let listed = sessions.iter().filter(|s| !s.codex && s.link.is_some()).map(|s| (short(s).to_string(), app.links(s).map(|l| l.iter().map(|n| n.value.contains(s.link.as_deref().unwrap().split("session=").nth(1).unwrap_or("?"))).collect::<Vec<_>>()).unwrap_or_default(), app.shows(s))).collect::<Vec<_>>();
        let field = app.find(UIA_EditControlTypeId, labels::PROMPT);
        let start = app.find(UIA_ButtonControlTypeId, labels::START);
        format!("fenêtre {}, {buttons} boutons en {took} ms, visionneuse {}, page {}, sessions (lien exact, affichée) {listed:?}, champ {:?} vide {:?}, bouton appel {:?} atteignable {:?}, bouton raccrocher {}, envoyer {:?}", window != 0, app.viewer_open(), app.told().map(|t| t.len()).unwrap_or(0), field.as_ref().map(|f| f.enabled), field.as_ref().map(|f| blank(&f.value)), start.as_ref().map(|b| b.enabled), start.as_ref().map(|b| app.uia.reachable(b, window)), app.end_button().is_some(), app.send_button().map(|b| b.map(|b| b.enabled)).ok())
    }

    pub fn in_call(&self) -> bool { mic_used("claude") || self.end_button().is_some() }

    pub fn release_if_in_front(&mut self) {
        let Some(parked) = self.parked else { return };
        if self.discreet { return; }
        let front = win::front();
        if front != self.window { if front != 0 { self.before = front; } self.taken = false; return; }
        if came_alone(self.touched.elapsed().as_millis(), win::idle()) { self.give_focus_back(self.before); return; }
        if self.taken { return; }
        parked.restore(true);
        self.parked = None;
        log("window released, opened by the user");
    }

    fn shield(&mut self) {
        self.touched = Instant::now();
        let (window, before, since) = (self.window, self.before, self.touched);
        if self.parked.is_none() || before == window { return; }
        std::thread::spawn(move || {
            let mut told = false;
            while since.elapsed().as_millis() < SETTLES {
                if win::front() == window { if !told { told = true; log("window came forward by itself, focus given back"); } win::activate(before); }
                std::thread::sleep(Duration::from_millis(8));
            }
        });
    }

    fn hide(&mut self) {
        if self.parked.is_some() || win::front() == self.window { return; }
        self.parked = Parked::park(self.window);
        log("window hidden again");
    }

    fn wait(&mut self, ms: u64, mut ready: impl FnMut(&mut ClaudeApp) -> Result<bool>) -> bool { until(ms, || { self.release_if_in_front(); ready(self) }) }

    pub fn start_call(&mut self, session: &Session) -> Problem {
        log(&format!("call to {}", short(session)));
        self.called = Some(session.clone());
        self.close_viewer();
        if !self.navigate(session) { return Some("L'app Claude n'a pas affiché cette session."); }
        let mut button = None;
        self.wait(8000, |a| { button = a.find(UIA_ButtonControlTypeId, labels::START); Ok(button.as_ref().is_some_and(|b| b.enabled)) });
        let Some(mut start) = button else { return Some("L'appel vocal n'est pas disponible sur cette session.") };
        for attempt in 1..=2 {
            let since = Instant::now();
            let opened = self.click(&start) && self.wait(6000, |_| Ok(mic_used("claude")));
            log(&format!("open try {attempt}{}{} ms", if opened { " ok in " } else { " no effect in " }, since.elapsed().as_millis()));
            if opened { return None; }
            match self.find(UIA_ButtonControlTypeId, labels::START) { Some(b) => start = b, None => break }
        }
        Some("L'appel n'a pas démarré. Réessaie depuis l'app Claude.")
    }

    pub fn send(&mut self, session: &Session, text: &str) -> Problem {
        log(&format!("message to {}", short(session)));
        self.discreet = true;
        self.close_viewer();
        if mic_used("claude") && !self.shows(session) { return Some("Raccroche d'abord : tu es en appel avec une autre session."); }
        if !self.navigate(session) { return Some("L'app Claude n'a pas affiché cette session."); }
        let mut found = None;
        self.wait(5000, |a| { found = a.find(UIA_EditControlTypeId, labels::PROMPT); Ok(found.is_some() && a.shows(session)) });
        let Some(field) = found else { return Some("Cette session attend un choix : réponds-lui par la voix ou ouvre-la.") };
        if !blank(&field.value) { return Some("Un brouillon est déjà écrit dans cette session. Envoie-le ou efface-le d'abord."); }
        let lost = Some("Le message n'est pas parti. Réessaie.");
        if field.write(text).is_err() { return lost; }
        self.keep_focus_out(500);
        let mut send = None;
        if !self.wait(3000, |a| { send = a.send_button()?; Ok(send.as_ref().is_some_and(|b| b.enabled)) }) {
            self.erase();
            return Some("Le message n'est pas parti : l'app n'a pas proposé de l'envoyer.");
        }
        let since = Instant::now();
        let sent = self.shows(session) && send.is_some_and(|b| self.click(&b)) && self.wait(4000, |a| Ok(a.find(UIA_EditControlTypeId, labels::PROMPT).is_none_or(|b| blank(&b.value))));
        log(&format!("send{}{} ms", if sent { " ok in " } else { " no effect in " }, since.elapsed().as_millis()));
        if sent { return None; }
        self.erase();
        lost
    }

    pub fn answer(&mut self, ask: &Ask) -> Problem {
        log(&format!("answer to {}, {} questions", short(&ask.session), ask.questions().len()));
        self.discreet = true;
        self.close_viewer();
        if !self.navigate(&ask.session) { return Some("L'app Claude n'a pas affiché cette session."); }
        let mut i = 0;
        while i < ask.questions().len() {
            let mut shown = None;
            if !self.wait(5000, |a| { for k in i..ask.questions().len() { if a.rows(&ask.questions()[k])?.is_some() { shown = Some(k); break; } } Ok(shown.is_some()) }) { return Some("La question n'est plus affichée dans l'app Claude."); }
            i = shown.unwrap();
            let (question, answer) = (&ask.questions()[i], &ask.answers[i]);
            let mut done = Ok(false);
            for _ in 0..5 {
                done = if answer.is_empty() { self.skip(question) } else { self.give(question, answer) };
                if done.is_ok() { break; }
                std::thread::sleep(Duration::from_millis(200));
                if matches!(self.rows(question), Ok(None)) { done = Ok(true); break; }
            }
            if !matches!(done, Ok(true)) { return Some(if answer.is_empty() { "La question n'a pas été passée. Réessaie ou ouvre la session." } else { "Ta réponse n'est pas partie. Réessaie ou ouvre la session." }); }
            i += 1;
        }
        None
    }

    fn give(&mut self, question: &Question, answer: &[usize]) -> Result<bool> {
        let idle = self.corner(question)?.map(|c| (c.name, c.enabled));
        let mut begun = false;
        for k in 0..question.options.len() {
            let Some(rows) = self.rows(question)? else { break };
            begun |= rows[k].on;
            let wanted = answer.contains(&k);
            if rows[k].on == wanted { continue; }
            if !self.click(&rows[k]) { return Ok(false); }
            self.wait(1500, |a| Ok(a.rows(question)?.is_none_or(|r| r[k].on == wanted)));
        }
        if self.gone(question, 1200) { return Ok(true); }
        let mut next = None;
        if self.wait(2500, |a| { next = a.corner(question)?; Ok(next.as_ref().is_some_and(|n| n.enabled && !is(n, labels::SKIP) && (begun || Some((n.name.clone(), true)) != idle))) }) {
            if let Some(n) = next { log(&format!("button {}", n.name)); self.click(&n); }
        }
        Ok(self.gone(question, 4000))
    }

    fn gone(&mut self, question: &Question, ms: u64) -> bool {
        self.wait(ms, |a| {
            if a.rows(question)?.is_some() { return Ok(false); }
            std::thread::sleep(Duration::from_millis(250));
            Ok(a.rows(question)?.is_none())
        })
    }

    fn skip(&mut self, question: &Question) -> Result<bool> {
        let mut skip = None;
        if !self.wait(1200, |a| { skip = a.footer(question)?.into_iter().find(|b| is(b, labels::SKIP) && b.enabled); Ok(skip.is_some()) }) { return self.skip_in_words(question); }
        if !skip.is_some_and(|s| self.click(&s)) { log("skip button out of reach"); return Ok(false); }
        if !self.gone(question, 1200) {
            let mut send = None;
            if self.wait(2500, |a| { send = a.corner(question)?; Ok(send.as_ref().is_some_and(|s| s.enabled && !is(s, labels::SKIP))) }) { if let Some(s) = send { self.click(&s); } }
        }
        let gone = self.gone(question, 4000);
        log(if gone { "question skipped" } else { "skip had no effect" });
        Ok(gone)
    }

    fn skip_in_words(&mut self, question: &Question) -> Result<bool> {
        let Some(field) = self.free_field(question)? else { log("no free field"); return Ok(false) };
        if !blank(&field.value) { log("free field already used"); return Ok(false); }
        field.write(Say::new(&self.tongue).it("Pas de préférence, choisis pour moi."))?;
        self.keep_focus_out(400);
        let mut send = None;
        let found = self.wait(3000, |a| { send = a.send_beside(question)?; Ok(send.is_some()) });
        let sent = found && send.is_some_and(|s| self.click(&s)) && self.gone(question, 4000);
        log(if sent { "question skipped in words" } else if found { "send had no effect" } else { "no send button beside the field" });
        if !sent { if let Some(field) = self.free_field(question)? { field.write("")?; self.keep_focus_out(400); } }
        Ok(sent)
    }

    fn free_field(&self, question: &Question) -> Result<Option<Node>> {
        let Some(rows) = self.rows(question)? else { return Ok(None) };
        let last = rows[rows.len() - 1].rect;
        Ok(self.uia.all(&self.root, Some(UIA_EditControlTypeId), false)?.into_iter().find(|e| e.rect.top >= last.bottom - 2 && e.rect.top < last.bottom + 60 && e.rect.left >= last.left && e.rect.right <= last.right + 5))
    }

    fn send_beside(&self, question: &Question) -> Result<Option<Node>> {
        let Some(field) = self.free_field(question)? else { return Ok(None) };
        Ok(self.footer(question)?.into_iter().find(|b| is(b, labels::SEND) && b.enabled && b.rect.left >= field.rect.right - 10 && b.rect.top < field.rect.bottom + 40))
    }

    pub fn decide(&mut self, permit: &Permit, allow: bool) -> Problem {
        const UNSEEN: Problem = Some("L'app Claude ne montre pas cette demande. Ouvre la session pour répondre.");
        log(&format!("{} asked for {}", if allow { "allow" } else { "deny" }, short(&permit.session)));
        self.discreet = true;
        self.close_viewer();
        if !self.navigate(&permit.session) { return Some("L'app Claude n'a pas affiché cette session."); }
        let mut found = None;
        self.wait(5000, |a| { found = a.choice(&permit.request, allow)?; Ok(found.is_some()) });
        let Some(mut button) = found else { log("no matching permission card"); return UNSEEN };
        for attempt in 1..=3 {
            if !permit.session.still_asks(&permit.request.id) {
                log(&format!("request no longer pending, try {attempt}"));
                return if attempt > 1 { None } else { UNSEEN };
            }
            self.click(&button);
            if self.wait(1800, |a| Ok(a.choice(&permit.request, allow)?.is_none())) { log(&format!("permission answered, try {attempt}")); return None; }
            match self.choice(&permit.request, allow) { Ok(Some(next)) if self.uia.same(&next, &button) => button = next, _ => return None }
        }
        Some("Ta réponse n'est pas partie. Réessaie ou ouvre la session.")
    }

    fn choice(&self, request: &Request, allow: bool) -> Result<Option<Node>> {
        const CARD: &str = "epitaxy-approval-card";
        for deny in self.page_buttons()?.into_iter().filter(|b| named(b, labels::DENY)) {
            let mut card = Some(deny.clone());
            for _ in 0..20 { if card.as_ref().is_none_or(|c| c.class.contains(CARD)) { break; } card = card.and_then(|c| self.uia.above(&c)); }
            let Some(card) = card.filter(|c| c.class.contains(CARD)) else { continue };
            if !self.proves(&card, request)? { continue; }
            if !request.whole { let mut taken = false; for rival in request.rivals.iter().filter(|r| r.whole && !r.proofs.is_empty()) { taken |= self.proves(&card, rival)?; } if taken { continue; } }
            if !allow { return Ok(Some(deny)); }
            let buttons: Vec<Node> = self.uia.all(&card, Some(UIA_ButtonControlTypeId), false)?.into_iter().filter(|b| b.enabled).collect();
            if let Some(once) = buttons.iter().find(|b| named(b, labels::ALLOW_ONCE)).or_else(|| buttons.iter().find(|b| is(b, labels::ALLOW))) { return Ok(Some(once.clone())); }
        }
        Ok(None)
    }

    fn proves(&self, card: &Node, request: &Request) -> Result<bool> {
        for proof in &request.proofs { if !if request.whole { self.shows_whole(card, proof)? } else { Request::names(&self.words(card, false)?, proof) } { return Ok(false); } }
        Ok(true)
    }

    fn shows_whole(&self, card: &Node, proof: &str) -> Result<bool> {
        let texts = self.uia.all(card, Some(UIA_TextControlTypeId), true)?;
        let codes: Vec<&Node> = texts.iter().filter(|t| self.uia.has_children(t)).collect();
        if codes.is_empty() { return Ok(proof.starts_with("http") && texts.iter().any(|t| Request::same(&t.name, proof))); }
        for code in codes { if !Request::same(&self.words(code, true)?.concat(), proof) { return Ok(false); } }
        Ok(true)
    }

    fn words(&self, node: &Node, raw: bool) -> Result<Vec<String>> { Ok(self.uia.all(node, Some(UIA_TextControlTypeId), raw)?.into_iter().map(|t| t.name).collect()) }

    fn rows(&self, question: &Question) -> Result<Option<Vec<Node>>> {
        let toggles: Vec<(String, Node)> = self.uia.toggles(&self.root)?.into_iter().map(|n| (plain(&n.name), n)).collect();
        Ok(question.options.iter().map(|(label, about)| { let whole = plain(&format!("{label}{about}")); toggles.iter().rev().find(|t| t.0 == whole).map(|t| t.1.clone()) }).collect())
    }

    fn corner(&self, question: &Question) -> Result<Option<Node>> { Ok(self.footer(question)?.into_iter().max_by_key(|b| b.rect.bottom + b.rect.right)) }

    fn footer(&self, question: &Question) -> Result<Vec<Node>> {
        let Some(rows) = self.rows(question)? else { return Ok(Vec::new()) };
        let last = rows[rows.len() - 1].rect;
        Ok(self.page_buttons()?.into_iter().filter(|b| b.rect.top > last.bottom && b.rect.top < last.bottom + 140 && b.rect.left > last.left - 5 && b.rect.right < last.right + 20).collect())
    }

    fn erase(&mut self) { if let Some(field) = self.find(UIA_EditControlTypeId, labels::PROMPT) { let _ = field.write(""); } self.keep_focus_out(500); }

    fn keep_focus_out(&self, ms: u64) { until(ms, || { self.give_focus_back(self.before); Ok(false) }); }

    fn give_focus_back(&self, front: Handle) { if front != self.window && win::front() == self.window { win::activate(front); } }

    fn send_button(&self) -> Result<Option<Node>> {
        let Some(field) = self.find(UIA_EditControlTypeId, labels::PROMPT) else { return Ok(None) };
        Ok(self.page_buttons()?.into_iter().find(|b| is(b, labels::SEND) && b.rect.top > field.rect.top - 20 && b.rect.top < field.rect.bottom + 60))
    }

    pub fn end_call(&mut self) -> bool {
        for attempt in 1..=4 {
            self.hide();
            let mut button = None;
            self.wait(2500, |a| { button = a.end_button(); Ok(button.is_some() || !mic_used("claude")) });
            let Some(end) = button else {
                if !mic_used("claude") { return true; }
                log(&format!("hang up try {attempt}, no button"));
                if let Some(s) = self.called.clone() { self.navigate(&s); }
                continue;
            };
            let since = Instant::now();
            let ended = self.click(&end) && self.wait(2000, |_| Ok(!mic_used("claude")));
            log(&format!("hang up try {attempt}{}{} ms", if ended { " ok in " } else { " no effect in " }, since.elapsed().as_millis()));
            if ended { self.wait(2500, |a| Ok(a.end_button().is_none())); return true; }
        }
        false
    }

    fn navigate(&mut self, session: &Session) -> bool {
        if self.shows(session) { return true; }
        let mut links = Vec::new();
        self.wait(2500, |a| { links = a.links(session)?; Ok(!links.is_empty()) });
        for link in &links {
            let since = Instant::now();
            if !self.click(link) || !self.wait(3000, |a| Ok(a.shows(session))) { continue; }
            log(&format!("session shown in {} ms", since.elapsed().as_millis()));
            return true;
        }
        log(if links.is_empty() { "session not in sidebar" } else { "sidebar click had no effect" });
        self.open_by_link(session)
    }

    fn open_by_link(&mut self, session: &Session) -> bool {
        let Some(link) = &session.link else { return false };
        let (since, front) = (Instant::now(), win::front());
        self.taken = self.parked.is_some();
        self.touched = Instant::now();
        win::browse(link);
        let shown = until(6000, || { self.give_focus_back(front); Ok(self.shows(session)) });
        until(600, || { self.give_focus_back(front); Ok(false) });
        self.taken = self.parked.is_some_and(|p| p.in_front());
        log(&format!("direct link{}{} ms{}", if shown { " ok in " } else { " no effect in " }, since.elapsed().as_millis(), if self.taken { ", focus not returned" } else { "" }));
        shown
    }

    fn close_viewer(&mut self) {
        self.wait(2500, |a| Ok(!a.page_buttons()?.is_empty()));
        if !self.viewer_open() { return; }
        let close = self.page_buttons().ok().and_then(|all| all.into_iter().find(|b| is(b, labels::CLOSE)));
        if close.is_some_and(|c| self.click(&c)) { let gone = self.wait(2000, |a| Ok(!a.viewer_open())); log(&format!("image viewer closed: {gone}")); }
    }

    fn viewer_open(&self) -> bool { self.page_buttons().is_ok_and(|all| all.iter().any(|b| labels::ZOOM.iter().any(|z| b.name.starts_with(z))) && !all.iter().any(|b| is(b, labels::MENU))) }

    fn page_buttons(&self) -> Result<Vec<Node>> { Ok(self.uia.all(&self.root, Some(UIA_ButtonControlTypeId), false)?.into_iter().filter(|b| b.class != "WinCaptionButton").collect()) }

    fn links(&self, session: &Session) -> Result<Vec<Node>> {
        let id = session.link.as_deref().and_then(|l| l.find("local_").map(|i| &l[i..])).unwrap_or("local_");
        let mut all: Vec<Node> = self.uia.all(&self.root, Some(UIA_HyperlinkControlTypeId), false)?.into_iter().filter(|l| named(l, &[&session.name])).collect();
        all.sort_by_key(|l| (!l.value.contains(id), l.name.chars().count()));
        all.truncate(3);
        Ok(all)
    }

    fn shows(&self, session: &Session) -> bool {
        let Ok(root) = self.uia.again(&self.root) else { return false };
        if !root.name.strip_prefix(session.name.as_str()).is_some_and(|r| [" — ", " – ", " - "].iter().any(|d| r.starts_with(d))) { return false; }
        let mut told = Vec::new();
        until(1500, || { told = self.told()?; Ok(!told.is_empty()) });
        told.is_empty() || told.iter().any(|id| session.link.as_ref().is_some_and(|l| l.ends_with(&format!("={id}"))))
    }

    fn told(&self) -> Result<Vec<String>> {
        Ok(self.uia.all(&self.root, Some(UIA_DocumentControlTypeId), false)?.iter().filter_map(|page| {
            page.value.split('/').skip(1).find_map(|part| {
                let id: String = part.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
                ["local_", "session_", "cse_"].iter().any(|p| id.strip_prefix(p).is_some_and(|r| !r.is_empty())).then_some(id)
            })
        }).collect())
    }

    fn end_button(&self) -> Option<Node> { self.find(UIA_ButtonControlTypeId, labels::END) }

    fn find(&self, kind: UIA_CONTROLTYPE_ID, names: &[&str]) -> Option<Node> { self.uia.first(&self.root, kind, names) }

    fn click(&mut self, node: &Node) -> bool {
        if !self.uia.reachable(node, self.window) {
            node.scroll_into_view();
            if !self.wait(1000, |a| Ok(a.uia.reachable(node, a.window))) { return false; }
        }
        let Ok(now) = self.uia.again(node) else { return false };
        let (x, y) = now.middle();
        self.shield();
        win::click(self.window, x, y);
        true
    }
}

impl Drop for ClaudeApp {
    fn drop(&mut self) {
        if let Some(p) = self.parked.take() { log(&format!("unparked from {}", p.place())); p.restore(!self.taken && !self.discreet && !came_alone(self.touched.elapsed().as_millis(), win::idle())); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_who_brought_the_window_forward() {
        assert!(came_alone(200, 0));
        assert!(came_alone(9000, 9500));
        assert!(!came_alone(9000, 100));
    }
}

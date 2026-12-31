use crate::act::Act;
use crate::app::{ring, App, News};
use crate::ask::{Ask, Permit, Shared as Sending};
use crate::call::{Call, Phase};
use crate::cards::{self, Card, What};
use crate::claude_app::ClaudeApp;
use crate::ear::Door;
use crate::feed::Feed;
use crate::log::log;
use crate::say::Say;
use crate::sessions::{now, Session, State};
use crate::win::{self, Handle};
use crate::{audio, codex_app, gate, keys, update};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct Toast { pub session: Session, pub end: f64, pub reply: bool, pub rings: bool }

pub struct Message { pub session: Session, before: Handle, sending: Sending, sent: Option<Instant> }

const DEMO: f64 = 30.0;

pub fn alert(s: &Session) -> String { format!("{}|{}{}", s.id, s.ask_id, s.detail) }
pub fn turn(s: &Session) -> String { format!("{}|{:.3}", s.id, s.since) }

fn unreachable_app() -> &'static str { if crate::able::talks() { "L'app Claude n'est pas ouverte." } else { "Pour répondre d'ici, quitte l'app Claude et relance-la avec l'accessibilité (voir le README)." } }

fn demo_sessions(t: f64, say: &Say) -> Vec<Session> {
    let start = now() - t;
    let make = |id: &str, name: &str, state: State, since: f64, detail: &str| { let mut s = Session::new(format!("demo-{id}"), say.it(name).into(), false); s.state = state; s.since = since; s.detail = if detail.is_empty() { String::new() } else { say.it(detail).into() }; s.link = Some(String::new()); s };
    let mut list = vec![make("a", "Site vitrine", State::Working, start - 240.0, ""), make("b", "Bot Discord", State::Working, start - 720.0, ""), make("c", "Serveur Minecraft", State::Working, start - 60.0, ""), make("d", "Notes de version", State::Idle, start - 10800.0, "")];
    if t >= 3.0 { list[2] = make("c", "Serveur Minecraft", State::Done, start + 3.0, "Le plugin est installé et les 14 tests passent."); }
    if (10.0..22.0).contains(&t) { list[1] = make("b", "Bot Discord", State::Waiting, start + 10.0, "Je garde l'ancienne commande /help ou je la remplace par le nouveau menu ?"); }
    list.sort_by(|a, b| a.state.cmp(&b.state).then(b.since.total_cmp(&a.since)));
    list
}

fn demo_call(t: f64, say: &Say) -> Option<Card> {
    if !(15.5..25.5).contains(&t) { return None; }
    let mut s = Session::new("demo-b".into(), say.it("Bot Discord").into(), false);
    s.state = State::Waiting;
    let mut card = Card::new(What::Call, s);
    card.status = say.it(if t < 17.0 { "J'ouvre l'appel…" } else if t < 22.0 { "Je t'écoute. Dis « c'est bon » pour raccrocher, ou ne dis plus rien." } else if t < 24.0 { "C'est noté, je raccroche." } else { "Appel terminé." }).into();
    card.by_app = (17.3..19.6).contains(&t);
    card.level = if card.by_app || (20.0..22.0).contains(&t) { (0.35 + 0.35 * (t * 3.1).sin().abs() + 0.3 * (t * 7.7).sin().abs()) as f32 } else { 0.0 };
    card.ended = t >= 24.0;
    card.seconds = (t - 17.0).max(0.0) as u64;
    Some(card)
}

impl App {
    pub fn calling(&self) -> bool { self.call.as_ref().is_some_and(|c| !c.over()) }

    pub fn demo_time(&self) -> Option<f64> { self.demo.map(|d| d.elapsed().as_secs_f64()) }

    pub fn start_demo(&mut self) {
        self.previous.clear();
        self.hidden.retain(|h| !h.starts_with("demo-"));
        self.toast = None;
        self.view.expanded = false;
        self.demo = Some(Instant::now());
        self.render();
    }

    fn rings(&self, s: &Session) -> bool {
        self.settings.yes("rings") && !self.settings.yes("quiet") && s.behind == 0 && self.demo.is_none() && s.can_call(&self.settings) && self.began.get(&s.id).is_some_and(|b| now() - b > 30.0) && !self.calling() && self.message.is_none()
            && !(if s.codex { codex_app::in_front() } else { crate::claude_app::in_front() }) && !audio::mic_used("claude") && !audio::mic_used(codex_app::PROCESS)
    }

    pub fn render(&mut self) {
        let mut sessions: Vec<Session> = self.live.iter().cloned().map(|mut s| { if s.state == State::Done && self.seen.contains(&turn(&s)) { s.state = State::Idle; s.detail.clear(); } s }).collect();
        if let Some(t) = self.demo_time() {
            if t < DEMO { sessions = demo_sessions(t, &self.say); self.view.expanded = (26.5..29.5).contains(&t); self.view.touched = now(); }
            else { self.demo = None; self.previous.clear(); self.toast = None; self.view.expanded = false; }
        }
        let demo = self.demo.is_some();
        let quiet = !demo && self.settings.yes("quiet");
        let viewed = if demo { String::new() } else { self.viewed() };
        for s in &sessions {
            let before = self.previous.get(&s.id).copied();
            if s.state == State::Working && !matches!(before, Some(State::Working | State::Waiting)) { self.began.insert(s.id.clone(), now()); }
            let ended = s.state == State::Done && before == Some(State::Working);
            if ended && !quiet && s.id != viewed {
                let rings = self.rings(s);
                if rings || self.settings.toasts || demo { self.toast = Some(Toast { session: s.clone(), end: now() + if rings { 20.0 } else { 8.0 }, reply: false, rings }); }
            }
            if s.state == State::Done && self.awaited.get(&s.id).is_some_and(|a| s.since > *a) {
                self.awaited.remove(&s.id);
                if s.id != viewed && !quiet { self.toast = Some(Toast { session: s.clone(), end: now() + 25.0, reply: true, rings: false }); }
            }
            self.previous.insert(s.id.clone(), s.state);
            if s.id == self.wanted && s.state != State::Waiting { self.wanted.clear(); }
        }
        if self.toast.as_ref().is_some_and(|t| now() > t.end || t.session.id == viewed) { self.toast = None; }
        if let Some(m) = &mut self.message {
            if m.sending.lock().unwrap().sent {
                let sent = *m.sent.get_or_insert_with(Instant::now);
                if sent.elapsed() > Duration::from_millis(900) { self.close_message(); }
            }
        }
        if self.calling() { self.feed_end = now() + 1200.0; }
        if now() > self.feed_end { *self.feed.lock().unwrap() = None; }
        if let Some(call) = &self.call {
            let mut l = call.line.lock().unwrap();
            if std::mem::take(&mut l.item_done) { self.items.clear(); }
            l.item_open = !self.items.is_empty() && l.phase == Phase::Live;
        }
        let card = self.current(&sessions, &viewed);
        let card = self.with_item(card);
        let card = self.with_ask(card, &sessions);
        let rings = card.as_ref().is_some_and(|c| c.ringing);
        if rings && self.settings.yes("chimes") { self.bell_sound.ring(); } else { self.bell_sound.hush(); }
        self.harken(rings && self.settings.yes("ring-hears") && self.hears);
        self.shown = card.clone();
        let newer = update::newer(self.settings.yes("updates"));
        let today = self.today.clone();
        let mut c = crate::app::context!(self, self.zoom, &newer);
        let limits = crate::limits::shown(c.settings, &self.limits);
        let pill = crate::gauges::pill(&limits, &mut c).map(|(brand, text, color)| (c.logo(brand, 16.0), text, color));
        self.view.update(sessions.clone(), card.clone(), &today, limits, &mut c, &mut self.sprites);
        if let Some(m) = &mut self.companion { m.held = self.view.expanded; m.update(&sessions, card.as_ref(), self.view.music, pill, &self.settings); }
        self.crowd.update(sessions.iter().filter(|s| s.state == State::Working).count(), self.view.music);
        let card = self.view.card();
        let (names, digits) = (cards::needed(card, self.view.expanded), card.map(|k| cards::digits(k, &self.settings)).unwrap_or(0));
        self.keys.need(names, digits, &self.settings);
        self.reveal();
    }

    fn current(&mut self, sessions: &[Session], viewed: &str) -> Option<Card> {
        if let Some(card) = self.demo_time().and_then(|t| demo_call(t, &self.say)) { return Some(card); }
        if let Some(call) = self.call.clone() {
            let ended = call.over();
            if ended && self.call_ended.is_none() { self.call_ended = Some(Instant::now()); }
            let l = call.state();
            let stays = Duration::from_millis(if ["Appel terminé.", "Annulé."].iter().any(|t| self.say.it(t) == l.status) { 900 } else { 5000 });
            if self.call_ended.is_none_or(|e| e.elapsed() < stays) {
                let mut card = Card::new(What::Call, call.session.clone());
                (card.status, card.ended, card.prompting, card.level, card.by_app, card.seconds) = (l.status, ended, call.prompting(), l.level, l.by_app, call.length() as u64);
                return Some(card);
            }
            self.hidden.remove(&alert(&call.session));
            self.items.clear();
            self.call = None;
            self.call_ended = None;
        }
        if let Some(m) = &self.message {
            let state = m.sending.lock().unwrap().clone();
            let mut card = Card::new(What::Write, m.session.clone());
            card.status = if state.status.is_empty() { self.say.it("Entrée pour envoyer").into() } else { state.status };
            card.busy = state.busy || state.sent;
            return Some(card);
        }
        let quiet = self.settings.yes("quiet") && self.demo.is_none();
        if quiet { self.notices.clear(); }
        let asking: Vec<&Session> = sessions.iter().filter(|s| s.state == State::Waiting && (!quiet || s.id == self.wanted) && !self.hidden.contains(&alert(s)) && (s.id != viewed || s.id == self.wanted)).collect();
        if let Some(s) = asking.iter().find(|s| s.id == self.wanted).or(asking.last()) { return Some(Card::new(What::Waiting, (*s).clone())); }
        if let Some(t) = &self.toast { let mut card = Card::new(What::Done, t.session.clone()); card.reply = t.reply; card.ringing = t.rings; return Some(card); }
        if self.demo.is_some() || self.view.expanded { return None; }
        if self.noticed.is_some_and(|n| n.elapsed() > Duration::from_secs(12)) { self.pass_notice(); }
        let notice = self.notices.first()?.clone();
        self.noticed.get_or_insert_with(Instant::now);
        let mut card = Card::new(What::Limit, crate::gauges::session(&notice));
        card.notice = Some(notice);
        Some(card)
    }

    fn pass_notice(&mut self) { if !self.notices.is_empty() { self.notices.remove(0); } self.noticed = None; }

    fn with_item(&self, card: Option<Card>) -> Option<Card> {
        if self.items.is_empty() || self.demo.is_some() { return card; }
        let exchange = self.exchange.as_ref()?;
        let mut card = card.unwrap_or_else(|| Card::new(What::Share, exchange.clone()));
        if card.session.id != exchange.id || card.what == What::Write { return Some(card); }
        let i = self.shown_item.min(self.items.len() - 1);
        (card.item, card.place, card.total) = (Some(self.items[i].clone()), i + 1, self.items.len());
        Some(card)
    }

    fn with_ask(&mut self, card: Option<Card>, sessions: &[Session]) -> Option<Card> {
        let mut card = card?;
        if self.demo.is_some() || !card.session.codex && !(self.settings.yes("answers") && crate::able::answers()) || !matches!(card.what, What::Waiting | What::Call) || card.ended { return Some(card); }
        let Some(asking) = sessions.iter().find(|s| s.id == card.session.id && s.state == State::Waiting) else { return Some(card) };
        let done = if !asking.questions.is_empty() {
            if self.ask.as_ref().is_none_or(|a| a.session.ask_id != asking.ask_id) { self.ask = Some(Ask::new(asking.clone())); }
            card.ask = self.ask.clone();
            card.ask.as_ref().is_some_and(|a| a.state().sent)
        } else if let Some(request) = &asking.request {
            if self.permit.as_ref().is_none_or(|p| p.request.id != request.id) { self.permit = Some(Permit::new(asking.clone(), request.clone())); }
            card.permit = self.permit.clone();
            card.permit.as_ref().is_some_and(|p| p.state().sent)
        } else { false };
        if !done { return Some(card); }
        self.hidden.insert(alert(asking));
        (card.ask, card.permit) = (None, None);
        (card.what == What::Call).then_some(card)
    }

    pub fn leave(&mut self, s: &Session) {
        self.view.expanded = false;
        if s.state == State::Done { self.seen.insert(turn(s)); }
        self.dismiss(s);
    }

    pub fn dismiss(&mut self, s: &Session) { if s.id.starts_with("limite-") { self.pass_notice(); } else if s.state == State::Waiting { self.hidden.insert(alert(s)); } else { self.toast = None; } }

    pub fn session(&self, id: &str) -> Option<Session> { self.live.iter().find(|s| s.id == id).or(self.shown.as_ref().map(|c| &c.session).filter(|s| s.id == id)).cloned() }

    fn follow(&mut self, s: &Session) {
        self.exchange = Some(s.clone());
        self.items.clear();
        *self.feed.lock().unwrap() = if s.codex { None } else { Some(Feed::new(&s.id)) };
        self.feed_end = now() + 1200.0;
    }

    pub fn show(&mut self, id: &str, fresh: Vec<std::sync::Arc<crate::feed::Shared>>) {
        if fresh.is_empty() || self.exchange.as_ref().is_none_or(|e| e.id != id) { return; }
        self.items.extend(fresh);
        if self.items.len() > 12 { self.items.drain(..self.items.len() - 12); }
        self.shown_item = self.items.len() - 1;
    }

    fn talk(&mut self, s: Session, reports: bool) {
        self.leave(&s);
        if self.demo.is_some() || !s.can_call(&self.settings) || self.calling() { return; }
        self.call_ended = None;
        self.follow(&s);
        let call = Call::new(s, reports, self.say.tongue, self.settings.raw("mic"));
        call.start();
        self.call = Some(call);
    }

    pub fn write_to(&mut self, s: Session) {
        if !s.can_write(&self.settings) || self.message.is_some() || self.calling() || self.demo.is_some() { return; }
        self.leave(&s);
        self.view.editor.borrow_mut().clear();
        self.message = Some(Message { session: s, before: win::front(), sending: Sending::default(), sent: None });
        if win::tested() { return; }
        let own = win::handle(self.window);
        win::let_focus(own, true);
        win::activate(own);
        crate::desk::keyboard(self.window);
    }

    pub fn submit(&mut self) {
        let text = self.view.editor.borrow().text().trim().to_string();
        let Some(m) = &self.message else { return };
        { let l = m.sending.lock().unwrap(); if l.busy || l.sent || text.is_empty() { return; } }
        let (session, before, sending) = (m.session.clone(), m.before, m.sending.clone());
        self.follow(&session);
        self.awaited.insert(session.id.clone(), now());
        let tongue = self.say.tongue;
        self.tell_app(sending, "J'envoie…", move |say| {
            if session.codex { return gate::send(&session.id, &text, say); }
            match ClaudeApp::connect(before, tongue) { Some(mut app) => app.send(&session, &text).map(|p| say.it(p).into()), None => Some(say.it("L'app Claude n'est pas ouverte.").into()) }
        }, "Envoyé");
    }

    fn tell_app(&self, sending: Sending, wait: &str, work: impl FnOnce(&Say) -> Option<String> + Send + 'static, done: &'static str) {
        { let mut l = sending.lock().unwrap(); l.busy = true; l.status = self.say.it(wait).into(); }
        let (bell, tongue, tell) = (self.bell, self.say.tongue, self.tell.clone());
        std::thread::spawn(move || {
            let _com = crate::uia::Com::start();
            let say = Say::new(tongue);
            let problem = work(&say);
            log(problem.as_deref().unwrap_or(if done.is_empty() { "answer sent" } else { "message sent" }));
            { let mut l = sending.lock().unwrap(); l.sent = problem.is_none(); l.busy = false; l.status = problem.unwrap_or_else(|| if done.is_empty() { String::new() } else { say.it(done).into() }); }
            let _ = tell.send(News::Render);
            ring(bell);
        });
    }

    pub fn close_message(&mut self) {
        let Some(m) = &self.message else { return };
        let state = m.sending.lock().unwrap().clone();
        if state.busy { return; }
        if !state.sent { self.awaited.remove(&m.session.id); }
        let own = win::handle(self.window);
        if win::front() == own && win::exists(m.before) { win::activate(m.before); }
        self.message = None;
        if !win::tested() { win::let_focus(own, false); }
    }

    fn reply(&mut self) {
        let Some(ask) = self.ask.clone() else { return };
        let state = ask.state();
        if !ask.complete() || state.busy || state.sent { return; }
        let (before, tongue) = (win::front(), self.say.tongue);
        self.tell_app(ask.sending.clone(), "J'envoie ta réponse…", move |say| match ClaudeApp::connect(before, tongue) { Some(mut app) => app.answer(&ask).map(|p| say.it(p).into()), None => Some(say.it(unreachable_app()).into()) }, "");
    }

    fn decide(&mut self, allow: bool) {
        let Some(permit) = self.permit.clone().filter(|p| p.ready() && p.request.complete()) else { return };
        if permit.session.codex {
            let sent = gate::decide(&permit.request.id, allow);
            let mut l = permit.sending.lock().unwrap();
            l.sent = sent;
            if !sent { l.status = self.say.it("Codex n'attend plus cette réponse.").into(); }
            return;
        }
        let (before, tongue) = (win::front(), self.say.tongue);
        self.tell_app(permit.sending.clone(), "J'envoie ta réponse…", move |say| match ClaudeApp::connect(before, tongue) { Some(mut app) => app.decide(&permit, allow).map(|p| say.it(p).into()), None => Some(say.it(unreachable_app()).into()) }, "");
    }

    pub fn shortcut(&mut self, name: &str) {
        if self.demo.is_some() { return; }
        match name {
            "list" => { self.view.expanded = !self.view.expanded; self.view.touched = now(); }
            "close" => {
                if !self.items.is_empty() { self.items.clear(); }
                else if self.message.is_some() { self.close_message(); }
                else if let Some(s) = self.shown.as_ref().filter(|c| c.what != What::Call).map(|c| c.session.clone()) { self.dismiss(&s); }
                else { self.view.expanded = false; }
            }
            "talk" if self.calling() => { if let Some(c) = &self.call { c.hang_up(); } }
            "talk" => if let Some(s) = self.partner() { let rings = self.shown.as_ref().is_some_and(|c| c.ringing); self.talk(s, rings); },
            _ => if let Some(act) = self.view.card().and_then(|k| cards::press_allowed(k, name, &self.settings)) { self.answer(act); },
        }
        self.render();
    }

    fn partner(&self) -> Option<Session> {
        if let Some(s) = self.shown.as_ref().map(|c| &c.session).filter(|s| s.can_call(&self.settings)) { return Some(s.clone()); }
        let able: Vec<&Session> = self.live.iter().filter(|s| s.can_call(&self.settings)).collect();
        able.iter().find(|s| self.exchange.as_ref().is_some_and(|e| e.id == s.id)).or(able.iter().max_by(|a, b| a.since.total_cmp(&b.since))).map(|s| (*s).clone())
    }

    pub fn answer(&mut self, act: Act) {
        match act {
            Act::Talk(id) => if let Some(s) = self.session(&id) { self.talk(s, false); },
            Act::PickUp(id) => if let Some(s) = self.session(&id) { self.talk(s, true); },
            Act::HangUp => if let Some(c) = &self.call { c.hang_up(); },
            Act::Write(id) => if let Some(s) = self.session(&id) { self.write_to(s); },
            Act::Submit => self.submit(),
            Act::CloseMessage => self.close_message(),
            Act::PickOption(n) => { if let Some(a) = &mut self.ask { a.pick(n); } self.reply(); }
            Act::Confirm => { if let Some(a) = &mut self.ask { a.confirm(); } self.reply(); }
            Act::SkipAsk => { if let Some(a) = &mut self.ask { a.skip(); } self.reply(); }
            Act::BackAsk => if let Some(a) = &mut self.ask { a.back(); },
            Act::Decide(allow) => self.decide(allow),
            Act::TurnItem(by) => { let n = self.items.len() as i32; if n > 0 { self.shown_item = (self.shown_item as i32 + by).rem_euclid(n) as usize; } }
            Act::CloseItem => self.items.clear(),
            Act::CopyItem | Act::OpenItem | Act::RevealItem => if let Some(item) = self.items.get(self.shown_item) {
                match (act, &item.code, &item.path) {
                    (Act::CopyItem, Some(code), _) => keys::copy(code),
                    (Act::OpenItem, _, Some(p)) if item.is_page() => win::browse(&p.display().to_string()),
                    (Act::RevealItem, _, Some(p)) => win::reveal(&p.display().to_string()),
                    _ => {}
                }
            },
            _ => {}
        }
    }

    fn harken(&mut self, on: bool) {
        if !on { self.door = None; return; }
        if self.door.is_some() || win::tested() { return; }
        let (tell, bell) = (self.tell.clone(), self.bell);
        self.door = Some(Door::open(self.say.tongue, self.settings.raw("mic"), move || { let _ = tell.send(News::Picked); ring(bell); }));
    }

    pub fn picked_up(&mut self) {
        let Some(s) = self.shown.as_ref().filter(|c| c.ringing && self.door.is_some()).map(|c| c.session.clone()) else { return };
        log("picked up by voice");
        self.talk(s, true);
    }
}

pub type Moments = HashMap<String, f64>;

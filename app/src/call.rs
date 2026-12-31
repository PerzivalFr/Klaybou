use crate::audio::{self, AppSpeaker};
use crate::codex_app::{CallApp, PROCESS};
use crate::ear::Ear;
use crate::log::log;
use crate::phrases;
use crate::say::Say;
use crate::sessions::{now, Session, State};
use crate::tail::{Order, Orders, Subtitles};
use crate::uia::Com;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Connecting, Live, Closing, Ended }

#[derive(Clone, Debug)]
pub struct Line { pub phase: Phase, pub status: String, pub level: f32, pub by_app: bool, pub live_since: f64, pub hang_up: bool, pub item_open: bool, pub item_done: bool, pub talked: bool }

#[derive(Clone)]
pub struct Call { pub session: Session, pub reports: bool, pub line: Arc<Mutex<Line>>, tongue: String, mic: String }

impl Call {
    pub fn new(session: Session, reports: bool, tongue: &str, mic: &str) -> Call {
        let status = Say::new(tongue).it("J'ouvre l'appel…").to_string();
        Call { session, reports, line: Arc::new(Mutex::new(Line { phase: Phase::Connecting, status, level: 0.0, by_app: false, live_since: now(), hang_up: false, item_open: false, item_done: false, talked: false })), tongue: tongue.into(), mic: mic.into() }
    }

    pub fn state(&self) -> Line { self.line.lock().unwrap().clone() }
    pub fn over(&self) -> bool { self.state().phase == Phase::Ended }
    pub fn hang_up(&self) { self.line.lock().unwrap().hang_up = true; }
    pub fn prompting(&self) -> bool { let l = self.state(); self.reports && !l.talked && !l.item_open && l.phase == Phase::Live }
    pub fn length(&self) -> f64 { let l = self.state(); if l.phase == Phase::Connecting { 0.0 } else { now() - l.live_since } }

    pub fn start(&self) {
        let call = self.clone();
        std::thread::spawn(move || {
            let _com = Com::start();
            let say = Say::new(&call.tongue);
            log(if call.reports { "call to report" } else { "call requested" });
            let end = call.run(&say);
            log(&format!("end: {end}"));
            let mut l = call.line.lock().unwrap();
            l.status = say.it(end).into();
            l.phase = Phase::Ended;
        });
    }

    fn tell(&self, status: impl Into<String>) { self.line.lock().unwrap().status = status.into(); }

    fn turn(&self, phase: Phase, status: &str) {
        let mut l = self.line.lock().unwrap();
        l.status = status.into();
        l.phase = phase;
        log(&format!("{phase:?}"));
    }

    fn run(&self, say: &Say) -> &'static str {
        let codex = self.session.codex;
        let Some(mut app) = CallApp::connect(codex, &self.tongue) else { return if codex { "Codex n'est pas ouvert." } else { "L'app Claude n'est pas ouverte." } };
        if app.in_call() {
            self.tell(say.it("Je change d'appel…"));
            if !app.end_call() { return "Un appel est déjà ouvert et je n'arrive pas à le couper."; }
            self.tell(say.it("J'ouvre l'appel…"));
        }
        if self.state().hang_up { return "Annulé."; }
        if let Some(mic) = audio::chosen(&self.mic) { log(if audio::route(if codex { PROCESS } else { "claude" }, &mic) { "microphone chosen" } else { "microphone not changed" }); }
        if let Some(problem) = app.start_call(&self.session) { return problem; }
        self.line.lock().unwrap().live_since = now();
        self.turn(Phase::Live, "");
        self.tell(self.invitation(say));
        if !self.listen(&mut app, say) { return "Appel terminé."; }
        self.turn(Phase::Closing, say.it("Je raccroche…"));
        if app.end_call() { "Appel terminé." } else if codex { "Je n'ai pas pu raccrocher : fais-le dans Codex." } else { "Je n'ai pas pu raccrocher : fais-le dans l'app Claude." }
    }

    fn invitation<'a>(&self, say: &Say) -> &'a str where 'static: 'a {
        say.it(if self.state().item_open { "Dis « c'est bon » pour fermer, ou « raccroche »." }
            else if self.prompting() { if self.session.codex { "Codex te raconte ce qu'il a fait." } else { "Claude te raconte ce qu'il a fait." } }
            else if self.reports || self.session.state == State::Waiting { "Je t'écoute. Dis « c'est bon » pour raccrocher, ou ne dis plus rien." }
            else { "Demande-moi où j'en suis. Dis « c'est bon » pour raccrocher, ou ne dis plus rien." })
    }

    fn listen(&self, app: &mut CallApp, say: &Say) -> bool {
        let codex = self.session.codex;
        let mut speaker = AppSpeaker::new(if codex { PROCESS } else { "claude" });
        let mut ear = Ear::open(&self.tongue, &self.mic);
        let hearing = ear.hears();
        log(if !hearing { "no microphone" } else if ear.understands() { "listening" } else { "listening, level only" });
        let mut subtitles = Subtitles::of(&self.session.id, codex);
        let mut orders = Orders::default();
        let begun = now();
        let (mut last_voice, mut last_app, mut last_check, mut last_read) = (begun, 0.0f64, begun, begun);
        let (mut had_item, mut ticks) = (false, 0);
        let (mut farewell, mut farewell_said, mut resumed) = (None::<f64>, 0.0f64, 0.0f64);
        loop {
            std::thread::sleep(Duration::from_millis(80));
            let now = now();
            let since = |at: Option<std::time::Instant>| at.map(|a| now - a.elapsed().as_secs_f64());
            if self.state().hang_up { return true; }
            app.release_if_in_front();
            if now - last_check > 1.5 {
                last_check = now;
                if !app.in_call() { log("ended elsewhere"); return false; }
            }
            ear.poll();
            let peak = speaker.peak();
            let talks = peak > 0.01;
            if talks { last_app = now; last_voice = now; ticks += 1; }
            let speech = ear.is_speech();
            let item_open = {
                let mut l = self.line.lock().unwrap();
                l.by_app = talks;
                l.talked |= talks && ticks > 10;
                l.level = if talks { (peak * 2.2).min(1.0) } else { ear.level() };
                l.item_open
            };
            if now - last_read > 0.4 {
                last_read = now;
                for said in subtitles.poll() {
                    if now - said.at < 5.0 { last_voice = now; self.line.lock().unwrap().talked = true; }
                    let order = orders.judge(&said, now, item_open);
                    if order == Order::None {
                        if said.by_user && phrases::is_request(&said.text) { resumed = said.at; }
                        continue;
                    }
                    orders.handled(now);
                    ear.forget();
                    log(if order == Order::HangUp { "goodbye read" } else { "item closed by transcript" });
                    if order == Order::HangUp { farewell = Some(now); farewell_said = said.at; } else { self.line.lock().unwrap().item_done = true; }
                }
            }
            if !hearing && farewell.is_none() { self.tell(say.it("Je t'écoute. Clique sur Raccrocher quand tu as fini.")); continue; }
            if speech { last_voice = now; }
            if orders.repeats(now) && ear.item_ok.is_some() { ear.forget(); }
            if item_open != had_item { had_item = item_open; last_voice = now; }
            if !item_open && ear.item_ok.is_some() && ear.goodbye.is_none() { ear.forget(); }
            if let Some(ok) = since(ear.item_ok).filter(|_| item_open) {
                if ok - last_app >= 0.3 || last_app > ok {
                    log("item closed by voice");
                    orders.handled(now);
                    self.line.lock().unwrap().item_done = true;
                    last_voice = now;
                }
                ear.forget();
                continue;
            }
            let quiet = now - last_app > 2.0;
            let mut goodbye = farewell.or(since(ear.goodbye));
            if farewell.is_none() && goodbye.is_some_and(|g| g - last_app < 0.3 && last_app < g) { ear.forget(); goodbye = None; }
            if goodbye.is_some_and(|g| if farewell.is_some() { resumed > farewell_said } else { since(ear.talked).is_some_and(|t| t > g + 0.001) || resumed > g }) {
                log("goodbye withdrawn");
                ear.forget();
                farewell = None;
                goodbye = None;
            }
            if let Some(g) = goodbye {
                self.tell(say.it("C'est noté, je raccroche."));
                if now - g > 3.0 && quiet || now - g > 15.0 { log("goodbye heard"); return true; }
                continue;
            }
            let (silence, limit) = (now - last_voice, if item_open { 60.0 } else { 30.0 });
            if silence >= limit { log("silence"); return true; }
            if silence >= limit - 10.0 { self.tell(say.with("Plus personne ? Je raccroche dans {0} s.", &[&(limit - silence).ceil().to_string()])); } else { self.tell(self.invitation(say)); }
        }
    }
}

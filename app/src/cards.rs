use crate::act::{Act, Context};
use crate::ask::{Ask, Permit};
use crate::editor::Editor;
use crate::feed::Shared;
use crate::gfx::{Face, Font};
use crate::gauges;
use crate::keys;
use crate::limits::{Notice, Step};
use crate::look::{RED, RED_HOVER, SNOW};
use crate::sessions::{Session, State};
use crate::ui::{El, Kind, Kit, Place};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub const STRIP: f32 = 122.0;
pub const CALL: f32 = 126.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What { Waiting, Done, Call, Write, Share, Limit }

#[derive(Clone, Debug)]
pub struct Card {
    pub what: What,
    pub session: Session,
    pub status: String,
    pub ended: bool,
    pub prompting: bool,
    pub reply: bool,
    pub ringing: bool,
    pub busy: bool,
    pub level: f32,
    pub by_app: bool,
    pub seconds: u64,
    pub item: Option<Arc<Shared>>,
    pub place: usize,
    pub total: usize,
    pub ask: Option<Ask>,
    pub permit: Option<Permit>,
    pub notice: Option<Notice>,
}

impl Card {
    pub fn new(what: What, session: Session) -> Card { Card { what, session, status: String::new(), ended: false, prompting: false, reply: false, ringing: false, busy: false, level: 0.0, by_app: false, seconds: 0, item: None, place: 0, total: 0, ask: None, permit: None, notice: None } }

    pub fn main_key(&self) -> String {
        format!("{:?}|{}|{}", self.what, self.session.id, match self.what { What::Call => format!("{}{}", self.ended, self.prompting), What::Write | What::Share => String::new(), _ => format!("{}{}", self.ringing, self.session.detail) })
    }

    pub fn shape(&self) -> String {
        format!("{}#{}{}", self.main_key(), self.item.as_ref().map(|i| format!("{i:?}{}/{}", self.place, self.total)).unwrap_or_default(), self.ask.as_ref().map(|a| format!("{}{}", a.session.ask_id, a.answers.len())).or(self.permit.as_ref().map(|p| p.request.id.clone())).unwrap_or_default())
    }

    pub fn key(&self) -> String { format!("{}#{}#{}#{}#{}", self.shape(), self.status, self.seconds, self.ask.as_ref().map(Ask::key).or(self.permit.as_ref().map(Permit::key)).unwrap_or_default(), self.busy) }

    pub fn answerable(&self) -> bool { self.ask.is_some() || self.permit.is_some() }
    pub fn headless(&self) -> bool { matches!(self.what, What::Call | What::Share) }
}

type Node = El<Act>;

pub struct Room { pub big: bool, pub hero: bool, pub narrow: bool, pub wide: f32 }

fn title(text: &str, size: f32) -> Node { El::text(text, Font { face: Face::Title, size, weight: 1, wraps: true, line: (size * 1.4).round() }, 0) }

fn inked(mut node: Node, ink: u32) -> Node { if let Kind::Text { color, .. } = &mut node.kind { *color = ink; } node }

fn wrapped(text: &str, size: f32, line: f32, color: u32) -> Node { El::text(text, Font { wraps: true, line, ..Font::text(size) }, color) }

fn code(text: &str, size: f32, line: f32, color: u32) -> Node { El::text(text, Font { face: Face::Code, size, weight: 0, wraps: true, line }, color) }

fn cap(c: &Context, name: &str) -> String { let label = keys::label(c.settings.raw(&format!("key-{name}")), c.say).replace("Num ", ""); if label.chars().count() > 14 { String::new() } else { label } }

fn origin(c: &mut Context, s: &Session, state: &str, color: u32, waits: bool, logo: bool, after: Option<Node>) -> Node {
    let mut row = Vec::new();
    if logo { row.push(El::picture(c.logo(s.brand(), 18.0), 18.0).margin(0.0, 0.0, 8.0, 0.0)); }
    row.push(El::text(&s.name, Font::text(13.0), c.look.soft).gives());
    if waits { row.push(El::mark(State::Waiting).margin(12.0, 1.0, 0.0, 0.0)); }
    if !state.is_empty() { row.push(El::text(state, Font::bold(13.0), color).margin(if waits { 6.0 } else { 10.0 }, 0.0, 0.0, 0.0)); }
    row.extend(after);
    El::row(row).across(Place::Start)
}

pub fn build(card: &Card, room: &Room, editor: &Rc<RefCell<Editor>>, c: &mut Context) -> Node {
    let mut stack = Vec::new();
    if card.what == What::Call { stack.push(call(card, room, c)); }
    else if card.what != What::Share { stack.push(strip(card, room, editor, c)); }
    if card.what == What::Call && card.answerable() { stack.push(strip(card, room, editor, c)); }
    else if let Some(i) = &card.item { stack.push(item(card, i, room, c)); }
    El::column(stack)
}

fn strip(card: &Card, room: &Room, editor: &Rc<RefCell<Editor>>, c: &mut Context) -> Node {
    let kit = Kit { look: c.look };
    let (s, id) = (&card.session, card.session.id.clone());
    let called = card.what == What::Call;
    let big = room.big && !called;
    let waits = card.what == What::Waiting || called;
    let (mut texts, mut actions, mut below) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(ask) = &card.ask { fill_ask(card, ask, room, big, c, &mut texts, &mut actions, &mut below); }
    else if let Some(permit) = &card.permit { fill_permit(card, permit, big, c, &mut texts, &mut actions, &mut below); }
    else if let Some(notice) = &card.notice {
        let (state, color, _) = gauges::heading(notice, c);
        let (head, more) = gauges::message(notice, c);
        let state = c.say.it(state).to_string();
        texts.push(origin(c, s, &state, color, false, big, None));
        texts.push(inked(title(&head, 15.5), c.look.text).margin(0.0, 2.0, 0.0, 0.0));
        if !more.is_empty() { texts.push(wrapped(&more, 13.0, 18.0, c.look.muted)); }
        if matches!(notice.step, Step::Near(_)) { texts.push(gauges::bar(notice.gauge.used, c.look).margin(0.0, 7.0, 0.0, 0.0)); }
        if notice.step != Step::Back { actions.push(kit.plain(None, c.say.it("Voir les limites"), Act::Limits(true))); }
        actions.push(kit.tool("close", c.say.it("Fermer"), false, Act::Dismiss(id.clone())));
    }
    else if card.what == What::Write { fill_writing(card, big, editor, c, &mut texts, &mut actions, &mut below); }
    else {
        let state = if waits { "T'attend" } else if !card.ringing { "Vient de finir" } else if c.settings.yes("ring-hears") && c.hears { "Dis « décroche »" } else { "" };
        let (state, color) = (if state.is_empty() { "" } else { c.say.it(state) }.to_string(), if waits { c.look.clay } else { c.look.green });
        texts.push(origin(c, s, &state, color, waits, big, None));
        let told = if card.ringing { c.say.it("Il a fini et t'appelle") } else if !s.detail.is_empty() { c.say.it(&s.detail) } else { c.say.it(if waits { "A besoin de toi" } else if s.behind > 0 { "Travaille en arrière-plan" } else { "Vient de finir" }) };
        texts.push(inked(title(told, 15.5), c.look.text).most(if card.reply { 176.0 } else { 66.0 }).margin(0.0, 2.0, 0.0, 0.0));
        if card.ringing {
            actions.push(kit.cap(kit.plain(None, c.say.it("Pas maintenant"), Act::Dismiss(id.clone())), &cap(c, "close")));
            actions.push(kit.cap(kit.main(Some("mic"), c.say.it("Décrocher"), Act::PickUp(id.clone())), &cap(c, "talk")));
        } else {
            let (calls, writes) = (s.can_call(c.settings), s.can_write(c.settings));
            if calls { actions.push(kit.cap(if waits { kit.main(Some("mic"), c.say.it("Répondre"), Act::Talk(id.clone())) } else { kit.plain(Some("mic"), c.say.it("Parler"), Act::Talk(id.clone())) }, &cap(c, "talk"))); }
            if writes { actions.push(kit.tool("pen", c.say.it("Écrire"), true, Act::Write(id.clone()))); }
            if calls || writes && !waits { actions.push(kit.tool("open", c.say.it("Ouvrir"), true, Act::Open(id.clone()))); } else { actions.push(kit.main(None, c.say.it(if waits { "Ouvrir" } else { "Voir le résultat" }), Act::Open(id.clone()))); }
            if waits { actions.push(kit.cap(kit.quiet(c.say.it("Plus tard"), Act::Dismiss(id.clone())), &cap(c, "close"))); } else { actions.push(kit.tool("close", c.say.it("Fermer"), false, Act::Dismiss(id.clone()))); }
        }
    }
    let texts = El::column(texts).margin(0.0, 12.0, 12.0, 12.0).down(Place::Middle).grow();
    let mut actions = El::wrap(actions.into_iter().map(|a| a.margin(6.0, 3.0, 0.0, 3.0)).collect()).down(Place::Middle);
    let side = if big { El::space(143.0, 1.0) } else { El::layer(vec![El::picture(c.logo(s.brand(), 34.0), 34.0).across(Place::Start).margin(14.0, 0.0, 0.0, 0.0)]).wide(62.0) };
    let mut row = vec![side, texts];
    if room.narrow && actions.measure(c.gfx, 4000.0).0 > 190.0 { below.push(actions.margin(8.0, -4.0, 14.0, 11.0)); } else { row.push(actions.at_most(400.0).margin(0.0, 0.0, 14.0, 0.0)); }
    let mut row = El::row(row).least(if big { STRIP } else { 64.0 });
    if card.what == What::Done && !card.ringing { row = row.act(Act::Open(id)); }
    let tint = if let Some(n) = &card.notice { gauges::heading(n, c).2 } else if waits { c.look.asking } else if card.what == What::Done { c.look.finished } else { c.look.glass };
    let mut stack = vec![row];
    stack.extend(below);
    El::column(stack).bg(tint).round(c.look.corner(16.0)).margin(12.0, 0.0, 12.0, 12.0)
}

fn footer(left: Vec<Node>, right: Vec<Node>) -> Node {
    let spaced = |all: Vec<Node>| El::row(all.into_iter().enumerate().map(|(i, n)| n.margin(if i > 0 { 8.0 } else { 0.0 }, 0.0, 0.0, 0.0)).collect::<Vec<_>>()).down(Place::Middle);
    El::row(vec![spaced(left), El::filler(), spaced(right)]).tall(36.0).margin(14.0, 0.0, 14.0, 14.0)
}

fn fill_permit(card: &Card, permit: &Permit, logo: bool, c: &mut Context, texts: &mut Vec<Node>, actions: &mut Vec<Node>, below: &mut Vec<Node>) {
    let kit = Kit { look: c.look };
    let (r, state, id) = (&permit.request, permit.state(), card.session.id.clone());
    let waits = c.say.it("T'attend").to_string();
    texts.push(origin(c, &card.session, &waits, c.look.clay, true, logo, None));
    texts.push(inked(title(&r.title, 16.5), c.look.text).margin(0.0, 1.0, 0.0, 0.0));
    if !r.about.is_empty() { texts.push(wrapped(&r.about, 13.0, 18.0, c.look.muted).most(54.0).margin(0.0, 1.0, 0.0, 0.0)); }
    let shown = r.shown();
    if r.compared {
        let count = |sign: char| shown.split('\n').filter(|l| l.starts_with(sign)).count();
        texts.push(El::row(vec![El::text(format!("+{}", count('+')), Font::text(12.5), c.look.green).margin(0.0, 0.0, 10.0, 0.0), El::text(format!("−{}", count('-')), Font::text(12.5), c.look.lost)]).margin(0.0, 3.0, 0.0, 0.0));
    }
    if !r.body.is_empty() {
        let body = if r.compared { changes(&shown, c) } else { El::column(vec![code(&shown, 13.0, 19.0, c.look.text)]).margin(14.0, 11.0, 14.0, 12.0) };
        below.push(El::column(vec![El::scroll("demande", 320.0, body)]).bg(c.look.well).round(c.look.corner(11.0)).margin(14.0, 0.0, 14.0, 14.0));
    }
    let answers = permit.session.can_answer(c.settings) && r.complete() && !state.busy;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    if state.busy || !state.status.is_empty() { left.push(El::text(&state.status, Font::text(13.0), c.look.soft)); }
    else if !r.complete() { texts.push(wrapped(c.say.it("Ouvre la session pour répondre à cette demande."), 13.0, 0.0, c.look.soft).margin(0.0, 4.0, 0.0, 0.0)); }
    if !state.busy && card.what != What::Call { left.insert(0, kit.cap(kit.quiet(c.say.it("Plus tard"), Act::Dismiss(id.clone())), &cap(c, "close"))); }
    if answers {
        right.push(kit.cap(kit.plain(None, c.say.it("Refuser"), Act::Decide(false)), &cap(c, "no")));
        right.push(kit.cap(kit.main(None, c.say.it("Autoriser"), Act::Decide(true)), &cap(c, "yes")));
    } else if !state.busy && card.what != What::Call { right.push(kit.main(None, c.say.it("Ouvrir"), Act::Open(id.clone()))); }
    if answers && card.what != What::Call { actions.push(kit.tool("open", c.say.it("Ouvrir"), true, Act::Open(id))); }
    below.push(footer(left, right));
}

fn changes(shown: &str, c: &Context) -> Node {
    let lines: Vec<&str> = shown.split('\n').collect();
    let sign = |l: &str| l.chars().next().unwrap_or(' ');
    let blocks = lines.chunk_by(|a, b| sign(a) == sign(b)).map(|block| {
        let kind = sign(block[0]);
        let text = block.iter().map(|l| if kind == '=' { format!("⋯ {}", l.get(2..).unwrap_or("")) } else { l.to_string() }).collect::<Vec<_>>().join("\n");
        let changed = kind == '+' || kind == '-';
        El::column(vec![code(&text, 12.5, 18.0, if changed { c.look.text } else { c.look.muted }).margin(14.0, 1.0, 14.0, 1.0)]).bg(match kind { '+' => c.look.added, '-' => c.look.removed, _ => 0 })
    }).collect();
    El::column(blocks).margin(0.0, 8.0, 0.0, 9.0)
}

#[allow(clippy::too_many_arguments)]
fn fill_ask(card: &Card, ask: &Ask, room: &Room, logo: bool, c: &mut Context, texts: &mut Vec<Node>, actions: &mut Vec<Node>, below: &mut Vec<Node>) {
    let kit = Kit { look: c.look };
    let (question, state, many, id) = (ask.current().clone(), ask.state(), ask.questions().len(), card.session.id.clone());
    let step = (many > 1).then(|| El::text(format!("{} / {many}", (ask.answers.len() + 1).min(many)), Font::text(13.0), c.look.muted).margin(12.0, 0.0, 0.0, 0.0));
    let waits = c.say.it("T'attend").to_string();
    texts.push(origin(c, &card.session, &waits, c.look.clay, true, logo, step));
    texts.push(inked(title(&question.text, 16.0), c.look.text).margin(0.0, 1.0, 0.0, 0.0));
    let complete = ask.complete();
    if question.several { texts.push(El::text(c.say.it("Plusieurs réponses possibles"), Font::text(13.0), c.look.muted).across(Place::Start).margin(0.0, 3.0, 0.0, 0.0)); }
    let called = card.what == What::Call;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    if !state.busy && !called { left.push(kit.cap(kit.quiet(c.say.it("Plus tard"), Act::Dismiss(id.clone())), &cap(c, "close"))); }
    if !state.status.is_empty() { left.push(El::text(&state.status, Font::text(13.0), c.look.soft)); }
    if !ask.answers.is_empty() && !state.busy { right.push(kit.plain(None, c.say.it("Retour"), Act::BackAsk)); }
    if !complete {
        right.push(kit.cap(kit.plain(None, c.say.it("Passer"), Act::SkipAsk), &cap(c, "no")));
        if question.several { right.push(kit.cap(kit.main(None, c.say.it("Valider"), Act::Confirm), &cap(c, "yes")).fade(if ask.picked.is_empty() { 0.45 } else { 1.0 })); }
    }
    if !state.busy && !called {
        if card.session.can_call(c.settings) { actions.push(kit.tool("mic", c.say.it("Répondre"), true, Act::Talk(id.clone()))); }
        actions.push(kit.tool("open", c.say.it("Ouvrir"), true, Act::Open(id)));
    }
    let count = question.options.len();
    let across = if room.narrow { 1 } else if count == 4 { 2 } else { count.min(3) };
    let rows = (0..count).step_by(across).map(|from| El::row((from..from + across).map(|i| if i < count { option(ask, i, c).grow() } else { El::filler() }).collect())).collect();
    below.push(El::scroll("choix", 460.0, El::column(rows).margin(10.0, 0.0, 10.0, 8.0)));
    below.push(footer(left, right));
}

fn option(ask: &Ask, rank: usize, c: &Context) -> Node {
    let (question, state, complete) = (ask.current(), ask.state(), ask.complete());
    let (label, about) = &question.options[rank];
    let picked = complete && ask.answers.last().is_some_and(|a| a.contains(&rank)) || ask.picked.contains(&rank);
    let mut texts = vec![El::text(label, Font { wraps: true, ..Font::bold(14.0) }, c.look.text)];
    if !about.is_empty() { texts.push(wrapped(about, 12.5, 17.0, c.look.soft).margin(0.0, 1.0, 0.0, 0.0)); }
    let mut row = Vec::new();
    if c.settings.yes("digits") && rank < 9 {
        row.push(El::layer(vec![El::text((rank + 1).to_string(), Font { weight: 2, ..Font::bold(14.0) }, if picked { c.look.ink } else { c.look.clay }).across(Place::Middle)]).wide(24.0).tall(24.0).round(c.look.corner(7.0)).bg(if picked { c.look.clay_fill } else { c.look.glass }).down(Place::Middle).margin(0.0, 0.0, 12.0, 0.0));
    } else if question.several || picked {
        row.push(El::space(18.0, 18.0).round(if question.several { 5.0 } else { 9.0 }).border(if picked { 5.5 } else { 1.5 }, if picked { c.look.clay_fill } else { c.look.muted }).down(Place::Middle).margin(0.0, 0.0, 12.0, 0.0));
    }
    row.push(El::column(texts).down(Place::Middle).grow());
    let tile = El::row(row).least(56.0).pad(14.0, 8.0, 14.0, 9.0).margin(4.0, 4.0, 4.0, 4.0).round(c.look.corner(11.0)).bg(c.look.glass);
    if !state.busy && !complete { tile.press(c.look.glass, c.look.glass_hover, Act::PickOption(rank)) } else if picked { tile } else { tile.fade(0.45) }
}

fn fill_writing(card: &Card, logo: bool, editor: &Rc<RefCell<Editor>>, c: &mut Context, texts: &mut Vec<Node>, actions: &mut Vec<Node>, below: &mut Vec<Node>) {
    let kit = Kit { look: c.look };
    texts.push(origin(c, &card.session, "", c.look.soft, false, logo, None));
    texts.push(inked(title(c.say.it(if card.session.codex { "Écrire à Codex" } else { "Écrire à Claude" }), 16.5), c.look.text).margin(0.0, 1.0, 0.0, 0.0));
    texts.push(wrapped(&card.status, 13.0, 0.0, c.look.muted).margin(0.0, 2.0, 0.0, 0.0));
    actions.push(kit.tool("close", c.say.it("Fermer"), false, Act::CloseMessage));
    editor.borrow_mut().locked = card.busy;
    let field = El::new(Kind::Edit(editor.clone())).down(Place::Middle).grow();
    let send = kit.main(Some("send"), c.say.it("Envoyer"), Act::Submit).margin(10.0, 0.0, 0.0, 0.0).down(Place::End);
    below.push(El::row(vec![field, send]).bg(c.look.well).round(c.look.corner(12.0)).pad(13.0, 4.0, 4.0, 4.0).margin(14.0, 0.0, 14.0, 14.0));
}

pub fn call_tall(room_big: bool, card: &Card) -> f32 { if room_big && card.item.is_none() { CALL } else { 84.0 } }

fn call(card: &Card, room: &Room, c: &mut Context) -> Node {
    let kit = Kit { look: c.look };
    let tall = call_tall(room.big, card);
    let length = (!card.ended).then(|| { let mut l = El::text(format!("{}:{:02}", card.seconds / 60, card.seconds % 60), Font::text(13.0), c.look.muted).margin(10.0, 0.0, 0.0, 0.0); l.min_w = 38.0; l });
    let mut texts = vec![origin(c, &card.session, "", c.look.soft, false, room.big, length)];
    if card.prompting { texts.push(El::text(c.say.it(if card.session.codex { "Dis « T'as fait quoi ? »" } else { "Dis « Alors ? »" }), Font { face: Face::Title, size: 23.0, weight: 2, wraps: true, line: 0.0 }, c.look.clay).margin(0.0, 1.0, 0.0, 0.0)); }
    texts.push(wrapped(&card.status, if card.prompting { 13.0 } else { 14.5 }, if card.prompting { 18.0 } else { 20.0 }, if card.prompting { c.look.muted } else { c.look.text }).margin(0.0, 2.0, 0.0, 0.0));
    let mut row = vec![El::space(if !room.hero { 24.0 } else if tall == CALL { 160.0 } else { 104.0 }, 1.0), El::column(texts).down(Place::Middle).margin(0.0, 8.0, 14.0, 8.0).grow()];
    if !card.ended {
        row.push(El::new(Kind::Wave).wide(150.0).tall(30.0).down(Place::Middle).margin(0.0, 0.0, 14.0, 0.0));
        row.push(kit.cap(kit.button(Some("hang"), c.say.it("Raccrocher"), SNOW, RED, RED_HOVER, Act::HangUp), &cap(c, "talk")).margin(0.0, 0.0, 18.0, 0.0));
    }
    El::row(row).least(tall)
}

fn item(card: &Card, item: &Arc<Shared>, room: &Room, c: &mut Context) -> Node {
    let kit = Kit { look: c.look };
    let alone = card.what == What::Share;
    let mut tools = Vec::new();
    if card.total > 1 {
        tools.push(kit.tool("left", c.say.it("Précédent"), false, Act::TurnItem(-1)));
        tools.push(El::text(format!("{} / {}", card.place, card.total), Font::text(13.0), c.look.soft));
        tools.push(kit.tool("right", c.say.it("Suivant"), false, Act::TurnItem(1)));
    }
    if alone && card.session.can_write(c.settings) { tools.push(kit.tool("pen", c.say.it("Écrire"), false, Act::Write(card.session.id.clone()))); }
    if item.code.is_some() { tools.push(kit.tool("copy", c.say.it("Copier"), false, Act::CopyItem)); }
    if item.path.is_some() { tools.push(kit.tool("folder", c.say.it("Voir dans le dossier"), false, Act::RevealItem)); }
    if item.is_page() { tools.push(kit.plain(Some("open"), c.say.it("Ouvrir"), Act::OpenItem)); }
    tools.push(kit.tool("close", c.say.it("Fermer"), false, Act::CloseItem));
    let mut names = vec![El::text(&item.title, Font::bold(14.5), c.look.text)];
    if alone { names.push(El::text(&card.session.name, Font::text(12.5), c.look.muted)); }
    let mut bar = vec![El::column(names).down(Place::Middle).margin(0.0, 0.0, 12.0, 0.0).grow()];
    bar.extend(tools.into_iter().map(|t| t.margin(0.0, 0.0, 6.0, 0.0).down(Place::Middle)));
    let mut stack = vec![El::row(bar).tall(if alone { 54.0 } else { 46.0 }).margin(if alone && room.hero { 64.0 } else { 20.0 }, 0.0, 12.0, 0.0)];
    let mut full = false;
    if let Some(p) = item.still() {
        let fit = ((room.wide - 24.0) / p.w as f32).min(520.0 / p.h as f32).min(1.0);
        stack.push(El::new(Kind::Shot(item.clone())).wide((p.w as f32 * fit).max(1.0)).tall((p.h as f32 * fit).max(1.0)).across(Place::Middle));
        full = true;
    } else if let Some(text) = &item.code {
        stack.push(El::column(vec![El::scroll("code", 480.0, El::column(vec![code(text, 13.0, 19.0, c.look.text)]).margin(16.0, 12.0, 16.0, 14.0))]).bg(c.look.well).round(c.look.corner(12.0)).margin(12.0, 0.0, 12.0, 0.0));
        full = true;
    }
    let all = El::column(stack).pad(0.0, 0.0, 0.0, if full { 12.0 } else { 0.0 });
    if alone { all } else { all.line(c.look.line) }
}

pub fn press_allowed(card: &Card, name: &str, s: &crate::settings::Settings) -> Option<Act> {
    if let Some(ask) = &card.ask {
        if !ask.ready() { return None; }
        let digits = digits(card, s);
        return match name {
            "yes" if ask.current().several => Some(Act::Confirm),
            "no" => Some(Act::SkipAsk),
            _ => name.parse::<usize>().ok().filter(|n| (1..=digits).contains(n)).map(|n| Act::PickOption(n - 1)),
        };
    }
    let permit = card.permit.as_ref()?;
    if !permit.session.can_answer(s) || !permit.request.complete() { return None; }
    match name { "yes" => Some(Act::Decide(true)), "no" => Some(Act::Decide(false)), _ => None }
}

pub fn digits(card: &Card, s: &crate::settings::Settings) -> usize { card.ask.as_ref().filter(|a| s.yes("digits") && !a.state().busy && !a.complete()).map(|a| a.current().options.len().min(9)).unwrap_or(0) }

pub fn needed(card: Option<&Card>, expanded: bool) -> &'static str {
    let asks = card.is_some_and(|k| match (&k.ask, &k.permit) { (Some(a), _) => !a.state().busy && !a.complete(), (_, Some(p)) => !p.state().busy, _ => false });
    match (card.is_some() || expanded, asks) { (_, true) => "list talk close no yes", (true, _) => "list talk close", _ => "list talk" }
}

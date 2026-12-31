use crate::act::{Act, Context};
use crate::archive::{chart, nickname, Books, Ledger};
use crate::dates::{day_name, month_name, today};
use crate::gfx::{Face, Font};
use crate::levels;
use crate::sprites::Wardrobe;
use crate::ui::{El, Kind, Kit, Place};
use crate::usage::{fine, money, short};
use std::collections::HashMap;

type Node = El<Act>;

const CHART: f32 = 138.0;
const SCALE: f32 = 62.0;
const HALL: f32 = 272.0;

pub struct State {
    pub books: Option<Books>,
    pub percent: u32,
    pub period: i32,
    pub by_session: bool,
    pub trophies: bool,
    pub ceilings: bool,
    pub stats: bool,
    pub board: crate::postcard::Board,
    pub limits: Vec<crate::limits::Limit>,
    pub viewed: usize,
    pub slot: Option<usize>,
    pub sharing: bool,
    pub making: bool,
    pub notice: String,
    pub preview: Option<std::sync::Arc<crate::ui::Picture>>,
    pub thumb: Option<std::sync::Arc<crate::ui::Picture>>,
}

impl State {
    pub fn new() -> State { State { books: None, percent: 0, period: 0, by_session: true, trophies: false, ceilings: false, stats: true, board: Default::default(), limits: Vec::new(), viewed: 0, slot: None, sharing: false, making: false, notice: String::new(), preview: None, thumb: None } }

    pub fn level(&self) -> usize { self.books.as_ref().map_or(0, |b| levels::of(b.all.total.all())) }

    pub fn clip(&self) -> Option<&'static str> { if self.ceilings || self.sharing && self.stats { None } else if self.books.is_none() { Some(levels::SEARCHING) } else if self.trophies { Some(levels::ALL[self.viewed].2) } else { None } }
}

fn label(text: &str, size: f32, bold: bool, color: u32) -> Node { El::text(text, if bold { Font::bold(size) } else { Font::text(size) }, color) }

fn centered(text: &str, size: f32, color: u32, above: f32) -> Node { label(text, size, false, color).across(Place::Middle).margin(12.0, above, 12.0, 0.0) }

fn hero(size: f32) -> Node { El { w: Some(size), h: Some(size), across: Place::Middle, ..El::new(Kind::Mascot) } }

pub fn build(st: &State, c: &mut Context, wide: f32, tall: f32) -> Node {
    let look = c.look;
    let kit = Kit { look };
    let mut left = vec![El::text(c.say.it(if st.sharing { "Partager" } else { "Tokens" }), Font { face: Face::Title, ..Font::bold(20.0) }, look.text).margin(0.0, 0.0, 14.0, 0.0)];
    let mut right = Vec::new();
    let counted = st.books.as_ref().is_some_and(|b| b.all.total.all() > 0);
    if st.sharing { left.push(kit.segment(vec![(c.say.it("Mes stats").into(), st.stats, Act::Recap(true)), (c.say.it("Mon niveau").into(), !st.stats, Act::Recap(false))])); }
    if st.sharing && st.stats { right.push(crate::postcard::periods(&st.board, c).margin(0.0, 0.0, 12.0, 0.0)); }
    if !st.sharing { left.push(crate::gauges::choices(&kit, st.trophies, st.ceilings, counted || st.books.is_none(), c.say)); }
    if counted && !st.ceilings {
        if st.sharing && !st.stats || !st.sharing && !st.trophies { right.push(kit.segment([(1, "Aujourd'hui"), (7, "7 jours"), (30, "30 jours"), (0, "Depuis le début")].map(|(n, t)| (c.say.it(t).to_string(), st.period == n, Act::Period(n))).to_vec()).margin(0.0, 0.0, 12.0, 0.0)); }
    }
    if (counted || st.sharing) && !st.ceilings { right.push(if st.sharing { kit.plain(Some("left"), c.say.it("Retour"), Act::Sharing(false)) } else { kit.plain(Some("share"), c.say.it("Partager"), Act::Sharing(true)) }.margin(0.0, 0.0, 8.0, 0.0)); }
    right.push(kit.tool("close", c.say.it("Fermer"), false, Act::Close));
    let mut parts = left;
    parts.push(El::filler());
    parts.extend(right);
    let top = El::row(parts).tall(40.0).margin(28.0, 16.0, 16.0, 0.0);

    if st.sharing && st.stats { return El::column(vec![top, sharing(st, tall, c).margin(28.0, 12.0, 28.0, 20.0).grow()]); }
    if st.ceilings { return El::column(vec![top, crate::gauges::board(&st.limits, c).margin(28.0, 16.0, 28.0, 24.0).grow()]); }

    let Some(books) = &st.books else {
        let text = if st.percent > 0 { c.say.with("Je lis tes sessions… {0} %", &[&st.percent.to_string()]) } else { c.say.it("Je compte tes tokens…").into() };
        let rail = El::layer(vec![El::space(260.0 * st.percent as f32 / 100.0, 8.0).round(4.0).bg(look.clay).across(Place::Start)]).wide(260.0).tall(8.0).round(4.0).bg(look.glass).margin(0.0, 16.0, 0.0, 30.0).across(Place::Middle).fade(if st.percent > 0 { 1.0 } else { 0.0 });
        let middle = El::column(vec![hero(330.0), label(&text, 15.0, false, look.soft).across(Place::Middle).margin(0.0, 18.0, 0.0, 0.0), rail]).across(Place::Middle).down(Place::Middle);
        return El::layer(vec![middle, top.down(Place::Start)]);
    };
    if !counted { return El::column(vec![top, centered(c.say.it("Aucun token compté pour l'instant."), 15.0, look.soft, 0.0).down(Place::Middle).grow()]); }
    let inside = if st.sharing { sharing(st, tall, c) } else if st.trophies { trophies(st, books, c, wide - 56.0, tall - 92.0) } else { usage(st, books, c) };
    El::column(vec![top, inside.margin(28.0, 12.0, 28.0, 24.0).grow()])
}

fn sharing(st: &State, tall: f32, c: &Context) -> Node {
    let kit = Kit { look: c.look };
    let wide = 700.0f32.min((tall - 196.0) * 16.0 / 9.0);
    let picture = if st.stats { crate::postcard::view(&st.board, tall, c) } else { El::new(Kind::Picture(st.thumb.clone())).wide(wide).tall(wide * 9.0 / 16.0).round(18.0) };
    let (copy, save, notice) = if st.stats { (Act::RecapCopy, Act::RecapSave, &st.board.notice) } else { (Act::CopyShare, Act::SaveShare, &st.notice) };
    let row = vec![kit.main(Some("copy"), c.say.it("Copier l'image"), copy), kit.plain(None, c.say.it("Enregistrer"), save).margin(8.0, 0.0, 0.0, 0.0), kit.plain(None, c.say.it("GIF animé"), Act::MakeGif).margin(8.0, 0.0, 0.0, 0.0)];
    let below = if notice.is_empty() { centered(c.say.it("Le nom de tes sessions n'apparaît pas dessus."), 13.0, c.look.muted, 12.0) } else { centered(notice, 13.0, c.look.text, 12.0) };
    El::column(vec![picture.across(Place::Middle), El::row(row).across(Place::Middle).margin(0.0, 18.0, 0.0, 0.0), below]).down(Place::Middle)
}

fn panel(inside: Node, pad: [f32; 4], c: &Context) -> Node { El::column(vec![inside.grow()]).pad(pad[0], pad[1], pad[2], pad[3]).bg(c.look.raised).round(c.look.corner(14.0)) }

fn trophies(st: &State, books: &Books, c: &mut Context, wide: f32, tall: f32) -> Node {
    let look = c.look;
    let reached = st.level();
    let side = (tile_side(wide, tall) * c.zoom).round() as usize;
    let shown = side as f32 / c.zoom;
    let s = c.settings;
    let mut rows = Vec::new();
    for r in 0..5 {
        let mut row = Vec::new();
        for i in r * 6..r * 6 + 6 {
            let (name, from, clip) = levels::ALL[i];
            let open = i <= reached;
            let shade = if open { None } else { Some(if look.palette.light { 0xC4 } else { 0x4A }) };
            let key = format!("trophee|{clip}|{open}|{}|{}|{:?}|{}|{}|{:?}|{}", s.mascot_id, s.color.id, s.mascot_color.as_ref().map(|d| &d.id), s.mascot_coat, s.mascot_worn.join(","), s.worn, look.palette.light);
            let picture = c.gallery.as_mut().and_then(|g| g.get(key, || Wardrobe::of(s), clip, true, shade, side));
            let inside = if picture.is_none() && !open { El::text("?", Font::text(24.0), look.muted).across(Place::Middle) } else { El { across: Place::Middle, down: Place::Middle, ..El::new(Kind::Picture(picture)) }.wide(shown).tall(shown) };
            let tip = if open { c.say.it(name).to_string() } else { c.say.with("À débloquer à {0} tokens", &[&short(from, c.say.tongue)]) };
            let mut tile = El::layer(vec![inside]).bg(look.raised).round(look.corner(12.0)).border(2.0, if i == st.viewed { look.clay_fill } else { 0 }).margin(4.0, 4.0, 4.0, 4.0).tip(tip).grow();
            if open { tile = tile.press(look.raised, look.glass, Act::Level(i)); }
            row.push(tile);
        }
        rows.push(El::row(row).down(Place::Fill).grow());
    }
    let (name, from, _) = levels::ALL[st.viewed];
    let total = books.all.total.all();
    let size = (tall - 190.0).clamp(160.0, 240.0);
    let next = levels::ALL.get(reached + 1);
    let done = next.map_or(1.0, |n| (total - levels::ALL[reached].1) as f32 / (n.1 - levels::ALL[reached].1) as f32);
    let hall = El::column(vec![
        hero(size),
        El::text(c.say.it(name), Font { face: Face::Title, ..Font::bold(18.0) }, look.text).across(Place::Middle).margin(12.0, 8.0, 12.0, 0.0),
        centered(&c.say.with("Niveau {0} sur {1}", &[&(st.viewed + 1).to_string(), "30"]), 13.0, look.muted, 1.0),
        centered(&c.say.with("Débloqué à {0}", &[&short(from, c.say.tongue)]), 13.0, look.soft, 8.0),
        El::layer(vec![El::space((200.0 * done).max(8.0), 8.0).round(4.0).bg(look.clay_fill).across(Place::Start)]).wide(200.0).tall(8.0).round(4.0).bg(look.glass).margin(0.0, 30.0, 0.0, 0.0).across(Place::Middle),
        centered(&c.say.with("{0} tokens au total", &[&fine(total, c.say.tongue)]), 13.0, look.text, 9.0),
        centered(&match next { None => c.say.it("Niveau maximum").to_string(), Some(n) => c.say.with("{0} à {1}", &[c.say.it(n.0), &short(n.1, c.say.tongue)]) }, 13.0, look.muted, 1.0),
    ]).down(Place::Middle);
    El::row(vec![El::column(rows).margin(-4.0, -4.0, 10.0, -4.0).grow(), panel(hall, [8.0, 0.0, 8.0, 10.0], c).wide(HALL)])
}

fn tile_side(wide: f32, tall: f32) -> f32 { ((wide - HALL - 6.0) / 6.0 - 12.0).min((tall + 8.0) / 5.0 - 12.0).max(40.0) }

fn usage(st: &State, books: &Books, c: &mut Context) -> Node {
    let look = c.look;
    let tongue = c.say.tongue;
    let shown = books.of(st.period);
    let currency = c.currency();
    let since = books.all.since.unwrap_or_else(today);
    let when = if st.period == 1 { c.say.it("tokens aujourd'hui").to_string() } else { c.say.with("tokens depuis le {0}", &[&day_name(if st.period == 0 { since } else { today() + 1 - st.period }, true, tongue)]) };
    let mut under = vec![label(&when, 14.0, false, look.soft)];
    if currency != "none" { under.push(label(&money(shown.total.cost, currency, tongue), 14.0, false, look.clay).margin(10.0, 0.0, 0.0, 0.0).tip(c.say.it("Ce que tes tokens coûteraient au prix public de l'API Claude. Avec un abonnement, ce n'est pas ce que tu paies."))); }
    let total = El::column(vec![El::text(fine(shown.total.all(), tongue), Font { face: Face::Title, ..Font::bold(38.0) }, look.text).margin(-1.0, -4.0, 0.0, 0.0).across(Place::Start), El::row(under)]).down(Place::Start);
    let mut parts = Vec::new();
    if let Some(codex) = &shown.codex {
        for (of_codex, tokens, cost) in [(false, shown.total.all() - codex.total.all(), shown.total.cost - codex.total.cost), (true, codex.total.all(), codex.total.cost)] {
            let mut row = vec![El::layer(vec![El::picture(c.logo(of_codex as u8, 20.0), 20.0)]).wide(30.0), label(if of_codex { "Codex" } else { "Claude Code" }, 14.0, false, look.soft).wide(104.0), El::layer(vec![label(&fine(tokens, tongue), 14.0, true, look.text).across(Place::End)]).wide(82.0)];
            if currency != "none" { row.push(El::layer(vec![label(&money(cost, currency, tongue), 13.0, false, look.muted).across(Place::End)]).wide(84.0)); }
            row.push(El::layer(vec![El::space(10.0, 10.0).round(3.0).bg(if of_codex { look.ash } else { look.clay_fill }).across(Place::End).down(Place::Middle)]).wide(22.0));
            parts.push(El::row(row).tall(28.0));
        }
    } else {
        for (name, n) in [("Écrits par Claude", shown.total.written), ("Lus par Claude", shown.total.read), ("Relus depuis le cache", shown.total.cached)] {
            parts.push(El::row(vec![label(c.say.it(name), 14.0, false, look.soft).grow(), El::layer(vec![label(&fine(n, tongue), 14.0, true, look.text).across(Place::End)]).wide(82.0)]).margin(0.0, 0.0, 0.0, 3.0));
        }
    }
    let mut stack = vec![El::row(vec![total, El::filler(), El::column(parts).down(Place::Start).margin(0.0, 2.0, 0.0, 0.0)])];
    stack.extend(days(st, books, c));
    let first = El::column(stack).pad(20.0, 16.0, 20.0, 14.0).bg(look.raised).round(look.corner(14.0));
    El::column(vec![first, panel(ranking(st, books, shown, c), [20.0, 10.0, 10.0, 8.0], c).margin(0.0, 14.0, 0.0, 0.0).grow()])
}

fn rounded(step: f64) -> f64 {
    if step <= 0.0 { return 1.0; }
    let unit = 10f64.powf(step.log10().floor());
    [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0].into_iter().find(|n| n * unit >= step * 0.999).unwrap_or(10.0) * unit
}

fn days(st: &State, books: &Books, c: &Context) -> Vec<Node> {
    let look = c.look;
    let tongue = c.say.tongue;
    let bars = chart(books, st.period, today());
    let name = |i: usize| if bars.by_month { month_name(bars.starts[i], tongue) } else { day_name(bars.starts[i], false, tongue) };
    let highest = bars.amounts.iter().copied().max().unwrap_or(0);
    let best = bars.amounts.iter().position(|a| *a == highest).unwrap_or(0);
    let record = c.say.with(if bars.by_month { "Record : {1} en {0}" } else { "Record : {1} le {0}" }, &[&name(best), &fine(highest, tongue)]);
    let (told, ink) = match st.slot.filter(|i| *i < bars.starts.len()) { Some(i) => (c.say.with("{0} : {1}", &[&name(i), &fine(bars.amounts[i], tongue)]), look.text), None => (record, look.muted) };
    let step = rounded(highest as f64 / 3.0);
    let top = (step * 3.0).max(1.0);
    let mut plot = Vec::new();
    for i in 0..=3 {
        let y = CHART * (1.0 - i as f32 / 3.0);
        plot.push(El::column(vec![]).tall(1.0).bg(look.line).down(Place::Start).margin(0.0, (y - 1.0).max(0.0), SCALE, 0.0));
        plot.push(label(&if i == 0 { "0".into() } else { short((step * i as f64) as i64, tongue) }, 12.0, false, look.muted).across(Place::End).down(Place::Start).margin(0.0, y - 9.0, 0.0, -20.0));
    }
    let last = bars.starts.len() - 1;
    let slots = bars.amounts.iter().zip(&bars.codex).enumerate().map(|(i, (all, codex))| {
        let fade = if st.period != 1 || i == last { 1.0 } else { 0.35 };
        let tall = |n: i64| if n == 0 { 0.0 } else { (CHART * (n as f64 / top) as f32).max(2.0) };
        let over = tall(*codex);
        let whole = tall(*all);
        let under = if over > 0.0 { (whole - over - 1.0).max(0.0) } else { whole };
        let draw = { let (ash, clay) = (look.ash, look.clay_fill); El::new(Kind::Draw(std::rc::Rc::new(move |g: &crate::gfx::Painter, r: crate::gfx::Rect| {
            use windows::core::Interface;
            let w = (r.w - 4.0).min(52.0);
            let x = r.x + (r.w - w) / 2.0;
            let floor = r.y + r.h;
            let bar = |y: f32, h: f32, color: u32, round: f32| g.fill(crate::gfx::Rect { x, y, w, h }, [round, round, 0.0, 0.0], &g.solid(crate::look::veil(color, (255.0 * fade) as u32)).cast().unwrap());
            if under > 0.0 { bar(floor - under, under, clay, if over > 0.0 { 0.0 } else { 4.0 }); }
            if over > 0.0 { bar(floor - under - if under > 0.0 { 1.0 } else { 0.0 } - over, over, ash, 4.0); }
        }))) };
        El { hover: Some(look.glass.into()), ..El::layer(vec![draw]) }.hint(Act::Slot(i)).grow()
    }).collect();
    plot.push(El::row(slots).margin(0.0, 0.0, SCALE, 0.0));
    let ends = El::row(vec![label(&name(0), 12.5, false, look.muted).grow(), label(&if bars.by_month { name(last) } else { c.say.it("Aujourd'hui").into() }, 12.5, false, look.muted)]).margin(0.0, 6.0, SCALE, 0.0);
    vec![label(&told, 12.5, false, ink).across(Place::Start).margin(0.0, 8.0, 0.0, 12.0), El::layer(plot).tall(CHART), ends]
}

fn ranking(st: &State, books: &Books, shown: &Ledger, c: &mut Context) -> Node {
    let look = c.look;
    let kit = Kit { look };
    let tongue = c.say.tongue;
    let level = st.level();
    let shares: Vec<(String, i64, f64, bool)> = if st.by_session { shown.sessions.clone() } else {
        let mut all: HashMap<String, (i64, f64, bool)> = HashMap::new();
        for (m, u) in shown.models.iter().filter(|m| m.1.all() > 0) { let sum = all.entry(nickname(m)).or_insert((0, 0.0, !m.starts_with("claude"))); sum.0 += u.all(); sum.1 += u.cost; }
        let mut all: Vec<_> = all.into_iter().map(|(n, (t, p, x))| (n, t, p, x)).collect();
        all.sort_by_key(|s| std::cmp::Reverse(s.1));
        all
    };
    let s = c.settings;
    let side = (46.0 * c.zoom).ceil() as usize;
    let clip = levels::ALL[level].2;
    let key = format!("rang|{clip}|{}|{}|{:?}|{}|{}|{:?}|{side}", s.mascot_id, s.color.id, s.mascot_color.as_ref().map(|d| &d.id), s.mascot_coat, s.mascot_worn.join(","), s.worn);
    let picture = c.gallery.as_mut().and_then(|g| g.get(key, || Wardrobe::of(s), clip, true, None, side));
    let trophy = El::row(vec![El::picture(picture, 46.0).margin(0.0, -6.0, 6.0, -6.0), label(&c.say.with("Niveau {0}, {1}", &[&(level + 1).to_string(), c.say.it(levels::ALL[level].0)]), 14.0, false, look.soft), El::icon("right", 16.0, look.muted).margin(8.0, 1.0, 0.0, 0.0)])
        .tall(34.0).round(look.corner(9.0)).pad(8.0, 0.0, 8.0, 0.0).press(0, look.glass, Act::Trophies(true));
    let top = El::row(vec![kit.segment(vec![(c.say.it("Par session").into(), st.by_session, Act::BySession(true)), (c.say.it("Par modèle").into(), !st.by_session, Act::BySession(false))]), El::filler(), trophy]).margin(0.0, 0.0, 10.0, 8.0);
    let highest = shares.first().map_or(1, |s| s.1.max(1));
    let currency = c.currency();
    let mut rows: Vec<Node> = Vec::new();
    for (name, tokens, cost, codex) in &shares {
        let part = (*tokens as f32 / highest as f32).max(0.004);
        let bar = El::layer(vec![El::row(vec![El::column(vec![]).tall(6.0).round(3.0).bg(if *codex { look.ash } else { look.clay_fill }).share(part), El::column(vec![]).share((1.0 - part).max(0.0001))])]).tall(6.0).round(3.0).bg(look.glass).down(Place::Middle).grow();
        let mut row = vec![El::layer(vec![El::picture(c.logo(*codex as u8, 22.0), 22.0).across(Place::Start)]).wide(34.0), El::row(vec![label(name, 14.0, true, look.text).grow()]).wide(216.0).pad(0.0, 0.0, 14.0, 0.0).tip(name.clone()), bar, El::layer(vec![label(&fine(*tokens, tongue), 14.0, true, look.text).across(Place::End)]).wide(92.0)];
        if currency != "none" { row.push(El::layer(vec![label(&money(*cost, currency, tongue), 13.0, false, look.muted).across(Place::End)]).wide(92.0)); }
        rows.push(El::row(row).tall(37.0).line(look.line));
    }
    rows.push(label(c.say.it(if st.by_session && st.period == 0 && books.all.forgotten { "Les sessions effacées ne sont pas dans ce classement." } else { "Sessions de cet ordinateur, cache compris." }), 12.5, false, look.muted).margin(0.0, 8.0, 0.0, 0.0));
    El::column(vec![top, El::scroll("rang", 0.0, El::column(rows).margin(0.0, 0.0, 10.0, 0.0)).grow()])
}

use crate::act::{Act, Context};
use crate::dates::{clock, day_name, format, local_day};
use crate::gfx::{Face, Font};
use crate::limits::{key, Gauge, Limit, Notice, Span, Step, FOLLOWED, NAMES};
use crate::look::Look;
use crate::say::Say;
use crate::sessions::{now, Session};
use crate::ui::{El, Kit, Place};

type Node = El<Act>;

pub fn ink(used: f64, look: &Look, usual: u32) -> u32 { if used >= 95.0 { look.lost } else if used >= 80.0 { look.amber } else { usual } }

pub fn part(used: f64, say: &Say) -> String {
    if used > 0.0 && used < 1.0 { return say.with("Moins de {0}", &[&say.with("{0} %", &["1"])]); }
    say.with("{0} %", &[&format!("{:.0}", used.floor())])
}

pub fn when(back: f64, say: &Say) -> String {
    let (day, today, time) = (local_day(back), local_day(now()), clock(back, say.tongue));
    match day - today {
        ..=0 => say.with("à {0}", &[&time]),
        1 => say.with("demain à {0}", &[&time]),
        2..=6 => say.with("{0} à {1}", &[&format(day, "dddd", say.tongue), &time]),
        _ => say.with("le {0} à {1}", &[&day_name(day, false, say.tongue), &time]),
    }
}

fn of(g: &Gauge, say: &Say) -> String {
    let span = say.it(match g.span { Span::Hours => "des 5 h", Span::Week => "de la semaine", Span::Month => "du mois" });
    if g.only.is_empty() { span.into() } else { format!("{span} ({})", g.only) }
}

pub fn told(l: &Limit, g: &Gauge, say: &Say) -> String {
    if let Some((until, _)) = l.blocked { return say.with("Limite atteinte, repart {0}", &[&when(until, say)]); }
    let start = format!("{} {}", part(g.used, say), of(g, say));
    if g.back > 0.0 { say.with("{0}, repart {1}", &[&start, &when(g.back, say)]) } else { start }
}

pub fn seen(g: &Gauge, say: &Say) -> String {
    let ago = now() - g.seen;
    if ago < 120.0 { say.it("à l'instant").into() } else { say.with("vu {0}", &[&when_seen(g.seen, say)]) }
}

fn when_seen(at: f64, say: &Say) -> String {
    let day = local_day(at);
    if day == local_day(now()) { say.with("à {0}", &[&clock(at, say.tongue)]) } else { say.with("le {0} à {1}", &[&day_name(day, false, say.tongue), &clock(at, say.tongue)]) }
}

pub fn bar(used: f64, look: &Look) -> Node {
    let full = (used as f32 / 100.0).clamp(0.012, 1.0);
    El::layer(vec![El::row(vec![El::column(vec![]).tall(6.0).round(3.0).bg(ink(used, look, look.ash)).share(full), El::column(vec![]).share((1.0 - full).max(0.0001))])]).tall(6.0).round(3.0).bg(look.glass).down(Place::Middle)
}

pub fn row(l: &Limit, named: bool, short: bool, c: &mut Context) -> Option<Node> {
    let g = l.worst()?;
    let (look, say) = (c.look, c.say);
    let mut row = Vec::new();
    if named { row.push(El::picture(c.logo(l.brand, 18.0), 18.0).margin(0.0, 0.0, 10.0, 0.0)); }
    row.push(bar(g.used, look).grow().margin(0.0, 0.0, 12.0, 0.0));
    if let Some((until, _)) = l.blocked { row.push(El::text(if short { say.it("Limite atteinte").to_string() } else { say.with("Limite atteinte, repart {0}", &[&when(until, say)]) }, Font::bold(12.5), look.lost)); }
    else {
        row.push(El::text(part(g.used, say), Font::bold(12.5), ink(g.used, look, look.text)).margin(0.0, 0.0, 4.0, 0.0));
        let rest = of(g, say);
        row.push(El::text(if short || g.back == 0.0 { rest } else { say.with("{0}, repart {1}", &[&rest, &when(g.back, say)]) }, Font::text(12.5), look.muted));
    }
    let tip = l.gauges.iter().map(|g| told(l, g, say)).chain([seen(g, say)]).collect::<Vec<_>>().join("\n");
    Some(El::row(row).tall(24.0).pad(6.0, 0.0, 6.0, 0.0).round(look.corner(8.0)).press(0, look.row_hover, Act::Limits(true)).tip(tip))
}

pub fn pill(all: &[Limit], c: &mut Context) -> Option<(u8, String, u32)> {
    if let Some((l, until)) = all.iter().filter_map(|l| l.blocked.map(|b| (l, b.0))).max_by(|a, b| a.1.total_cmp(&b.1)) {
        let day = local_day(until);
        return Some((l.brand, if day == local_day(now()) || until - now() < 43200.0 { clock(until, c.say.tongue) } else { format(day, "ddd", c.say.tongue) }, c.look.lost));
    }
    let (l, g) = all.iter().filter_map(|l| l.worst().map(|g| (l, g))).max_by(|a, b| a.1.used.total_cmp(&b.1.used)).filter(|x| x.1.used >= 80.0)?;
    Some((l.brand, part(g.used, c.say), ink(g.used, c.look, c.look.text)))
}

pub fn session(n: &Notice) -> Session {
    let mut s = Session::new(format!("limite-{}-{:?}", n.brand, n.step), NAMES[n.brand as usize].into(), n.brand == 1);
    s.other = if n.brand > 1 { n.brand } else { 0 };
    s
}

pub fn heading(n: &Notice, c: &Context) -> (&'static str, u32, u32) {
    match n.step {
        Step::Near(95) => ("Presque à la limite", c.look.lost, c.look.alarm),
        Step::Near(_) => ("Bientôt la limite", c.look.amber, c.look.alert),
        Step::Blocked => ("Limite atteinte", c.look.lost, c.look.alarm),
        Step::Back => ("De retour", c.look.green, c.look.finished),
    }
}

pub fn message(n: &Notice, c: &Context) -> (String, String) {
    let (say, g) = (c.say, &n.gauge);
    let back = if g.back > 0.0 { say.with("Ça repart {0}.", &[&when(g.back, say)]) } else { String::new() };
    match n.step {
        Step::Near(_) => (say.with(match g.span { Span::Hours => "{0} de tes 5 heures", Span::Week => "{0} de ta semaine", Span::Month => "{0} de ton mois" }, &[&part(g.used, say)]) + &if g.only.is_empty() { String::new() } else { format!(" ({})", g.only) }, back),
        Step::Blocked => (say.with("{0} repart {1}", &[NAMES[n.brand as usize], &when(g.back, say)]), if c.settings.yes(key(n.brand as usize, "back")) { say.it("Je te préviens quand c'est bon.").into() } else { String::new() }),
        Step::Back => (say.it("C'est reparti").into(), say.it("Tu peux relancer tes sessions.").into()),
    }
}

fn label(text: &str, size: f32, bold: bool, color: u32) -> Node { El::text(text, if bold { Font::bold(size) } else { Font::text(size) }, color) }

fn meter(g: &Gauge, blocked: bool, c: &Context) -> Node {
    let (look, say) = (c.look, c.say);
    let mut name = say.it(match g.span { Span::Hours => "5 heures", Span::Week => "Semaine", Span::Month => "Mois" }).to_string();
    if !g.only.is_empty() { name = format!("{name} ({})", g.only); }
    let used = if g.used > 0.0 && g.used < 1.0 { format!("< {}", say.with("{0} %", &["1"])) } else { part(g.used, say) };
    let head = El::row(vec![label(&name, 14.0, false, look.soft).down(Place::End).margin(0.0, 0.0, 0.0, 4.0).grow(), El::text(used, Font { face: Face::Title, ..Font::bold(24.0) }, ink(g.used, look, look.text))]);
    let below = if g.back > 0.0 { say.with(if blocked { "Limite atteinte, repart {0}" } else { "Repart {0}" }, &[&when(g.back, say)]) } else { say.it(if g.span == Span::Month { "Date et semaine : page « Limites » de Vibe" } else { "Reparti de zéro" }).into() };
    El::column(vec![head, bar(g.used, look).margin(0.0, 6.0, 0.0, 8.0), El::text(below, Font { wraps: true, ..Font::text(13.0) }, if blocked { look.lost } else { look.muted })]).margin(0.0, 16.0, 0.0, 0.0)
}

pub fn board(all: &[Limit], c: &mut Context) -> Node {
    let look = c.look;
    let present = [true, crate::codex::present(), false, crate::able::talks() && crate::vibe::present()];
    let mut tiles = Vec::new();
    for b in FOLLOWED.into_iter().filter(|b| present[*b] || all.iter().any(|l| l.brand as usize == *b)) {
        let found = all.iter().find(|l| l.brand as usize == b);
        let mut top = vec![El::picture(c.logo(b as u8, 24.0), 24.0).margin(0.0, 0.0, 11.0, 0.0), label(NAMES[b], 16.0, true, look.text).grow()];
        if let Some(g) = found.and_then(|l| l.gauges.iter().max_by(|a, b| a.seen.total_cmp(&b.seen))) { top.push(label(&seen(g, c.say), 13.0, false, look.muted)); }
        let mut inside = vec![El::row(top)];
        match found {
            Some(l) => inside.extend(l.gauges.iter().map(|g| meter(g, l.blocked.is_some_and(|b| b.1 == g.span), c))),
            None => inside.push(El::text(if c.settings.yes(key(b, "")) && b == 0 && !crate::able::talks() { c.say.it("Klaybou le demande à Claude Code, qui doit être installé.").into() } else if c.settings.yes(key(b, "")) { c.say.with("Rien à lire pour l'instant. Ouvre {0} et garde sa fenêtre ouverte.", &[NAMES[b]]) } else { c.say.with("Coupé dans les réglages de {0}.", &[NAMES[b]]) }, Font { wraps: true, ..Font::text(13.5) }, look.muted).margin(0.0, 14.0, 0.0, 0.0)),
        }
        tiles.push(El::column(inside).pad(20.0, 18.0, 20.0, 20.0).bg(look.raised).round(look.corner(14.0)).margin(if tiles.is_empty() { 0.0 } else { 14.0 }, 0.0, 0.0, 0.0).grow());
    }
    let mut stack = vec![El::row(tiles)];
    if crate::gemini::present() { stack.push(El::row(vec![El::picture(c.logo(2, 20.0), 20.0).margin(0.0, 0.0, 10.0, 0.0), label(c.say.it("Gemini n'affiche pas sa limite, Klaybou ne peut donc pas la suivre."), 13.5, false, look.muted)]).margin(4.0, 16.0, 0.0, 0.0)); }
    El::column(stack)
}

pub fn choices(kit: &Kit, trophies: bool, limits: bool, counted: bool, say: &Say) -> Node {
    let mut all = vec![(say.it("Usage").to_string(), !trophies && !limits, Act::Trophies(false)), (say.it("Limites").to_string(), limits, Act::Limits(true))];
    if counted { all.push((say.it("Trophées").to_string(), trophies && !limits, Act::Trophies(true))); }
    kit.segment(all)
}

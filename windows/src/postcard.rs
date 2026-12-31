use crate::act::{Act, Context};
use crate::dates::{day_name, today};
use crate::gfx::{Face, Font, Painter, Rect};
use crate::recap::{Recap, PERIODS};
use crate::share;
use crate::sprites::Wardrobe;
use crate::ui::{El, Kind, Kit, Picture, Place};
use crate::usage::fine;
use std::path::PathBuf;
use std::sync::Arc;
use windows::core::Interface;

type Node = El<Act>;

const SIZE: (f32, f32) = (540.0, 675.0);
const HERO: f32 = 212.0;
const FLOOR: f32 = 28.0 + 196.0;

pub struct Board { pub days: i32, pub percent: u32, pub ready: bool, pub picture: Option<Arc<Picture>>, pub thumb: Option<Arc<Picture>>, pub notice: String }

impl Default for Board { fn default() -> Board { Board { days: 7, percent: 0, ready: false, picture: None, thumb: None, notice: String::new() } } }

fn label(text: &str, size: f32, bold: bool, color: u32) -> Node { El::text(text, if bold { Font::bold(size) } else { Font::text(size) }, color) }

fn figure(text: &str, size: f32, color: u32) -> Node { El::text(text, Font { face: Face::Title, ..Font::bold(size) }, color).across(Place::Start) }

pub fn lasted(seconds: f64) -> String {
    let minutes = (seconds / 60.0).round() as i64;
    if seconds < 60.0 { format!("{} s", seconds.round()) } else if minutes < 60 { format!("{minutes} min") } else { format!("{} h {:02}", minutes / 60, minutes % 60) }
}

fn at_hour(hour: u32, tongue: &str) -> String {
    match tongue { "fr" => format!("{hour} h"), "en" => format!("{} {}", (hour + 11) % 12 + 1, if hour < 12 { "AM" } else { "PM" }), "ja" | "zh" => format!("{hour}時").replace('時', if tongue == "ja" { "時" } else { "点" }), "ko" => format!("{hour}시"), _ => format!("{hour:02}:00") }
}

fn tile(value: &str, name: &str, wide: f32, c: &Context) -> Node {
    let natural = c.gfx.measure(value, Font { face: Face::Title, ..Font::bold(33.0) }).0;
    let size = 33.0 * ((wide - 26.0) / natural.max(1.0)).min(1.0);
    El::column(vec![figure(value, size, c.look.text).tall(44.0), label(c.say.it(name), 14.5, false, c.look.soft).across(Place::Start).margin(1.0, 1.0, 0.0, 0.0)]).pad(18.0, 21.0, 6.0, 22.0).bg(c.look.raised).round(20.0).wide(wide)
}

fn card(r: &Recap, hero: Option<Arc<Picture>>, c: &Context) -> Node {
    let (look, say) = (c.look, c.say);
    let title = say.it(match r.days { 1 => "Ma journée avec Claude", 7 => "Ma semaine avec Claude", _ => "Mon mois avec Claude" });
    let (from, to) = (day_name(today() + 1 - r.days, false, say.tongue), day_name(today(), false, say.tongue));
    let when = if r.days == 1 { to } else { say.with("Du {0} au {1}", &[&from, &to]) };
    let head = El::column(vec![El::text(title, Font { face: Face::Title, size: if matches!(say.tongue, "ja" | "ko" | "zh" | "hi") { 35.0 } else { 41.0 }, weight: 1, wraps: true, line: 49.0 }, look.text), El::text(&when, Font { wraps: true, ..Font::text(16.5) }, look.soft).margin(1.0, 7.0, 0.0, 0.0)]).wide(272.0).down(Place::Middle);
    let top = El::layer(vec![head.across(Place::Start), El::picture(hero, HERO).across(Place::End).down(Place::End).margin(0.0, 0.0, -8.0, -13.0)]).tall(196.0);
    let mut work = vec![El::column(vec![figure(&lasted(r.work), 47.0, look.clay), label(say.it("de travail"), 16.0, false, look.soft).across(Place::Start).margin(1.0, 0.0, 0.0, 0.0)]).down(Place::Middle)];
    let highest = r.bars.iter().copied().fold(1.0, f64::max);
    let clay = look.clay;
    let gap = if r.bars.len() > 7 { 2.5 } else { 7.0 };
    let bars = r.bars.iter().map(|w| { let part = (*w / highest) as f32; El::new(Kind::Draw(std::rc::Rc::new(move |g: &Painter, r: Rect| { let h = (r.h * part).max(4.0); let round = (r.w - gap).min(8.0) / 2.0; g.fill(Rect { x: r.x + gap, y: r.y + r.h - h, w: r.w - gap, h }, [round; 4], &g.solid(if part > 0.0 { clay } else { crate::look::veil(clay, 0x40) }).cast().unwrap()); }))).grow() }).collect();
    work.push(El::row(bars).tall(84.0).down(Place::Middle).margin(26.0, 0.0, 0.0, 0.0).grow());
    let work = El::row(work).tall(140.0).pad(22.0, 0.0, 24.0, 0.0).bg(look.raised).round(22.0);
    let gap = |n: Node| n.margin(12.0, 0.0, 0.0, 0.0);
    let first = El::row(vec![tile(&fine(r.tokens, say.tongue), "tokens", 148.0, c), gap(tile(&r.asked.to_string(), if r.asked == 1 { "demande" } else { "demandes" }, 148.0, c)), gap(tile(&r.chats.to_string(), if r.chats == 1 { "discussion" } else { "discussions" }, 148.0, c))]);
    let peak = r.peak.map(|h| at_hour(h, say.tongue)).unwrap_or_else(|| "–".into());
    let second = El::row(vec![tile(&peak, "heure de pointe", 228.0, c), gap(tile(&lasted(r.longest), "la plus longue tâche", 228.0, c))]);
    let mut foot = Vec::new();
    if !r.model.is_empty() { foot.push(label(&say.with("Surtout avec {0}", &[&r.model]), 16.5, true, look.text)); }
    foot.push(El::filler());
    foot.push(label(say.it("Fait avec Klaybou"), 15.0, false, look.muted));
    El::column(vec![top, work.margin(0.0, 0.0, 0.0, 12.0), first, second.margin(0.0, 12.0, 0.0, 0.0), El::filler(), El::row(foot).margin(2.0, 0.0, 2.0, 0.0)]).pad(36.0, 28.0, 36.0, 30.0).wide(SIZE.0).tall(SIZE.1)
}

pub fn draw(all: &[Recap], days: i32, c: &Context) -> Option<Picture> {
    let r = all.iter().find(|r| r.days == days)?;
    let hero = Wardrobe::of(c.settings).still("wave", false, 8, (HERO * 2.0) as usize).map(Arc::new);
    let (mut surface, _) = share::paint(card(r, hero, c), SIZE, HERO, 2.0, c)?;
    Some(Picture { pixels: surface.pixels().to_vec(), w: surface.wide as u32, h: surface.tall as u32 })
}

pub fn animate(all: &[Recap], days: i32, c: &Context, done: impl FnOnce(Option<PathBuf>) + Send + 'static) {
    let painted = all.iter().find(|r| r.days == days).and_then(|r| share::paint(card(r, None, c), SIZE, HERO, share::SHARP, c));
    share::film(painted, "wave", HERO, FLOOR, 8, c, done);
}

pub fn size(tall: f32) -> (f32, f32) { let h = (tall - 196.0).clamp(300.0, SIZE.1); (h * SIZE.0 / SIZE.1, h) }

pub fn view(b: &Board, tall: f32, c: &Context) -> Node {
    let (look, say, (w, h)) = (c.look, c.say, size(tall));
    match (&b.thumb, b.ready) {
        (Some(p), true) => El::new(Kind::Picture(Some(p.clone()))).wide(w).tall(h).round(18.0).tip(say.it("Le temps de travail additionne tes sessions, même en parallèle. Les tokens comptent le cache.")),
        _ => El::layer(vec![label(&if b.percent > 0 { say.with("Je lis tes sessions… {0} %", &[&b.percent.to_string()]) } else { say.it("Je lis tes sessions…").into() }, 14.0, false, look.soft).across(Place::Middle)]).wide(w).tall(h).round(18.0).bg(look.raised),
    }
}

pub fn periods(b: &Board, c: &Context) -> Node {
    Kit { look: c.look }.segment(PERIODS.iter().zip(["Aujourd'hui", "7 jours", "30 jours"]).map(|(d, n)| (c.say.it(n).to_string(), b.days == *d, Act::RecapDays(*d))).collect())
}

pub fn thumb(p: &Picture, tall: f32, zoom: f32) -> Picture { share::reduced(p, (size(tall).0 * zoom).round() as usize) }

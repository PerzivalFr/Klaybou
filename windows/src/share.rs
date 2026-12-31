use crate::act::{Act, Context};
use crate::archive::{chart, Books};
use crate::dates::{day_name, today};
use crate::gfx::{at, Face, Font, Rect, Surface};
use crate::levels;
use crate::sprites::Wardrobe;
use crate::ui::{El, Kind, Picture, Place};
use crate::usage::{fine, money};
use std::path::PathBuf;
use std::sync::Arc;
use windows::core::Interface;

const WIDE: f32 = 640.0;
const TALL: f32 = 360.0;
const SIDE: f32 = 272.0;
const HERO: f32 = 256.0;
pub const SHARP: f32 = 1.25;

type Node = El<Act>;

fn card(books: &Books, days: i32, level: usize, hero: Option<Arc<Picture>>, c: &Context) -> Node {
    let (look, say) = (c.look, c.say);
    let tongue = say.tongue;
    let shown = books.of(days);
    let both = shown.codex.is_some();
    let label = |text: &str, size: f32, color: u32| El::<Act>::text(text, Font::text(size), color);
    let big = |text: &str, size: f32| El::<Act>::text(text, Font { face: Face::Title, ..Font::bold(size) }, look.text);
    let spot = match hero { Some(p) => El::picture(Some(p), HERO), None => El { across: Place::Middle, down: Place::Middle, ..El::new(Kind::Mascot) }.wide(HERO).tall(HERO) };
    let left = El::column(vec![
        El::layer(vec![spot]).wide(SIDE).tall(SIDE),
        big(say.it(levels::ALL[level].0), 19.0).across(Place::Middle).margin(0.0, -8.0, 0.0, 0.0),
        label(&say.with("Niveau {0} sur {1}", &[&(level + 1).to_string(), "30"]), 13.0, look.clay).across(Place::Middle),
    ]).down(Place::Middle).wide(SIDE);
    let since = books.all.since.unwrap_or_else(today);
    let when = match days { 1 => say.it("tokens aujourd'hui").to_string(), 0 => say.with("tokens depuis le {0}", &[&day_name(since, true, tongue)]), n => say.with("tokens en {0} jours", &[&n.to_string()]) };
    let mut right = vec![El::text(say.it(if both { "Mes tokens" } else { "Mes tokens Claude Code" }), Font::bold(14.0), look.soft).across(Place::Start), big(&fine(shown.total.all(), tongue), 64.0).across(Place::Start).margin(-2.0, 0.0, 0.0, 0.0), label(&when, 15.0, look.soft).across(Place::Start)];
    if c.currency() != "none" { right.push(El::text(say.with("{0} au prix de l'API", &[&money(shown.total.cost, c.currency(), tongue)]), Font::bold(16.0), look.clay).across(Place::Start).margin(0.0, 3.0, 0.0, 0.0)); }
    let bars = chart(books, days, today());
    let highest = bars.amounts.iter().copied().max().unwrap_or(0).max(1);
    let clay = look.clay;
    right.push(El::row(bars.amounts.iter().map(|n| { let part = if *n == 0 { 0.0 } else { (58.0 * *n as f32 / highest as f32).max(2.0) }; El::new(Kind::Draw(std::rc::Rc::new(move |g: &crate::gfx::Painter, r: Rect| { let w = (r.w - 2.0).min(30.0); g.fill(Rect { x: r.x + (r.w - w) / 2.0, y: r.y + r.h - part, w, h: part }, [3.0, 3.0, 0.0, 0.0], &g.solid(clay).cast().unwrap()); }))).grow() }).collect()).tall(58.0).margin(0.0, 16.0, 0.0, 0.0));
    let figure = |name: &str, n: i64| El::column(vec![label(say.it(name), 12.5, look.muted), El::text(fine(n, tongue), Font::bold(19.0), look.text).margin(0.0, 2.0, 0.0, 0.0)]).grow();
    right.push(El::row(vec![figure(if both { "Écrits" } else { "Écrits par Claude" }, shown.total.written), figure(if both { "Lus" } else { "Lus par Claude" }, shown.total.read)]).margin(0.0, 14.0, 0.0, 0.0));
    let right = El::layer(vec![El::column(right).down(Place::Middle).margin(14.0, 0.0, 34.0, 0.0), label(say.it("Fait avec Klaybou"), 12.0, look.muted).across(Place::End).down(Place::End).margin(0.0, 0.0, 16.0, 11.0)]).grow();
    El::row(vec![left, right])
}

pub fn paint(mut tree: Node, size: (f32, f32), side: f32, sharp: f32, c: &Context) -> Option<(Surface, Rect)> {
    let all = Rect { x: 0.0, y: 0.0, w: size.0, h: size.1 };
    let mut none = Default::default();
    tree.measure(c.gfx, size.0);
    tree.place(c.gfx, all, &mut none);
    let mut hero = Rect::default();
    tree.each(all, &mut |e, _| if matches!(e.kind, Kind::Mascot) || matches!(e.kind, Kind::Picture(_)) { hero = e.rect; });
    let mut surface = Surface::new(c.gfx, (size.0 * sharp) as i32, (size.1 * sharp) as i32).ok()?;
    let look = c.look;
    surface.paint(c.gfx, sharp, true, |g| {
        let solid = |color: u32| 0xFF000000 | color;
        g.fill(all, [0.0; 4], &g.stops(at(0.0, 0.0), at(0.0, size.1), &[(0.0, solid(look.panel.0)), (1.0, solid(look.panel.1))]).cast().unwrap());
        g.glow(at(hero.x + side / 2.0, hero.y + side / 2.0), side * 0.53, 90 << 24 | look.clay & 0xFFFFFF);
        tree.paint(g, look, all, None, &none, "");
    }).ok()?;
    Some((surface, hero))
}

pub fn draw(books: &Books, days: i32, level: usize, c: &Context) -> Option<Picture> {
    let hero = Wardrobe::of(c.settings).still(levels::ALL[level].2, true, 0, (HERO * 2.0) as usize).map(Arc::new);
    let (mut surface, _) = paint(card(books, days, level, hero, c), (WIDE, TALL), HERO, 2.0, c)?;
    Some(Picture { pixels: surface.pixels().to_vec(), w: surface.wide as u32, h: surface.tall as u32 })
}

pub fn reduced(p: &Picture, wide: usize) -> Picture { let tall = wide * p.h as usize / p.w as usize; Picture { pixels: crate::sprites::shrink(&p.pixels, p.w as usize, p.h as usize, wide, tall), w: wide as u32, h: tall as u32 } }

pub fn animate(books: &Books, days: i32, level: usize, c: &Context, done: impl FnOnce(Option<PathBuf>) + Send + 'static) {
    film(paint(card(books, days, level, None, c), (WIDE, TALL), HERO, SHARP, c), levels::ALL[level].2, HERO, TALL, 7, c, done);
}

pub fn film(painted: Option<(Surface, Rect)>, clip: &'static str, side: f32, floor: f32, pace: u16, c: &Context, done: impl FnOnce(Option<PathBuf>) + Send + 'static) {
    let Some((mut surface, hero)) = painted else { done(None); return };
    let (back, w, h, wardrobe) = (surface.pixels().to_vec(), surface.wide, surface.tall, Wardrobe::of(c.settings));
    std::thread::spawn(move || {
        let made = wardrobe.load(clip, (side * SHARP) as usize).and_then(|strip| {
            let skip = if strip.len() > 2 { 2 } else { 1 };
            let frames: Vec<Vec<u8>> = (0..strip.len()).step_by(skip).map(|i| { let mut one = back.clone(); strip.draw(i, hero.x * SHARP, hero.y * SHARP, side * SHARP, &mut one, w as usize, (0, 0, w, h.min((floor * SHARP) as i32))); one }).collect();
            let file = new_file("gif")?;
            std::fs::write(&file, crate::gif::encode(&frames, w as usize, h as usize, if skip == 2 { pace } else { 50 })).ok()?;
            Some(file)
        });
        done(made);
    });
}

fn new_file(kind: &str) -> Option<PathBuf> {
    use windows::Win32::UI::Shell::{FOLDERID_Pictures, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    let pictures = if crate::win::tested() { crate::settings::folder() } else {
        unsafe { let p = SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None).ok()?; let text = p.to_string().ok()?; windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _)); PathBuf::from(text) }
    };
    let folder = pictures.join("Klaybou");
    std::fs::create_dir_all(&folder).ok()?;
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    Some(folder.join(format!("klaybou-{:04}-{:02}-{:02}-{:02}{:02}{:02}.{kind}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)))
}

fn png(picture: &Picture) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, picture.w, picture.h);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let rgb: Vec<u8> = picture.pixels.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    encoder.write_header().ok()?.write_image_data(&rgb).ok()?;
    Some(out)
}

pub fn save(picture: &Picture) -> Option<PathBuf> { let file = new_file("png")?; std::fs::write(&file, png(picture)?).ok()?; Some(file) }

fn clip(parts: &[(u32, Vec<u8>)]) -> bool {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::*;
    if crate::win::tested() { return true; }
    unsafe {
        if OpenClipboard(None).is_err() { return false; }
        let _ = EmptyClipboard();
        let mut all = true;
        for (kind, bytes) in parts {
            let Ok(block) = GlobalAlloc(GMEM_MOVEABLE, bytes.len()) else { all = false; continue };
            let to = GlobalLock(block) as *mut u8;
            if to.is_null() { all = false; continue; }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), to, bytes.len());
            let _ = GlobalUnlock(block);
            all &= SetClipboardData(*kind, HANDLE(block.0)).is_ok();
        }
        let _ = CloseClipboard();
        all
    }
}

pub fn copy(picture: &Picture) -> bool {
    let Some(png) = png(picture) else { return false };
    let mut dib = Vec::with_capacity(40 + picture.pixels.len());
    dib.extend(40u32.to_le_bytes());
    dib.extend((picture.w as i32).to_le_bytes());
    dib.extend((picture.h as i32).to_le_bytes());
    dib.extend([1, 0, 32, 0]);
    dib.extend([0u8; 24]);
    for row in picture.pixels.chunks_exact(picture.w as usize * 4).rev() { dib.extend(row); }
    let kind = unsafe { windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::w!("PNG")) };
    clip(&[(8, dib), (kind, png)])
}

pub fn copy_file(file: &std::path::Path) -> bool {
    let mut drop = vec![0u8; 20];
    drop[0] = 20;
    drop[16] = 1;
    for unit in file.display().to_string().encode_utf16().chain([0, 0]) { drop.extend(unit.to_le_bytes()); }
    clip(&[(15, drop)])
}

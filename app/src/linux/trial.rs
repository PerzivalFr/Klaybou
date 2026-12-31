use super::*;

const SIZE: (i32, i32) = (120, 80);

struct Trial { lines: Vec<String> }

impl Trial {
    fn note(&mut self, name: &str, good: bool, seen: impl std::fmt::Debug) { self.lines.push(format!("{} {name} : {seen:?}", if good { "ok  " } else { "RATÉ" })); }
}

fn painted(full: impl Fn(i32, i32) -> [u8; 4]) -> Vec<u8> { (0..SIZE.0 * SIZE.1).flat_map(|i| full(i % SIZE.0, i / SIZE.0)).collect() }

fn listen(bell: usize, during: u64) -> Vec<Event> {
    let (until, clock) = (Instant::now() + Duration::from_millis(during), Clock { bell: bell as i32 });
    let mut all = Vec::new();
    while Instant::now() < until { clock.wait(until); all.extend(pump().unwrap_or_default()); }
    all
}

fn seen(window: Window, at: (i32, i32)) -> Option<[u8; 4]> {
    on(|d| d.link.get_image(ImageFormat::Z_PIXMAP, window as u32, at.0 as i16, at.1 as i16, 1, 1, u32::MAX).ok()?.reply().ok()).flatten().and_then(|r| r.data.get(..4)?.try_into().ok())
}

fn play(kind: u8, detail: u8, at: (i32, i32)) { on(|d| { let _ = d.link.xtest_fake_input(kind, detail, CURRENT_TIME, d.root, (at.0 + d.whole.0) as i16, (at.1 + d.whole.1) as i16, 0); d.flush(); }); }

fn told(all: &[Event], window: Window) -> Vec<(u32, usize)> { all.iter().filter(|e| e.0 == window).map(|e| (e.1, e.2)).collect() }

fn go(t: &mut Trial) -> Result<()> {
    start()?;
    let bell = bell()?;
    let at = (200, 150);
    let overlay = create(Kind::Overlay, "Essai é", SIZE, (0, -10000))?;
    let left = |x: i32, y: i32| if x < 60 { [10, 20, 30 + (y % 3) as u8, 255] } else { [0; 4] };
    show(overlay, true);
    blit(overlay, &painted(left), SIZE, at, 255, None);
    listen(bell, 700);
    let real = on(|d| d.link.translate_coordinates(overlay as u32, d.root, 0, 0).ok()?.reply().ok().map(|r| (r.dst_x as i32 - d.whole.0, r.dst_y as i32 - d.whole.1))).flatten();
    t.note("fenêtre à sa place", real == Some(at), real);
    let front = seen(overlay, (5, 0));
    t.note("dessin entier", front.is_some_and(|p| p[..3] == [10, 20, 30]), front);
    blit(overlay, &painted(|_, _| [90, 80, 70, 255]), SIZE, at, 255, Some((10, 10, 20, 20)));
    let (inside, outside) = (seen(overlay, (12, 12)), seen(overlay, (30, 12)));
    t.note("dessin d'une partie", inside.is_some_and(|p| p[0] == 90) && outside.is_some_and(|p| p[0] == 10), (inside, outside));
    blit(overlay, &painted(left), SIZE, at, 255, None);
    listen(bell, 300);

    play(MOTION_NOTIFY_EVENT, 0, (at.0 + 20, at.1 + 30));
    for kind in [BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT] { play(kind, 1, (0, 0)); }
    for kind in [BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT] { play(kind, 5, (0, 0)); }
    let mut all = told(&listen(bell, 400), overlay);
    t.note("souris", [WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEWHEEL].iter().all(|m| all.iter().any(|a| a.0 == *m)), &all);
    t.note("position lue", pointer() == (at.0 + 20, at.1 + 30), pointer());
    play(MOTION_NOTIFY_EVENT, 0, (at.0 + 100, at.1 + 30));
    all = told(&listen(bell, 300), overlay);
    t.note("sortie par la partie vide", all.iter().any(|a| a.0 == WM_MOUSELEAVE), &all);
    play(BUTTON_PRESS_EVENT, 1, (0, 0));
    play(BUTTON_RELEASE_EVENT, 1, (0, 0));
    all = told(&listen(bell, 300), overlay);
    t.note("la partie vide laisse passer", all.iter().all(|a| a.0 != WM_LBUTTONDOWN), &all);

    let dialog = create(Kind::Dialog, "Essai fenêtre", SIZE, (500, 300))?;
    blit(dialog, &painted(|_, _| [200, 200, 200, 255]), SIZE, (500, 300), 255, None);
    present(dialog, true);
    listen(bell, 700);
    let typed = |bell| { press(65); told(&listen(bell, 400), dialog) };
    all = typed(bell);
    t.note("clavier de la fenêtre", all.contains(&(WM_KEYDOWN, 65)) && all.iter().any(|a| a.0 == WM_CHAR && matches!(a.1, 97 | 65)), &all);
    keyboard(overlay);
    listen(bell, 400);
    press(66);
    all = told(&listen(bell, 400), overlay);
    t.note("clavier prêté à l'overlay", all.contains(&(WM_KEYDOWN, 66)), &all);
    unfocus(overlay);
    listen(bell, 400);
    all = typed(bell);
    t.note("clavier rendu", all.contains(&(WM_KEYDOWN, 65)), &all);

    let wide = (SIZE.0, SIZE.1 / 2);
    blit(dialog, &painted(|_, _| [50, 60, 70, 255]), wide, (510, 310), 255, None);
    listen(bell, 400);
    let end = seen(dialog, (100, 30));
    t.note("taille changée", end.is_some_and(|p| p[0] == 50), end);

    let ghost = create(Kind::Ghost, "", SIZE, at)?;
    show(ghost, true);
    blit(ghost, &painted(|_, _| [255; 4]), SIZE, at, 255, None);
    listen(bell, 500);
    play(MOTION_NOTIFY_EVENT, 0, (at.0 + 30, at.1 + 20));
    let heard = listen(bell, 300);
    t.note("le fantôme ne prend rien", told(&heard, ghost).is_empty() && !told(&heard, overlay).is_empty(), (told(&heard, ghost), told(&heard, overlay)));

    let long = "é€ klaybou ".repeat(60_000);
    let copied = crate::clip::copy_text(&long);
    let read = crate::clip::pasted(usize::MAX);
    t.note("presse-papiers, gros texte", copied && read == long, (copied, read.len(), long.len()));
    let copied = crate::clip::copy_text("un\ndeux");
    let read = crate::clip::pasted(6);
    t.note("presse-papiers, petit texte", copied && read == "un deu", (copied, read));

    let start = Instant::now();
    Clock { bell: bell as i32 }.wait(start + Duration::from_millis(50));
    let slept = start.elapsed().as_millis();
    std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(30)); ring(bell); });
    let start = Instant::now();
    Clock { bell: bell as i32 }.wait(start + Duration::from_secs(2));
    let rung = start.elapsed().as_millis();
    t.note("attente et cloche", (49..150).contains(&slept) && rung < 500, (slept, rung));

    let (gate, second) = (alone(), alone());
    t.note("une seule instance", gate.is_some() && second.is_none(), (gate.is_some(), second.is_some()));
    for w in [ghost, dialog, overlay] { destroy(w); }
    t.note("serveur toujours là", pump().is_some(), ());
    Ok(())
}

pub fn run() -> String {
    let mut t = Trial { lines: vec![report()] };
    if let Err(e) = go(&mut t) { t.note("essai", false, e); }
    t.lines.join("\n")
}

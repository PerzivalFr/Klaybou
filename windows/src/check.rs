use crate::{archive, sessions, settings, usage};
use std::path::PathBuf;

pub fn print(kind: &str) {
    let settings = settings::Settings::load();
    if kind == "version" {
        println!("{}", crate::update::CURRENT);
    } else if kind == "sessions" {
        for s in sessions::Reader::new().read(&settings) { println!("{}|{}|{:?} {:?} {}|{:.0}|{}|{}", if s.codex { "codex" } else { "claude" }, s.id, s.state, s.shown(), s.behind, s.since, s.page.as_deref().unwrap_or(""), s.detail.chars().take(60).collect::<String>()); }
    } else if kind == "entendre" {
        let _com = crate::uia::Com::start();
        let tongue = crate::option("--lang").unwrap_or_else(|| "fr".into());
        for file in std::env::args().filter(|a| a.ends_with(".wav")) { println!("{} : {}", std::path::Path::new(&file).file_name().unwrap().to_string_lossy(), crate::ear::hear_file(&tongue, &file, crate::option("--porte").is_some()).join(" | ")); }
    } else if kind == "compare" {
        use crate::{ask, changes, keys, phrases, say::Say};
        use serde_json::Value;
        let (say, b) = (Say::new("fr"), |x: bool| if x { "1" } else { "0" });
        let e = |t: &str| t.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r");
        let mut out = String::new();
        for line in std::fs::read_to_string(crate::option("--entrees").unwrap()).unwrap().lines() {
            let m: Value = serde_json::from_str(line).unwrap();
            let t = |k: &str| sessions::text(&m, k).to_string();
            let told = match t("k").as_str() {
                "phrase" => { let x = t("t"); [phrases::is_request(&x), phrases::any_goodbye(&x), phrases::any_hang_up(&x), phrases::any_item_ok(&x), phrases::spoken("fr").is_pick_up(&x)].map(b).concat() }
                k @ ("demande" | "codex") => {
                    let r = if k == "codex" { ask::Request::from_codex("id", &t("n"), &m["i"], &say) } else { ask::Request::read("id", &t("n"), &m["i"], &say) };
                    format!("{}|{}|{}|{}|{}|{}{}{}|{}", t("n"), e(&r.title), e(&r.about), e(&r.body), e(&r.proofs.join("~")), b(r.whole), b(r.complete()), b(r.compared), ask::Question::read(&m["i"]).len())
                }
                "code" => e(&changes::between(&t("a"), &t("b"), &say).join("\n")),
                "touche" => format!("{} = {}", t("t"), keys::label(&t("t"), &say)),
                "nom" => b(ask::Request::names(&m["w"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).collect::<Vec<_>>(), &t("f"))).into(),
                _ => b(ask::Request::same(&t("s"), &t("p"))).into(),
            };
            out += &told;
            out.push('\n');
        }
        std::fs::write(crate::option("--sortie").unwrap(), out).unwrap();
    } else if kind == "apps" {
        let _com = crate::uia::Com::start();
        let all = sessions::Reader::new().read(&settings);
        println!("Claude : {}", crate::claude_app::ClaudeApp::look(&all));
        for _ in 0..3 { println!("Codex : {}", crate::codex_app::CodexApp::look(&all)); std::thread::sleep(std::time::Duration::from_millis(1500)); }
    } else if let Some(part) = kind.strip_prefix("son-") {
        {
            let _com = crate::uia::Com::start();
            for one in part.split('-') { match one {
                "gemini" => { let (g, start) = (crate::gemini::Watcher::start(), std::time::Instant::now()); let mut before = None; while start.elapsed().as_secs() < 100 { let now = g.read(true).map(|s| s.state); if now != before { println!("{:.1} {now:?}", start.elapsed().as_secs_f32()); before = now; } std::thread::sleep(std::time::Duration::from_millis(200)); } }
                "liaison" => for a in ["https://api.github.com/repos/PerzivalFr/Klaybou/releases/latest", "https://github.com/PerzivalFr/Klaybou/releases/latest", "https://github.com/PerzivalFr/Klaybou/releases/download/extensions/catalogue.json", "http://example.com/"] { println!("{a} {:?}", crate::web::get(a, 4 << 20, |_| true).map(|b| b.len())); },
                "micros" => println!("{}", crate::audio::mics().len()),
                "sessions" => println!("{}", crate::audio::mic_used("claude")),
                "musique" => { crate::audio::watch_music(|| true, |on| println!("musique {on}")); std::thread::sleep(std::time::Duration::from_secs(5)); }
                "route" => println!("{}", crate::audio::routed("claude").len()),
                "metre" => println!("{}", crate::audio::MicMeter::new("").works()),
                "sortie" => println!("{}", crate::audio::AppSpeaker::new("claude").peak()),
                "oreille" => { let p = crate::phrases::spoken("fr"); println!("{:?}", crate::ear::Listener::open(p, &[p.goodbyes], 600, "", None).map(|_| ())); }
                "choisie" => { let p = crate::phrases::spoken("fr"); let id = crate::audio::mics()[0].0.clone(); println!("{:?}", crate::ear::Listener::open(p, &[p.goodbyes], 600, &id, None).map(|_| ())); }
                _ => {}
            } }
        }
        println!("fin");
    } else if kind == "semaine" {
        crate::recap::tell();
    } else if kind == "limites" {
        crate::limits::look_once();
    } else if kind == "accord" {
        println!("branche {} accord {:?}", crate::gate::installed(), crate::gate::trust());
    } else if kind == "today" {
        let t = usage::Counter::new(PathBuf::from(std::env::var("USERPROFILE").unwrap()).join(".claude")).poll(true);
        for u in [t.claude, t.codex] { println!("{} {} {} {:.4}", u.read, u.written, u.cached, u.cost); }
    } else {
        let b = archive::count(true, "Session sans nom", &|_| {});
        for l in [&b.all, &b.day, &b.week, &b.month] {
            println!("{} {} {} {:.2} modeles {} jours {} sessions {} codex {}", l.total.read, l.total.written, l.total.cached, l.total.cost, l.models.len(), l.days.len(), l.sessions.len(), l.codex.as_ref().map_or(0, |c| c.total.all()));
        }
        for n in [1_234i64, 45_678, 9_960_000, 123_456_789, 68_400_000_000] { println!("{} {}", usage::short(n, "fr"), usage::fine(n, "fr")); }
        println!("{}", usage::money(1234.5, "EUR", "fr"));
    }
}

pub struct Script { orders: Vec<String>, next: usize, until: std::time::Instant }

impl Script {
    pub fn read() -> Option<Script> {
        let text = std::fs::read_to_string(crate::option("--script")?).ok()?;
        Some(Script { orders: text.lines().map(Into::into).collect(), next: 0, until: std::time::Instant::now() })
    }

    pub fn step(&mut self, obey: &mut dyn FnMut(&str, &str)) {
        while self.next < self.orders.len() && std::time::Instant::now() >= self.until {
            let (order, rest) = self.orders[self.next].split_once(' ').unwrap_or((&self.orders[self.next], ""));
            if order == "attendre" { self.until = std::time::Instant::now() + std::time::Duration::from_millis(rest.parse().unwrap_or(0)); } else { let at = std::time::Instant::now(); obey(order, rest); let ms = at.elapsed().as_millis(); if ms > 40 { eprintln!("lent {ms} ms : {order} {}", rest.chars().take(50).collect::<String>()); } }
            self.next += 1;
        }
    }

    pub fn done(&self) -> bool { self.next >= self.orders.len() && std::time::Instant::now() >= self.until }
}

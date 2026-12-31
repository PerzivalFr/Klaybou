use crate::cards::{Card, What};
use crate::settings::Settings;
use crate::sprites::Sprites;
use crate::view::Mascot;

pub const DANCES: [&str; 5] = ["groove", "disco", "rave", "robot", "party"];
const FINALES: [&str; 5] = ["happy", "flip", "confetti", "trophy", "lift"];

pub struct Actor { pub hero: Mascot, pose: String, until_game: f64, climbs: bool, finale: usize, dance: usize, danced: f64, working: bool, walks: bool, chance: u64 }

impl Actor {
    pub fn new(flat: bool) -> Actor {
        let chance = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7) | 1;
        Actor { hero: Mascot::new(flat, "sleep"), pose: String::new(), until_game: 90.0, climbs: chance & 64 > 0, finale: 0, dance: (chance >> 20) as usize % DANCES.len(), danced: 0.0, working: false, walks: false, chance }
    }

    pub fn random(&mut self) -> f64 {
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 7;
        self.chance ^= self.chance << 17;
        (self.chance >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn forget(&mut self) { self.pose.clear(); }
    pub fn walk(&mut self, on: bool) { self.walks = on; }
    pub fn walking(&self) -> bool { self.walks && self.pose == "walk" && self.hero.settled() }

    pub fn mood(&mut self, card: Option<&Card>, working: usize, waiting: usize, music: bool, s: &Settings, sprites: &mut Sprites) {
        if let Some(k) = card {
            self.working = false;
            let next = format!("carte {:?} {}", k.what, k.session.id);
            if next == self.pose { return; }
            self.pose = next;
            match k.what {
                What::Done => {
                    self.finale = (self.finale + 1 + (self.random() * 4.0) as usize) % FINALES.len();
                    self.hero.play(sprites, &[FINALES[self.finale]]);
                }
                What::Call => self.hero.play(sprites, &["talk"]),
                What::Limit => match k.notice.as_ref().map(|n| n.step) {
                    Some(crate::limits::Step::Blocked) => self.hero.play(sprites, &["sleep"]),
                    Some(crate::limits::Step::Back) => self.hero.play(sprites, &["happy"]),
                    _ => self.hero.play(sprites, &["raise", "wave"]),
                },
                _ => self.hero.play(sprites, &["raise", "wave"]),
            }
            return;
        }
        if self.walks && waiting == 0 { self.working = false; self.strike("walk", sprites); return; }
        self.working = working > 0;
        let dances = music && s.dances && !s.flat;
        self.strike(if self.working { if dances { DANCES[self.dance] } else { "work" } } else if waiting > 0 { "wave" } else { "sleep" }, sprites);
    }

    fn strike(&mut self, next: &str, sprites: &mut Sprites) {
        if self.pose == next { return; }
        let before = std::mem::replace(&mut self.pose, next.into());
        if before == "sleep" { self.hero.play(sprites, &["wake", next]) } else if next == "sleep" && !before.is_empty() { self.hero.play(sprites, &["bedtime", next]) } else { self.hero.play(sprites, &[next]) }
    }

    pub fn tick(&mut self, seconds: f64, s: &Settings, sprites: &mut Sprites) -> bool {
        let fresh = self.hero.tick(sprites, seconds);
        if s.flat || !self.working || !self.hero.settled() { return fresh; }
        self.until_game -= seconds;
        if self.until_game <= 0.0 {
            let guest = sprites.wardrobe.has("play");
            self.until_game = 60.0 * if guest { 1.0 + 2.0 * self.random() } else { 4.0 + 6.0 * self.random() };
            let pose = self.pose.clone();
            if guest {
                self.climbs = !self.climbs && sprites.wardrobe.has("climb");
                self.hero.play(sprites, &[if self.climbs { "climb" } else { "play" }, &pose]);
            } else if s.sigma && s.mascot_id.is_empty() {
                let tarzan = s.worn == ["", "loincloth", "", "jungle", "vine"].map(String::from);
                self.hero.play(sprites, &[if tarzan { "swing" } else { "sigma" }, &pose]);
            }
            return true;
        }
        if !DANCES.contains(&self.pose.as_str()) { return fresh; }
        self.danced += seconds;
        if self.danced < 16.0 { return fresh; }
        self.danced = 0.0;
        self.dance = (self.dance + 1) % DANCES.len();
        self.strike(DANCES[self.dance], sprites);
        true
    }
}

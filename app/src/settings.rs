use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot { TopLeft, Top, TopRight, Left, Right, BottomLeft, Bottom, BottomRight, Free }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MascotSize { Big, Small, Off }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Breadth { Narrow, Normal, Wide }

pub const DYES: [(&str, &str, [u8; 3]); 25] = [
    ("clay", "Argile", [0xD9, 0x77, 0x57]), ("orange", "Orange", [0xF0, 0x8A, 0x24]), ("peach", "Pêche", [0xF2, 0xB0, 0x8C]), ("red", "Rouge", [0xD6, 0x3A, 0x3A]),
    ("burgundy", "Bordeaux", [0x8E, 0x2A, 0x3E]), ("raspberry", "Framboise", [0xD6, 0x33, 0x6C]), ("pink", "Rose", [0xF0, 0x7F, 0xB0]), ("lavender", "Lavande", [0xB9, 0xA2, 0xEC]),
    ("purple", "Violet", [0x92, 0x62, 0xE0]), ("midnight", "Bleu nuit", [0x2C, 0x3E, 0x78]), ("blue", "Bleu", [0x3E, 0x7F, 0xE6]), ("sky", "Bleu ciel", [0x7C, 0xC4, 0xF2]),
    ("turquoise", "Turquoise", [0x2C, 0xBC, 0xBC]), ("mint", "Menthe", [0x8E, 0xDC, 0xBD]), ("green", "Vert", [0x4F, 0xB5, 0x5B]), ("forest", "Vert sapin", [0x2F, 0x6B, 0x47]),
    ("lime", "Citron vert", [0xA8, 0xD1, 0x3A]), ("yellow", "Jaune", [0xF0, 0xB9, 0x2E]), ("gold", "Or", [0xC9, 0x9A, 0x2E]), ("sand", "Sable", [0xD9, 0xC3, 0x9A]),
    ("chocolate", "Chocolat", [0x7A, 0x4B, 0x32]), ("white", "Blanc", [0xEC, 0xEA, 0xE4]), ("gray", "Gris", [0x9A, 0x9B, 0xA3]), ("charcoal", "Anthracite", [0x62, 0x64, 0x70]),
    ("rainbow", "Arc-en-ciel", [0xE0, 0x5A, 0x9A]),
];

#[derive(Clone, PartialEq, Debug)]
pub struct Dye {
    pub id: String,
    pub rgb: [u8; 3],
}

impl Dye {
    pub fn of(id: &str) -> Option<Dye> {
        if id.len() == 7 && id.starts_with('#') {
            let own = u32::from_str_radix(&id[1..], 16).ok()?;
            return Some(Dye { id: id.to_uppercase(), rgb: [(own >> 16) as u8, (own >> 8) as u8, own as u8] });
        }
        DYES.iter().find(|d| d.0 == id).map(|d| Dye { id: d.0.into(), rgb: d.2 })
    }
}

pub struct Settings {
    raw: BTreeMap<String, String>,
    pub name: String,
    pub color: Dye,
    pub worn: [String; 5],
    pub flat: bool,
    pub white: bool,
    pub mascot_id: String,
    pub mascot_worn: Vec<String>,
    pub mascot_coat: String,
    pub decor: String,
    pub gemini_follows: bool,
    pub vibe_follows: bool,
    pub mascot_color: Option<Dye>,
    pub look: String,
    pub own_look: String,
    pub on_taskbar: bool,
    pub dances: bool,
    pub sigma: bool,
    pub words: bool,
    pub follows: bool,
    pub codex_follows: bool,
    pub language: String,
    pub size: f32,
    pub spot: Spot,
    pub mascot: MascotSize,
    pub breadth: Breadth,
    pub folded_breadth: Breadth,
    pub rows: usize,
    pub toasts: bool,
    pub tokens: bool,
    pub costs: bool,
    pub columns: bool,
    pub hides_idle: bool,
    pub money: String,
}

const ORDER: [&str; 56] = [
    "name", "color", "hat", "face", "body", "back", "hand", "flat", "white", "mascot-id", "mascot-worn", "mascot-coat", "mascot-color", "decor", "look", "own-look", "size", "spot", "taskbar", "rows", "x", "y", "launch",
    "dances", "sigma", "toasts", "tokens", "updates", "rings", "chimes", "guided", "digits", "hides-idle", "roams", "words", "costs", "follows", "answers", "voice", "codex-follows", "codex-answers", "codex-writes", "codex-calls", "gemini-follows", "mistral-follows",
    "ring-hears", "columns", "mascot", "breadth", "folded-breadth", "mic", "language", "money", "tokens-wide", "tokens-tall", "settings-wide",
];

const USUALLY: [&str; 26] = ["claude-limit", "claude-limit-warns", "claude-limit-back", "codex-limit", "codex-limit-warns", "codex-limit-back", "mistral-limit", "mistral-limit-warns", "gemini-follows", "mistral-follows", "dances", "sigma", "toasts", "tokens", "updates", "chimes", "words", "costs", "follows", "answers", "voice", "codex-follows", "codex-answers", "codex-writes", "codex-calls", "columns"];

const END: &str = if cfg!(windows) { "\r\n" } else { "\n" };

pub fn folder() -> PathBuf {
    if let Some(own) = std::env::args().skip_while(|a| a != "--data").nth(1) {
        return PathBuf::from(own);
    }
    usual()
}

#[cfg(windows)]
fn usual() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("Klaybou") }
#[cfg(target_os = "macos")]
fn usual() -> PathBuf { user().join("Library/Application Support/Klaybou") }
#[cfg(all(unix, not(target_os = "macos")))]
fn usual() -> PathBuf { settled("XDG_CONFIG_HOME", ".config").join("klaybou") }

#[cfg(windows)]
pub fn user() -> PathBuf { PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()) }
#[cfg(unix)]
pub fn user() -> PathBuf { std::env::home_dir().unwrap_or_default() }

#[cfg(all(unix, not(target_os = "macos")))]
pub fn settled(variable: &str, usual: &str) -> PathBuf { std::env::var_os(variable).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| user().join(usual)) }

fn read(name: &str) -> Option<BTreeMap<String, String>> {
    let text = std::fs::read_to_string(folder().join(name)).ok()?;
    let map: BTreeMap<String, String> = text.trim_start_matches('\u{feff}').lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    (map.contains_key("name") || map.contains_key("color")).then_some(map)
}

impl Settings {
    pub fn saved() -> bool { read("settings.txt").or_else(|| read("settings.bak")).is_some() }

    pub fn load() -> Settings { Settings::from(read("settings.txt").or_else(|| read("settings.bak")).unwrap_or_default()) }

    pub fn yes(&self, key: &str) -> bool { match self.raw(key) { "" => USUALLY.contains(&key), v => v == "yes" } }

    pub fn with(&self, changes: &[(&str, String)]) -> Settings {
        let mut raw = self.raw.clone();
        for (k, v) in changes { raw.insert(k.to_string(), v.clone()); }
        Settings::from(raw)
    }

    pub fn defaults(&self) -> Settings { Settings::from(self.raw.iter().filter(|(k, _)| k.starts_with("key-") || *k == "launch" || *k == "guided" || *k == "installed").map(|(k, v)| (k.clone(), v.clone())).chain([("name".to_string(), "Klaybou".to_string())]).collect()) }

    pub fn save(&self) {
        let line = |k: &str, v: &str| format!("{k}={}{END}", if v.is_empty() && USUALLY.contains(&k) { "yes" } else { v });
        let mut text: String = ORDER.iter().map(|k| line(k, if *k == "name" { &self.name } else { self.raw(k) })).collect();
        for (k, v) in self.raw.iter().filter(|(k, _)| !ORDER.contains(&k.as_str())) { text += &line(k, v); }
        let place = folder();
        let _ = std::fs::create_dir_all(&place);
        let fresh = place.join("settings.txt.new");
        if std::fs::write(&fresh, text).is_err() { return; }
        if read("settings.txt").is_some() { let _ = std::fs::copy(place.join("settings.txt"), place.join("settings.bak")); }
        let _ = std::fs::rename(fresh, place.join("settings.txt"));
    }

    fn from(raw: BTreeMap<String, String>) -> Settings {
        let get = |key: &str| raw.get(key).cloned().unwrap_or_default();
        let flag = |key: &str, usual: bool| match get(key).as_str() { "" => usual, v => v == "yes" };
        let size: f32 = get("size").parse().unwrap_or(1.0);
        let breadth = |key: &str| match get(key).as_str() { "Narrow" => Breadth::Narrow, "Wide" => Breadth::Wide, _ => Breadth::Normal };
        let name = tidy(&get("name"));
        Settings {
            name,
            color: Dye::of(&get("color")).unwrap_or_else(|| Dye::of("clay").unwrap()),
            worn: [if get("body") == "cape" { "cape".into() } else { get("back") }, get("body"), get("face"), get("hat"), get("hand")],
            flat: flag("flat", false),
            white: flag("white", false),
            mascot_id: get("mascot-id"),
            mascot_worn: get("mascot-worn").split(',').filter(|w| !w.is_empty()).map(Into::into).collect(),
            mascot_coat: get("mascot-coat"),
            decor: get("decor"),
            gemini_follows: flag("gemini-follows", true),
            vibe_follows: flag("mistral-follows", true),
            mascot_color: Dye::of(&get("mascot-color")),
            look: get("look"),
            own_look: get("own-look"),
            on_taskbar: flag("taskbar", false),
            dances: flag("dances", true),
            sigma: flag("sigma", true),
            words: flag("words", true),
            follows: flag("follows", true),
            codex_follows: flag("codex-follows", true),
            language: get("language"),
            size: [0.85, 1.0, 1.25].into_iter().min_by(|a: &f32, b| (a - size).abs().total_cmp(&(b - size).abs())).unwrap(),
            spot: match get("spot").as_str() {
                "TopLeft" => Spot::TopLeft, "TopRight" => Spot::TopRight, "Left" => Spot::Left, "Right" => Spot::Right,
                "BottomLeft" => Spot::BottomLeft, "Bottom" => Spot::Bottom, "BottomRight" => Spot::BottomRight, "Free" => Spot::Free, _ => Spot::Top,
            },
            mascot: match get("mascot").as_str() { "Small" => MascotSize::Small, "Off" => MascotSize::Off, _ => MascotSize::Big },
            breadth: breadth("breadth"),
            folded_breadth: breadth("folded-breadth"),
            rows: get("rows").parse().ok().filter(|r| (3..=10).contains(r)).unwrap_or(5),
            toasts: flag("toasts", true),
            tokens: flag("tokens", true),
            costs: flag("costs", true),
            columns: flag("columns", true),
            hides_idle: flag("hides-idle", false),
            money: get("money"),
            raw,
        }
    }

    pub fn raw(&self, key: &str) -> &str { self.raw.get(key).map(String::as_str).unwrap_or("") }

    pub fn place(&self) -> Spot { self.spot }

    pub fn free(&self) -> bool { self.spot == Spot::Free }

    pub fn has_hero(&self) -> bool { !self.free() && self.mascot != MascotSize::Off }

    pub fn big(&self) -> bool { self.has_hero() && self.mascot == MascotSize::Big }
}

pub fn tidy(name: &str) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(16).collect();
    if clean.trim().is_empty() { "Klaybou".into() } else { clean.trim().into() }
}

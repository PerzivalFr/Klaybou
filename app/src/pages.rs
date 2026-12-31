use crate::able;
use crate::act::{set, Act, Context};
use crate::catalogue::{Reading, Shop};
use crate::ext::{self, Extension};
use crate::gfx::{Face, Font};
use crate::look::{self, rainbow, split, tint, Look};
use crate::settings::{Breadth, MascotSize, Settings, Spot, DYES};
use crate::sprites::Wardrobe;
use crate::ui::{El, Kind, Kit, Paint, Place};

pub const PAGES: [(&str, &str); 13] = [
    ("Général", "settings"), ("Affichage", "screen"), ("Apparence", "palette"), ("Alertes et appels", "bell"), ("Raccourcis", "key"), ("Aide", "help"), ("Claude Code", ""), ("Codex", ""), ("Gemini", ""), ("Vibe", ""), ("Tokens", "bars"), ("Mascotte", "mascot"), ("Extensions", "gift"),
];
pub const MASCOT: usize = 11;
pub const EXTENSIONS: usize = 12;

type Node = El<Act>;

const HATS: &str = "|Aucun,crown|Couronne,cap|Casquette,tophat|Haut-de-forme,santa|Bonnet de Noël,beanie|Bonnet à pompon,cowboy|Cow-boy,wizard|Sorcier,viking|Viking,catears|Oreilles de chat,halo|Auréole,chef|Toque,grad|Chapeau de diplômé,bunny|Oreilles de lapin,unicorn|Licorne,propeller|Casquette à hélice,hardhat|Casque de chantier,flowers|Couronne de fleurs,beret|Béret,mohawk|Crête,horns|Cornes,sombrero|Sombrero,gamer|Casque gamer,jungle|Cheveux de Tarzan";
const FACES: &str = "|Aucun,glasses|Lunettes,moustache|Moustache,eyepatch|Pirate,clown|Nez de clown,sunnies|Lunettes de soleil,hearts|Lunettes cœur,stereo|Lunettes 3D,monocle|Monocle,beard|Barbe,ninja|Masque de ninja,vr|Casque VR";
const BODIES: &str = "|Aucun,bow|Nœud papillon,scarf|Écharpe,tie|Cravate,chain|Chaîne en or,medal|Médaille,lei|Collier de fleurs,belt|Ceinture de champion,tutu|Tutu,buoy|Bouée canard,loincloth|Pagne léopard";
const BACKS: &str = "|Aucun,cape|Cape,backpack|Sac à dos,jetpack|Jetpack,angel|Ailes d'ange,bat|Ailes de chauve-souris,butterfly|Ailes de papillon";
const HANDS: &str = "|Aucun,sword|Épée,saber|Sabre laser,wand|Baguette magique,pickaxe|Pioche,pad|Manette,balloon|Ballon,cone|Glace,mug|Café,vine|Liane";
const RACKS: [(&str, &str, &str); 5] = [("Tête", "hat", HATS), ("Visage", "face", FACES), ("Corps", "body", BODIES), ("Dos", "back", BACKS), ("Main", "hand", HANDS)];
const PLACES: [(&str, &str); 5] = [("Tête", "head"), ("Visage", "face"), ("Corps", "neck body"), ("Dos", "back"), ("Main", "hand")];
const HOMEBODIES: [&str; 2] = ["chat", "shiba"];

pub fn luck() -> Vec<(&'static str, String)> {
    let mut luck = vec![("color", DYES[random(DYES.len())].0.to_string())];
    for ((_, key, rack), often) in RACKS.iter().zip([9, 7, 6, 5, 6]) {
        let all: Vec<&str> = rack.split(',').collect();
        luck.push((*key, if random(10) < often { all[1 + random(all.len() - 1)].split('|').next().unwrap().to_string() } else { String::new() }));
    }
    luck
}

fn random(n: usize) -> usize {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CHANCE: AtomicU64 = AtomicU64::new(0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    let next = (CHANCE.load(Ordering::Relaxed) ^ now).wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    CHANCE.store(next, Ordering::Relaxed);
    (next >> 33) as usize % n.max(1)
}

fn racks(g: &Extension) -> Vec<(&'static str, Vec<&ext::Accessory>)> {
    PLACES.iter().map(|(n, places)| (*n, g.accessories.iter().filter(|a| places.split(' ').any(|p| p == a.place)).collect::<Vec<_>>())).filter(|r| !r.1.is_empty()).collect()
}

fn guest_luck(g: &Extension) -> Vec<String> { racks(g).iter().filter(|_| random(10) < 7).map(|(_, rack)| rack[random(rack.len())].id.clone()).collect() }

pub fn stranger(extensions: &[Extension]) -> Vec<(&'static str, String)> {
    let guests: Vec<&Extension> = extensions.iter().filter(|g| !g.decor && g.problem.is_none() && !HOMEBODIES.contains(&g.id.as_str())).collect();
    let mut look = luck();
    let guest = guests.get(random(guests.len() + 1));
    let dyed = guest.is_some_and(|g| g.tinted && g.coats.len() < 2 && random(10) < 6);
    look.push(("mascot-id", guest.map(|g| g.id.clone()).unwrap_or_default()));
    look.push(("mascot-worn", guest.map(|g| guest_luck(g).join(",")).unwrap_or_default()));
    look.push(("mascot-coat", guest.and_then(|g| g.coats.get(random(g.coats.len().max(1)))).map(|x| x.id.clone()).unwrap_or_default()));
    look.push(("mascot-color", if dyed { DYES[random(DYES.len())].0.into() } else { String::new() }));
    look
}

const OUTFITS: [[&str; 6]; 17] = [
    ["Gamer", "gamer", "", "chain", "", "pad"], ["Magicien", "wizard", "beard", "", "cape", "wand"], ["Guerrier viking", "viking", "beard", "belt", "", "sword"], ["Mineur", "hardhat", "", "", "backpack", "pickaxe"], ["Vacances", "flowers", "sunnies", "buoy", "", "cone"],
    ["Grand chef", "chef", "moustache", "scarf", "", "mug"], ["Diplômé", "grad", "glasses", "tie", "", "mug"], ["Champion", "crown", "sunnies", "belt", "cape", ""], ["Fiesta", "sombrero", "moustache", "lei", "", ""], ["Ange", "halo", "", "", "angel", "wand"],
    ["Diable", "horns", "", "", "bat", ""], ["Fée licorne", "unicorn", "hearts", "tutu", "butterfly", "balloon"], ["Ninja", "", "ninja", "", "", "sword"], ["Pilote du futur", "", "vr", "", "jetpack", "saber"], ["Rappeur", "cap", "sunnies", "chain", "", ""],
    ["Père Noël", "santa", "beard", "", "backpack", ""], ["Tarzan", "jungle", "", "loincloth", "", "vine"],
];

pub struct State {
    pub page: usize,
    pub unfolded: &'static str,
    pub resetting: bool,
    pub removing: String,
    pub kept: Option<String>,
    pub shop: Shop,
    pub decors: bool,
    pub shelf: usize,
    pub pick: &'static str,
    pub name: String,
    pub code: String,
    pub extensions: Vec<Extension>,
    pub certified: Vec<String>,
    pub awaited: &'static str,
    pub advice: bool,
    pub taken: Vec<&'static str>,
    pub mics: Vec<(String, String)>,
    pub linked: bool,
    pub refused: bool,
    pub trust: String,
}

impl State {
    pub fn new(settings: &Settings, page: usize) -> State {
        State { awaited: "", advice: false, taken: Vec::new(), mics: Vec::new(), linked: false, refused: false, trust: String::new(), page, unfolded: "", resetting: false, removing: String::new(), kept: None, shop: Shop::default(), decors: false, shelf: 0, pick: "background", name: settings.name.clone(), code: String::new(), extensions: Vec::new(), certified: Vec::new()}
    }

    pub fn guest<'a>(&'a self, s: &Settings) -> Option<&'a Extension> { self.extensions.iter().find(|e| e.id == s.mascot_id && !e.decor && e.problem.is_none()) }
}

fn label(text: &str, size: f32, bold: bool, color: u32) -> Node { El::text(text, if bold { Font::bold(size) } else { Font::text(size) }, color) }

fn wrapped(text: &str, size: f32, color: u32) -> Node { El::text(text, Font { wraps: true, ..Font::text(size) }, color) }

pub fn build(st: &State, c: &mut Context) -> Node {
    let look = c.look;
    let kit = Kit { look };
    let menu_round = look.corner(17.0);
    let mut menu = vec![label(c.say.it("Réglages"), 15.0, true, look.text).margin(10.0, 0.0, 10.0, 9.0)];
    for (i, (name, icon)) in PAGES.iter().enumerate() {
        if i == 4 && !able::keys() || i == 7 && !crate::codex::present() || i == 8 && !crate::gemini::present() || i == 9 && !crate::vibe::present() { continue; }
        if i == 6 || i == 10 { menu.push(label(c.say.it(if i == 6 { "Assistants" } else { "Fonctions" }), 13.0, false, look.muted).margin(10.0, 14.0, 10.0, 5.0)); }
        let here = i == st.page;
        let sign = if icon.is_empty() { El::picture(c.logo(i as u8 - 6, 20.0), 20.0) } else { El::icon(icon, 18.0, if here { look.text } else { look.soft }) };
        menu.push(El::row(vec![sign.margin(0.0, 0.0, 10.0, 0.0), label(c.say.it(name), 14.0, true, if here { look.text } else { look.soft })]).tall(36.0).round(look.corner(9.0)).pad(10.0, 0.0, 10.0, 0.0)
            .press(if here { look.glass_hover } else { 0 }, if here { look.glass_hover } else { look.glass }, Act::Page(i)));
    }
    menu.push(El::filler());
    menu.push(label(&format!("Klaybou {}", crate::update::CURRENT), 12.5, false, look.muted).across(Place::Start).margin(10.0, 6.0, 10.0, 14.0));
    let menu = El::column(menu).wide(214.0).pad(10.0, 18.0, 10.0, 0.0).bg(look.raised).rounds([menu_round, 0.0, 0.0, menu_round]);

    let mut top = vec![El::text(c.say.it(PAGES[st.page].0), Font { face: Face::Title, ..Font::bold(20.0) }, look.text).grow()];
    if st.page == MASCOT {
        let to = |size: &str| set("mascot", size);
        top.push(kit.segment(vec![(c.say.it("Grande").into(), c.settings.mascot == MascotSize::Big, to("Big")), (c.say.it("Petite").into(), c.settings.mascot == MascotSize::Small, to("Small")), (c.say.it("Coupée").into(), c.settings.mascot == MascotSize::Off, to("Off"))]).margin(0.0, 0.0, 14.0, 0.0));
    } else if (6..10).contains(&st.page) { top.push(El::picture(c.logo(st.page as u8 - 6, 34.0), 34.0).margin(0.0, 0.0, 14.0, 0.0)); }
    top.push(kit.tool("close", c.say.it("Fermer"), false, Act::Close));

    let rows = match st.page { 0 => general(st, c), 1 => display(c), 2 => colors(st, c), 3 => alerts(st, c), 4 => shortcuts(st, c), 5 => help(c), 6 => claude(c), 7 => codex(st, c), 8 => gemini(c), 9 => mistral(c), 10 => tokens(c), MASCOT => mascot(st, c), _ => extensions(st, c) };
    let options = El::column(rows).margin(28.0, 0.0, 28.0, 24.0);
    let page = El::column(vec![El::row(top).tall(40.0).margin(28.0, 20.0, 16.0, 0.0), El::scroll("page", 0.0, options).grow().margin(0.0, 0.0, 4.0, 12.0)]).grow();
    El::row(vec![menu.down(Place::Fill), page])
}

fn section(c: &Context, title: Option<&str>, lines: Vec<Node>) -> Vec<Node> {
    let mut out = Vec::new();
    if let Some(t) = title { out.push(label(c.say.it(t), 14.0, true, c.look.soft).margin(0.0, 18.0, 0.0, -8.0)); }
    let rows = lines.into_iter().enumerate().map(|(i, l)| if i == 0 { l } else { El::column(vec![l]).pad(0.0, 1.0, 0.0, 0.0).line(c.look.line) }).collect();
    out.push(El::column(rows).bg(c.look.raised).round(c.look.corner(14.0)).margin(0.0, 18.0, 0.0, 0.0));
    out
}

fn line(c: &Context, title: &str, detail: Option<&str>, control: Node) -> Node {
    let mut texts = vec![label(title, 14.0, true, c.look.text)];
    if let Some(d) = detail { texts.push(wrapped(d, 13.0, c.look.muted)); }
    El::row(vec![El::column(texts).down(Place::Middle).margin(0.0, 0.0, 18.0, 0.0).grow(), control.down(Place::Middle)]).least(51.0).pad(16.0, 8.0, 16.0, 9.0)
}

fn flag(c: &Context, title: &str, detail: Option<&str>, key: &'static str) -> Node {
    let on = c.settings.yes(key);
    line(c, c.say.it(title), detail.map(|d| c.say.it(d)), Kit { look: c.look }.toggle(on, set(key, if on { "no" } else { "yes" })))
}

fn note(c: &Context, text: &str) -> Node { wrapped(c.say.it(text), 13.0, c.look.muted).margin(16.0, 9.0, 16.0, 0.0) }

fn select(st: &State, c: &Context, title: &'static str, choices: Vec<(String, bool, Act)>) -> Node {
    let open = st.unfolded == title;
    let now = choices.iter().find(|x| x.1).map(|x| x.0.clone()).unwrap_or_default();
    let field = El::row(vec![label(&now, 14.0, false, c.look.text).grow(), El::icon("down", 16.0, c.look.muted).margin(8.0, 0.0, 0.0, 0.0)]).wide(250.0).tall(34.0).round(c.look.corner(9.0)).pad(12.0, 0.0, 9.0, 1.0)
        .press(c.look.glass, c.look.glass_hover, Act::Unfold(if open { "" } else { title }));
    let head = line(c, c.say.it(title), None, field);
    if !open { return head; }
    let kit = Kit { look: c.look };
    let chips = choices.into_iter().map(|(name, on, act)| kit.chip(&name, on, if on { Act::Unfold("") } else { act })).collect();
    El::column(vec![head, El::wrap(chips).margin(16.0, 2.0, 10.0, 8.0)])
}

fn freshness(c: &Context) -> (Option<String>, Node) {
    use crate::update::{check, phase, weight, Check, Phase};
    let kit = Kit { look: c.look };
    if c.newer.is_empty() {
        let told = match check() { Check::UpToDate => Some(c.say.it("Tu as la dernière version.").to_string()), Check::Failed => Some(c.say.it("GitHub ne répond pas. Réessaie plus tard.").into()), _ => None };
        return (told, kit.plain(None, c.say.it(if check() == Check::Asking { "Je vérifie…" } else { "Vérifier" }), Act::CheckUpdate));
    }
    match phase() {
        Phase::Rest => {
            let size = weight().map(|w| format!(" ({})", c.say.with("{0} Mo", &[&ext::megabytes(w)]))).unwrap_or_default();
            (Some(c.say.with("La version {0} est sortie.", &[c.newer]) + &size), kit.main(None, c.say.it("Mettre à jour"), Act::GetUpdate))
        }
        Phase::Coming(now) => (Some(c.say.with("Je télécharge la version {0}…", &[c.newer])), El::row(vec![label(&c.say.with("{0} %", &[&now.to_string()]), 14.0, true, c.look.text).margin(0.0, 0.0, 12.0, 0.0), kit.plain(None, c.say.it("Annuler"), Act::GetUpdate)])),
        Phase::Trying => (Some(c.say.it("Je vérifie qu'elle démarre bien ici…").into()), El::space(1.0, 1.0)),
        Phase::Ready => (Some(c.say.it("Klaybou redémarre. Tes réglages sont gardés.").into()), El::space(1.0, 1.0)),
        Phase::Missed(why) => (Some(c.say.it(why).into()), El::row(vec![kit.plain(None, "GitHub", Act::Release).margin(0.0, 0.0, 8.0, 0.0), kit.main(None, c.say.it("Réessayer"), Act::GetUpdate)])),
    }
}

fn general(st: &State, c: &mut Context) -> Vec<Node> {
    let s = c.settings;
    let kit = Kit { look: c.look };
    let launch = [("Quand j'allume mon ordinateur", "Windows"), ("Quand j'ouvre un assistant", "Claude"), ("Seulement quand je l'ouvre", "Never")].map(|(t, v)| (c.say.it(t).to_string(), s.raw("launch") == v || v == "Never" && s.raw("launch").is_empty(), set("launch", v))).to_vec();
    let mut tongues = vec![(c.say.it("Automatique").to_string(), s.language.is_empty(), set("language", ""))];
    tongues.extend(crate::say::LANGUAGES.iter().map(|(code, name)| (name.to_string(), s.language == *code, set("language", *code))));
    let mut all = section(c, None, vec![select(st, c, "Démarrage", launch), select(st, c, "Langue", tongues)]);
    let (told, version) = freshness(c);
    all.extend(section(c, Some("Mises à jour"), vec![line(c, &c.say.with("Version {0}", &[crate::update::CURRENT]), told.as_deref(), version), flag(c, "Annoncer les nouvelles versions", Some("Une fois par jour, il demande à GitHub si une nouvelle version est sortie."), "updates")]));
    let reset = if st.resetting { kit.main(None, c.say.it("Tout effacer ?"), Act::Reset(true)) } else { kit.plain(None, c.say.it("Rétablir"), Act::Reset(false)) };
    all.extend(section(c, None, vec![line(c, c.say.it("Réglages par défaut"), Some(c.say.it("Ton Klaybou et tous les réglages, sauf tes touches.")), reset), line(c, c.say.it("Éteindre Klaybou"), None, kit.plain(Some("power"), c.say.it("Éteindre"), Act::Quit)), line(c, c.say.it("Désinstaller Klaybou"), Some(c.say.it("Supprime le programme, tes réglages et les mascottes téléchargées.")), kit.plain(Some("bin"), c.say.it("Désinstaller…"), Act::Uninstall))]));
    all
}

const SPOTS: [(Spot, &str, &str); 8] = [
    (Spot::TopLeft, "TopLeft", "En haut à gauche"), (Spot::Top, "Top", "En haut au milieu"), (Spot::TopRight, "TopRight", "En haut à droite"), (Spot::Left, "Left", "À gauche"),
    (Spot::Right, "Right", "À droite"), (Spot::BottomLeft, "BottomLeft", "En bas à gauche"), (Spot::Bottom, "Bottom", "En bas au milieu"), (Spot::BottomRight, "BottomRight", "En bas à droite"),
];

fn display(c: &mut Context) -> Vec<Node> {
    let s = c.settings;
    let look = c.look;
    let kit = Kit { look };
    let mut screen = vec![El::space(220.0, 10.0).bg(0x38000000).rounds([0.0, 0.0, 9.0, 9.0]).down(Place::End)];
    for (spot, code, name) in SPOTS {
        let here = spot == s.spot;
        let across = match spot { Spot::Top | Spot::Bottom => Place::Middle, Spot::TopLeft | Spot::Left | Spot::BottomLeft => Place::Start, _ => Place::End };
        let (down, bottom) = match spot { Spot::TopLeft | Spot::Top | Spot::TopRight => (Place::Start, false), Spot::Left | Spot::Right => (Place::Middle, false), _ => (Place::End, true) };
        let mark = El::space(42.0, 11.0).round(5.5).press(if here { look.clay_fill } else { 0x7A000000 }, if here { look.clay_fill } else { 0xFFFFFFFF }, set("spot", code));
        screen.push(El::column(vec![mark]).pad(10.0, 9.0, 10.0, 9.0).across(across).down(down).margin(0.0, 0.0, 0.0, if bottom && !(here && s.on_taskbar) { 6.0 } else { 0.0 }).act(set("spot", code)).tip(c.say.it(name)));
    }
    let sky = Paint::Down(vec![(0.0, 0xFF6F8CA3), (0.55, 0xFF93A6A6), (0.6, 0xFF557458), (1.0, 0xFF3E5945)]);
    let place = SPOTS.iter().find(|x| x.0 == s.spot).map(|x| x.2).unwrap_or("Où tu veux");
    let texts = El::column(vec![label(c.say.it("Position"), 13.0, false, look.muted), label(c.say.it(place), 16.0, true, look.text)]).down(Place::Middle).margin(22.0, 0.0, 0.0, 0.0);
    let mut all = vec![El::row(vec![El::layer(screen).wide(220.0).tall(124.0).bg(sky).round(look.corner(9.0)), texts]).pad(14.0, 14.0, 14.0, 14.0).bg(look.raised).round(look.corner(14.0)).margin(0.0, 18.0, 0.0, 0.0)];

    let mut lines = Vec::new();
    if matches!(s.spot, Spot::BottomLeft | Spot::Bottom | Spot::BottomRight) { lines.push(flag(c, "Sur la barre des tâches", Some("Sinon, il se pose juste au-dessus. Au milieu, il peut cacher des icônes."), "taskbar")); }
    let off = s.mascot == MascotSize::Off;
    lines.push(line(c, c.say.it("Afficher la mascotte"), Some(c.say.it("Sa taille et sa tenue se choisissent dans « Mascotte ».")), kit.toggle(!off, if off { set("mascot", "Big") } else if s.free() { Act::Set(vec![("mascot", "Off".into()), ("spot", "Top".into())]) } else { set("mascot", "Off") })));
    let roams = s.free() && s.yes("roams");
    let freed = |mut all: Vec<(&'static str, String)>| { if off { all.push(("mascot", "Big".into())); } all.push(("spot", "Free".into())); all };
    lines.push(line(c, c.say.it("En liberté sur l'écran"), Some(c.say.it("Klaybou quitte la barre, et tu le glisses où tu veux.")), kit.toggle(s.free(), if s.free() { set("spot", "Top") } else { Act::Set(freed(vec![])) })));
    lines.push(line(c, c.say.it("Se promener"), Some(c.say.it("La mascotte marche toute seule sur la barre du bas, s'arrête, puis repart.")), kit.toggle(roams, if roams { set("roams", "no") } else { Act::Set(freed(vec![("roams", "yes".into())])) })));
    let sizes = [("Petit", "0.85", 0.85), ("Normal", "1", 1.0), ("Grand", "1.25", 1.25)].map(|(t, v, n)| (c.say.it(t).to_string(), s.size == n, set("size", v))).to_vec();
    lines.push(line(c, c.say.it("Taille"), None, kit.segment(sizes)));
    all.extend(section(c, None, lines));
    let widths = |now: Breadth, key: &'static str| line(c, c.say.it("Largeur"), None, kit.segment([("Étroit", "Narrow", Breadth::Narrow), ("Normal", "Normal", Breadth::Normal), ("Large", "Wide", Breadth::Wide)].map(|(t, v, b)| (c.say.it(t).to_string(), now == b, set(key, v))).to_vec()));
    let (folded, open) = (widths(s.folded_breadth, "folded-breadth"), widths(s.breadth, "breadth"));
    let words = flag(c, "Afficher les textes", Some("« T'attend », « en cours » et « finie ». Sans eux, la barre est plus petite."), "words");
    all.extend(section(c, Some("Overlay fermé"), if s.free() { vec![words] } else { vec![folded, words] }));
    let mut lines = vec![open];
    if crate::codex::present() { lines.push(flag(c, "Une colonne par assistant", None, "columns")); }
    lines.push(line(c, c.say.it("Sessions visibles d'un coup"), Some(c.say.it("Les autres sont juste en dessous, à la molette.")), kit.segment((3..=10).map(|n| (n.to_string(), s.rows == n, set("rows", n.to_string()))).collect())));
    lines.push(flag(c, "Cacher les sessions au repos", None, "hides-idle"));
    all.extend(section(c, Some("Overlay ouvert"), lines));
    all
}

fn alerts(st: &State, c: &mut Context) -> Vec<Node> {
    let mut lines = vec![flag(c, "Montrer une carte", Some("Elle s'ouvre quelques secondes, puis se replie."), "toasts"), flag(c, "M'appeler", Some("Après une tâche de plus de 30 secondes. Tu décroches ou pas, et Claude ou Codex te raconte."), "rings")];
    if !able::talks() { lines.truncate(1); }
    if able::talks() && c.settings.yes("rings") {
        if c.hears { lines.push(flag(c, "Décrocher à la voix", Some("Dis « décroche » quand ça sonne. Le micro n'écoute que pendant la sonnerie, et rien ne quitte ton PC."), "ring-hears")); }
        lines.push(flag(c, "Sonnerie", Some("Coupe-la si tu préfères juste voir l'appel dans l'overlay."), "chimes"));
    }
    let mut all = section(c, None, vec![flag(c, "Mode discret", Some("Pas de carte, pas de sonnerie. Klaybou reste dans la barre et suit toujours tes sessions."), "quiet")]);
    all.extend(section(c, Some("Quand une tâche se termine"), lines));
    if !able::talks() { return all; }
    let mic = c.settings.raw("mic");
    let known = st.mics.iter().any(|m| m.0 == mic);
    let detail = if !known && !mic.is_empty() { "Le tien est débranché : celui de Windows prend le relais" } else { "Klaybou et l'app que tu appelles t'écoutent avec ce micro, dès le prochain appel." };
    let choices = std::iter::once((c.say.it("Celui de Windows").to_string(), !known, set("mic", ""))).chain(st.mics.iter().map(|m| (m.1.clone(), m.0 == mic, set("mic", m.0.clone())))).collect();
    all.extend(section(c, Some("Pendant un appel"), vec![select(st, c, "Micro", choices)]));
    all.push(note(c, detail));
    all
}

fn shortcuts(st: &State, c: &mut Context) -> Vec<Node> {
    let kit = Kit { look: c.look };
    let key = |name: &'static str, title: &str| {
        let set_to = c.settings.raw(crate::keys::setting(name));
        let waits = st.awaited == name;
        let text = if waits { c.say.it("Appuie sur une touche…").to_string() } else if set_to.is_empty() { c.say.it("Choisir une touche").to_string() } else { crate::keys::label(set_to, c.say) };
        let mut row = vec![if waits { kit.main(None, &text, Act::AwaitKey(name)) } else { kit.plain(None, &text, Act::AwaitKey(name)) }];
        if !set_to.is_empty() && !waits { row.push(kit.tool("close", c.say.it("Retirer la touche"), false, set(crate::keys::setting(name), "")).margin(6.0, 0.0, 0.0, 0.0)); }
        let warning = if waits && st.advice { "Cette touche sert à écrire : ajoute Ctrl ou Alt, ou prends une touche comme F9." } else if !waits && st.taken.contains(&name) { "Une autre application utilise déjà cette touche. Choisis-en une autre." } else { "" };
        line(c, c.say.it(title), (!warning.is_empty()).then(|| c.say.it(warning)), El::row(row))
    };
    if !able::key("talk") {
        let mut all = section(c, Some("Quand une IA te demande quelque chose"), vec![key("yes", "Autoriser ou valider"), key("no", "Refuser ou passer"), key("close", "Plus tard, ou fermer la carte")]);
        all.extend(section(c, Some("À tout moment"), vec![key("list", "Ouvrir ou replier la liste")]));
        return all;
    }
    let asking = vec![key("yes", "Autoriser ou valider"), key("no", "Refuser ou passer"), key("close", "Plus tard, ou fermer la carte"), flag(c, "Choisir une réponse avec 1, 2, 3…", Some("Une touche par choix, affichée sur chaque réponse."), "digits")];
    let always = vec![key("talk", "Parler ou raccrocher"), key("list", "Ouvrir ou replier la liste")];
    let mut all = section(c, Some("Quand une IA te demande quelque chose"), asking);
    all.push(note(c, "Actives seulement quand une carte est à l'écran. Le reste du temps, ton jeu les garde."));
    all.extend(section(c, Some("À tout moment"), always));
    all.push(note(c, "Elles marchent aussi en plein jeu, et le jeu ne les reçoit plus : prends des touches qui ne te servent pas."));
    all
}

fn help(c: &mut Context) -> Vec<Node> {
    let row = |icon: Option<&'static str>, title: &str, detail: &str| {
        let texts = El::column(vec![label(c.say.it(title), 14.0, true, c.look.text), wrapped(c.say.it(detail), 13.0, c.look.muted)]).down(Place::Middle).grow();
        let mut parts = Vec::new();
        if let Some(i) = icon { parts.push(El::icon(i, 20.0, c.look.clay).margin(0.0, 0.0, 14.0, 0.0)); }
        parts.push(texts);
        El::row(parts).pad(16.0, 8.0, 16.0, 9.0)
    };
    let sayings = vec![
        row(None, "« Tu en es où ? »", "Il te raconte ce qu'il a fait et ce qu'il lui reste."), row(None, "« Montre-moi une image du résultat »", "Elle s'ouvre en grand dans Klaybou, sans quitter ton jeu."),
        row(None, "« Montre-moi le code »", "Tu le lis sans quitter ton jeu, puis tu dis à Claude quoi en faire."), row(None, "« Ajoute un bouton pour partager »", "Demande ce que tu veux : il s'y met, et continue une fois l'appel fini."),
        row(None, "« L'image est bonne »", "Ça ferme l'image, et l'appel continue."), row(None, "« C'est bon »", "Ça raccroche. Sinon, 30 secondes de silence suffisent."),
    ];
    let gestures = vec![
        row(Some("mic"), "Le micro", "Appelle une session et parle-lui."), row(Some("pen"), "Le crayon", "Écris-lui, sa réponse arrive au même endroit."), row(Some("open"), "Clique sur une session", "Elle s'ouvre dans l'app Claude."),
        row(Some("bars"), "Le graphique", "Tes tokens, et le Klaybou qui va avec."), row(Some("settings"), "Les réglages, ou un clic droit", "Affichage, alertes, touches, et ton Klaybou."),
    ];
    let mut all = if able::talks() { section(c, Some("Pendant un appel, dis par exemple"), sayings) } else { Vec::new() };
    all.extend(section(c, Some("Dans la liste des sessions"), gestures.into_iter().skip(if able::talks() { 0 } else { 2 }).collect()));
    all
}

const CODEX_LIMIT: &str = "Codex donne ce chiffre à chaque réponse : il date de ta dernière utilisation.";

fn limit(c: &Context, brand: usize, origin: &str) -> Vec<Node> {
    use crate::limits::key;
    let mut lines = vec![flag(c, "Montrer la limite", Some("Une jauge dans la liste, et dans la barre à partir de 80 %."), key(brand, "")), flag(c, "Me prévenir avant la limite", Some(if brand == 3 { "Une carte à 80 %, une autre à 95 %." } else { "Une carte à 80 %, une autre à 95 %, et une quand tu es bloqué." }), key(brand, "warns"))];
    if brand != 3 { lines.push(flag(c, "Me dire quand ça repart", Some("Seulement si tu as été bloqué."), key(brand, "back"))); }
    let mut all = section(c, Some("Limite d'utilisation"), lines);
    all.push(note(c, origin));
    all
}

fn claude(c: &mut Context) -> Vec<Node> {
    let mut all = section(c, None, vec![flag(c, "Suivre les sessions", Some("Celles de l'app Claude et du terminal."), "follows"), flag(c, "Répondre depuis Klaybou", Some(if able::talks() { "Questions, autorisations et messages." } else { "Questions et autorisations." }), "answers"), flag(c, "Appels vocaux", Some("Avec la voix de l'app Claude."), "voice")].into_iter().take(if able::talks() { 3 } else if able::answers() { 2 } else { 1 }).collect());
    if !able::talks() && able::answers() { all.push(note(c, "Pour répondre d'ici, quitte l'app Claude et relance-la avec l'accessibilité (voir le README).")); }
    all.extend(limit(c, 0, if able::talks() { "Klaybou le demande à Claude Code. S'il n'est pas installé, il le lit dans l'app Claude, si sa fenêtre est ouverte." } else { "Klaybou le demande à Claude Code, qui doit être installé." }));
    all
}

fn mistral(c: &mut Context) -> Vec<Node> {
    let mut all = section(c, None, vec![flag(c, "Suivre Vibe", Some("Les sessions de code, dans l'app et dans le terminal."), "mistral-follows")]);
    all.push(note(c, "Klaybou te prévient quand Vibe a fini, te pose une question ou demande une autorisation. Tu lui réponds dans Vibe."));
    if able::talks() { all.extend(limit(c, 3, "Klaybou lit ce chiffre dans l'app Vibe : laisse sa fenêtre ouverte.")); }
    all
}

fn gemini(c: &mut Context) -> Vec<Node> {
    let mut all = section(c, None, vec![flag(c, "Suivre Gemini", Some("Klaybou te dit quand Gemini répond et quand il a fini."), "gemini-follows")]);
    all.push(note(c, "Klaybou lit seulement si l'app Gemini est en train de répondre. Il ne lit pas tes discussions."));
    all.push(note(c, "Laisse sa fenêtre ouverte ou réduite : une fois fermée, Klaybou ne peut plus savoir."));
    all
}

fn codex(st: &State, c: &mut Context) -> Vec<Node> {
    let kit = Kit { look: c.look };
    if !able::talks() {
        let mut all = section(c, None, vec![flag(c, "Suivre les sessions", Some("Dans leur propre colonne, avec leurs tokens."), "codex-follows")]);
        all.extend(limit(c, 1, CODEX_LIMIT));
        return all;
    }
    let calls = flag(c, "Appels vocaux", Some("Avec la voix de l'app Codex."), "codex-calls");
    if st.linked && st.trust == "trusted" {
        let mut all = section(c, None, vec![
            flag(c, "Suivre les sessions", Some("Dans leur propre colonne, avec leurs tokens."), "codex-follows"), flag(c, "Autoriser et refuser depuis Klaybou", Some("Même si Codex est réglé sur « Approuver à ma place »."), "codex-answers"),
            flag(c, "Envoyer des messages", None, "codex-writes"), calls,
        ]);
        all.extend(section(c, None, vec![line(c, c.say.it("Accord donné à Klaybou"), Some(c.say.it("Retire-le quand tu veux : Codex te posera ses questions lui-même.")), kit.plain(None, c.say.it("Débrancher"), Act::Hook(false)))]));
        all.extend(limit(c, 1, CODEX_LIMIT));
        return all;
    }
    let step = |rank: &str, title: &str, detail: &str, below: Option<Node>| {
        let mut texts = vec![label(c.say.it(title), 14.0, true, c.look.text), wrapped(c.say.it(detail), 13.0, c.look.muted)];
        texts.extend(below);
        let number = El::layer(vec![label(rank, 14.0, true, c.look.ink).across(Place::Middle)]).wide(26.0).tall(26.0).round(13.0).bg(c.look.clay_fill).down(Place::Start).margin(0.0, 1.0, 14.0, 0.0);
        El::row(vec![number, El::column(texts).grow()]).pad(16.0, 12.0, 16.0, 13.0)
    };
    let open = kit.main(Some("open"), c.say.it(if st.linked { "Ouvrir Codex" } else { "Brancher et ouvrir Codex" }), Act::Hook(true)).margin(0.0, 10.0, 0.0, 0.0);
    let wait = st.linked.then(|| El::row(vec![label(c.say.it("J'attends ton accord…"), 14.0, true, c.look.clay)]).margin(0.0, 8.0, 0.0, 0.0));
    let steps = vec![
        step("1", "Branche Klaybou", if st.refused { "Le fichier hooks.json de Codex n'a pas pu être modifié. Vérifie qu'il n'est pas abîmé." } else { "Klaybou ajoute une ligne dans les réglages de Codex, puis ouvre Codex." }, Some(open)),
        step("2", "Approuve dans Codex", "Dans les réglages de Codex, ouvre « Hooks », puis « Configuration utilisateur », et approuve la ligne de Klaybou.", None),
        step("3", "Reviens ici", "Klaybou voit ton accord tout seul. Tu n'auras pas à le refaire aux mises à jour.", wait),
    ];
    let mut all = section(c, Some("Une étape pour répondre à ses demandes"), steps);
    all.extend(section(c, Some("Sans cet accord, Klaybou sait déjà"), vec![flag(c, "Suivre tes sessions et tes tokens", None, "codex-follows"), flag(c, "Envoyer un message à Codex", None, "codex-writes"), calls]));
    all.extend(limit(c, 1, CODEX_LIMIT));
    all.push(note(c, "L'accord sert seulement à autoriser ou refuser depuis l'overlay. Si Klaybou est fermé, Codex te pose ses questions comme avant."));
    all
}

fn tokens(c: &mut Context) -> Vec<Node> {
    let kit = Kit { look: c.look };
    let now = c.currency();
    let mut lines = vec![flag(c, "Tokens dans la liste", Some("La consommation du jour, par session et au total."), "tokens")];
    if now != "none" { lines.push(flag(c, "Prix dans la liste", Some("Le prix approximatif de chaque session et de la journée."), "costs")); }
    let money = [("€", "EUR"), ("$", "USD"), (c.say.it("Masqué"), "none")].map(|(t, v)| (t.to_string(), now == v, set("money", v))).to_vec();
    lines.push(line(c, c.say.it("Coût estimé"), Some(c.say.it("Au prix public de l'API Claude. Avec un abonnement, ce n'est pas ce que tu paies.")), kit.segment(money)));
    let mut all = section(c, None, lines);
    all.extend(section(c, None, vec![line(c, c.say.it("Partager mes stats"), Some(c.say.it("Ta journée, ta semaine ou ton mois, en une image.")), kit.plain(Some("share"), c.say.it("Partager"), Act::Share))]));
    all.push(kit.main(Some("bars"), c.say.it("Voir mes tokens"), Act::Tokens).margin(0.0, 18.0, 0.0, 0.0));
    all
}

fn slide(id: &'static str, value: f32, wide: f32, paint: Paint) -> Node { El { w: Some(wide), h: Some(26.0), down: Place::Middle, ..El::new(Kind::Slide { id, value: value.clamp(0.0, 1.0), paint }) } }

pub fn dye_paints(h: f32, s: f32, l: f32, low: f32, high: f32) -> (Paint, Paint) {
    (Paint::Across(vec![(0.0, tint(h, s, low)), (0.5, tint(h, s, 0.5)), (1.0, tint(h, s, high))]), Paint::Across(vec![(0.0, tint(h, 0.0, l)), (1.0, tint(h, 1.0, l))]))
}

fn field(id: &'static str, text: &str, wide: f32, tall: f32, c: &Context) -> Node {
    El::layer(vec![El::new(Kind::Field { id, text: text.into(), color: c.look.text })]).wide(wide).tall(tall).pad(10.0, 0.0, 10.0, 0.0).bg(c.look.glass).round(c.look.corner(9.0)).down(Place::Middle).act(Act::Focus(id))
}

fn mascot(st: &State, c: &mut Context) -> Vec<Node> {
    let (s, look) = (c.settings, c.look);
    let kit = Kit { look };
    let tongue = c.say.tongue;
    let guest = st.guest(s);
    let mut dyes = Vec::new();
    if let Some(g) = guest {
        let mut head = vec![label(&g.title(tongue), 16.0, true, look.text)];
        if g.tinted && g.coats.len() < 2 { head.push(kit.chip(c.say.it("Ses couleurs"), s.mascot_color.is_none(), set("mascot-color", "")).margin(14.0, 0.0, 12.0, 0.0)); }
        dyes.push(El::row(head).margin(5.0, 0.0, 0.0, 4.0));
    }
    if guest.is_none_or(|g| g.tinted) {
        let now = if guest.is_some() { s.mascot_color.as_ref().map(|d| d.id.as_str()).unwrap_or("") } else { &s.color.id };
        let key = if guest.is_some() { "mascot-color" } else { "color" };
        let swatches = DYES.iter().map(|(id, name, rgb)| {
            let paint = if *id == "rainbow" { Paint::Across(rainbow(0.78, 0.60)) } else { Paint::Solid(0xFF000000 | (rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32) };
            El::layer(vec![El::space(22.0, 22.0).round(11.0).bg(paint).across(Place::Middle).down(Place::Middle)]).wide(32.0).tall(32.0).round(16.0).border(2.0, if now == *id { look.text } else { 0 }).margin(0.0, 0.0, 2.0, 2.0).press(0, look.glass, set(key, *id)).tip(c.say.it(name))
        }).collect();
        dyes.push(El::wrap(swatches).margin(0.0, 4.0, 0.0, 0.0));
    }
    if guest.is_none() {
        let (h, v, l) = split((s.color.rgb[0] as u32) << 16 | (s.color.rgb[1] as u32) << 8 | s.color.rgb[2] as u32);
        let (tones, vivid) = dye_paints(h, v, l, 0.12, 0.94);
        dyes.push(El::row(vec![label(c.say.it("Ta couleur"), 13.0, false, look.muted).margin(0.0, 0.0, 12.0, 0.0), slide("m-hue", h / 360.0, 150.0, Paint::Across(rainbow(0.85, 0.58))).margin(0.0, 0.0, 14.0, 0.0), slide("m-tone", (l - 0.12) / 0.82, 100.0, tones).margin(0.0, 0.0, 14.0, 0.0), slide("m-vivid", v, 80.0, vivid)]).margin(5.0, 8.0, 0.0, 0.0));
    }
    let model = El { w: Some(176.0), h: Some(176.0), ..El::new(Kind::Mascot) }.margin(6.0, -8.0, 0.0, -10.0);
    let mut all = vec![El::row(vec![model, El::column(dyes).down(Place::Middle).margin(14.0, 10.0, 14.0, 12.0).grow()]).bg(look.raised).round(look.corner(14.0)).margin(0.0, 18.0, 0.0, 18.0)];

    let side = (74.0 * c.zoom).ceil() as usize;
    let tile = |picture, tip: &str, on: bool, tall: bool, act: Act| {
        let image = El::picture(picture, 74.0).margin(-6.0, if tall { 0.0 } else { -10.0 }, -6.0, if tall { 0.0 } else { -8.0 });
        El::layer(vec![image]).wide(83.0).tall(if tall { 83.0 } else { 68.0 }).round(look.corner(12.0)).border(2.0, if on { look.clay_fill } else { 0 }).margin(0.0, 0.0, 8.0, 8.0).press(look.glass, look.glass_hover, act).tip(tip)
    };
    let bar = |c: &Context, names: Vec<&str>, luck: Vec<(&'static str, String)>, strip: Vec<(&'static str, String)>| El::row(vec![
        kit.segment(names.iter().enumerate().map(|(i, n)| (c.say.it(n).to_string(), i == st.shelf, Act::Shelf(i))).collect()), El::filler(),
        kit.tool("dice", c.say.it("Au hasard"), true, Act::Set(luck)).margin(0.0, 0.0, 8.0, 0.0), kit.plain(None, c.say.it("Tout enlever"), Act::Set(strip)),
    ]).margin(0.0, 0.0, 0.0, 12.0);
    let mut tiles = Vec::new();

    if let Some(g) = guest {
        let worn = &s.mascot_worn;
        let coat = if g.coats.iter().skip(1).any(|x| x.id == s.mascot_coat) { s.mascot_coat.as_str() } else { "" };
        let dyed = s.mascot_color.as_ref().map(|d| d.id.clone()).unwrap_or_default();
        let portrait = |c: &mut Context, dye: bool, coat: &str, worn: &[String]| {
            let key = format!("{}|{}|{}|{}|{coat}|{}|{side}", g.id, g.version, s.flat, if dye { &dyed } else { "" }, worn.join(","));
            c.gallery.as_mut()?.get(key, || Wardrobe::dressed(&g.folder, s.flat, s.mascot_color.clone().filter(|_| dye), coat, worn), "wave", false, None, side)
        };
        if g.coats.len() > 1 {
            all.push(label(c.say.it("Son pelage"), 14.0, true, look.soft).margin(0.0, 0.0, 0.0, 10.0));
            let coats = g.coats.iter().enumerate().map(|(i, x)| {
                let on = s.mascot_color.is_none() && (coat == x.id || i == 0 && coat.is_empty());
                let picture = portrait(c, false, if i == 0 { "" } else { &x.id }, worn);
                tile(picture, &x.title(tongue), on, true, Act::Set(vec![("mascot-coat", x.id.clone()), ("mascot-color", String::new())]))
            }).collect();
            all.push(El::wrap(coats).margin(0.0, 0.0, -10.0, 10.0));
        }
        if !g.accessories.is_empty() {
            let racks = racks(g);
            let mut names = vec!["Tenues"];
            names.extend(racks.iter().map(|r| r.0));
            let shelf = if st.shelf >= names.len() { 0 } else { st.shelf };
            all.push(bar(c, names, vec![("mascot-worn", guest_luck(g).join(","))], vec![("mascot-worn", String::new())]));
            if shelf == 0 {
                for (names, wear) in &g.outfits { let p = portrait(c, true, coat, wear); tiles.push(tile(p, &ext::named(names, tongue, ""), wear == worn, true, set("mascot-worn", wear.join(",")))); }
            } else {
                for a in &racks[shelf - 1].1 { let p = portrait(c, true, coat, std::slice::from_ref(&a.id)); tiles.push(tile(p, &a.title(tongue), worn.contains(&a.id), true, set("mascot-worn", g.toggle(worn, &a.id)))); }
            }
        }
    } else {
        let portrait = |c: &mut Context, worn: Vec<String>| {
            let key = format!("|{}|{}|{}|{side}", s.flat, s.color.id, worn.join(","));
            c.gallery.as_mut()?.get(key, || Wardrobe::host(s).wearing(worn), "work", false, None, side)
        };
        let keys = ["hat", "face", "body", "back", "hand"];
        let mut names = vec!["Tenues"];
        names.extend(RACKS.iter().map(|r| r.0));
        all.push(bar(c, names, luck(), keys.map(|k| (k, String::new())).to_vec()));
        let order = |o: [&str; 5]| [o[3], o[2], o[1], o[0], o[4]].map(String::from).to_vec();
        if st.shelf == 0 {
            for o in OUTFITS {
                let wear = order([o[1], o[2], o[3], o[4], o[5]]);
                let p = portrait(c, wear.clone());
                tiles.push(tile(p, c.say.it(o[0]), s.worn.to_vec() == wear, false, Act::Set(keys.iter().zip(&o[1..]).map(|(k, v)| (*k, v.to_string())).collect())));
            }
        } else {
            let (_, key, rack) = RACKS[(st.shelf - 1).min(4)];
            let now = &s.worn[[3, 2, 1, 0, 4][(st.shelf - 1).min(4)]];
            for (id, name) in rack.split(',').filter_map(|x| x.split_once('|')) { let p = portrait(c, vec![id.into()]); tiles.push(tile(p, c.say.it(name), now == id, false, set(key, id))); }
        }
    }
    all.push(El::wrap(tiles).margin(0.0, 0.0, -10.0, 0.0));

    let style = kit.segment(vec![(c.say.it("3D animé").into(), !s.flat, set("flat", "no")), (c.say.it("Léger").into(), s.flat, set("flat", "yes"))]);
    let mut lines = vec![line(c, c.say.it("Nom"), None, field("name", &st.name, 190.0, 34.0, c)), line(c, c.say.it("Style"), Some(c.say.it("Léger : un dessin simple, presque sans animation.")), style), flag(c, "Danser avec la musique", Some("Quand il travaille et qu'une appli joue de la musique."), "dances")];
    if guest.is_none() { lines.push(flag(c, "Mode Sigma", Some("De temps en temps, pendant qu'il travaille."), "sigma")); }
    all.extend(section(c, Some("Son caractère"), lines));
    all
}

fn grid(cards: Vec<Node>, across: usize) -> Vec<Node> {
    let mut rows = Vec::new();
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let mut row: Vec<Node> = cards.by_ref().take(across).map(|k| k.grow()).collect();
        while row.len() < across { row.push(El::filler()); }
        rows.push(El::row(row));
    }
    rows
}

fn extensions(st: &State, c: &mut Context) -> Vec<Node> {
    let (s, look) = (c.settings, c.look);
    let kit = Kit { look };
    let aisles = kit.segment(vec![(c.say.it("Mascottes").to_string(), !st.decors, Act::Aisle(false)), (c.say.it("Décors").to_string(), st.decors, Act::Aisle(true))]);
    let mut all = vec![El::row(vec![aisles, El::filler(), kit.plain(Some("folder"), c.say.it("Ouvrir le dossier"), Act::Folder)]).margin(0.0, 18.0, 0.0, 0.0)];
    let fresh: Vec<_> = st.extensions.iter().filter_map(|g| st.shop.newer(g).map(|o| (g, o))).collect();
    if !fresh.is_empty() {
        let names = fresh.iter().map(|(g, _)| g.title(c.say.tongue)).collect::<Vec<_>>().join(", ");
        let waits = fresh.iter().any(|(g, _)| st.shop.step(&g.id).is_none());
        let weight = c.say.with("{0} Mo", &[&ext::megabytes(fresh.iter().map(|(_, o)| o.weight).sum())]);
        let button = if waits { kit.main(None, c.say.it(if fresh.len() > 1 { "Tout mettre à jour" } else { "Mettre à jour" }), Act::FetchAll) } else { label(c.say.it("Mise à jour en cours…"), 13.0, false, look.muted) };
        all.push(El::row(vec![El::icon("renew", 20.0, look.clay).margin(0.0, 0.0, 14.0, 0.0), El::column(vec![label(c.say.it("Nouvelles versions disponibles"), 14.0, true, look.text), wrapped(&format!("{names} ({weight})"), 13.0, look.muted)]).down(Place::Middle).margin(0.0, 0.0, 14.0, 0.0).grow(), button.down(Place::Middle)]).pad(16.0, 12.0, 14.0, 12.0).bg(look.raised).round(look.corner(14.0)).margin(0.0, 14.0, 0.0, 0.0));
    }
    let side = (124.0 * c.zoom).ceil() as usize;
    let mut cards = Vec::new();
    let mine = c.gallery.as_mut().and_then(|x| x.get(format!("vitrine-hero|{}|{}|{}|{:?}|{}|{}|{:?}|{}|{side}", st.guest(s).map_or("", |g| g.version.as_str()), s.mascot_id, s.flat, s.mascot_color.as_ref().map(|d| &d.id), s.mascot_coat, s.mascot_worn.join(","), s.worn, s.color.id), || Wardrobe::of(s), "wave", false, None, side));
    if st.decors {
        let known = st.extensions.iter().any(|g| g.decor && g.problem.is_none() && g.id == s.decor);
        cards.push(showcase(c, Shown { over: mine.clone(), decor: true, ..Shown::of(None, c.say.it("Aucun décor"), "") }, !known, Act::Set(vec![("decor", String::new())]), None));
        for g in st.extensions.iter().filter(|g| g.problem.is_none() && g.decor) {
            let picture = c.gallery.as_mut().and_then(|x| x.get(format!("vitrine-decor|{}|{}|{}|{side}", g.id, g.version, s.flat), || Wardrobe::dressed(&g.folder, s.flat, None, "", &[]), "decor", false, None, side));
            let shown = Shown { over: mine.clone(), certified: st.certified.contains(&g.id), decor: true, ..Shown::of(picture, &g.title(c.say.tongue), &g.author) };
            cards.push(showcase(c, shown, g.id == s.decor, Act::Set(vec![("decor", g.id.clone())]), Some((g, st.removing == g.id))));
            renew(st, c, g, &mut cards);
        }
    } else {
        let chosen = st.guest(s).map(|g| g.id.clone()).unwrap_or_default();
        let adopt = |id: &str| { let mut set = vec![("mascot-id", id.to_string()), ("mascot-worn", String::new()), ("mascot-coat", String::new()), ("mascot-color", String::new())]; if s.mascot == MascotSize::Off { set.push(("mascot", "Big".into())); } Act::Set(set) };
        let own = c.gallery.as_mut().and_then(|g| g.get(format!("hote|{}|{}|{side}", s.flat, s.color.id), || Wardrobe::host(s).wearing(vec![]), "work", false, None, side));
        cards.push(showcase(c, Shown::of(own, "Klaybou", ""), chosen.is_empty(), adopt(""), None));
        for g in st.extensions.iter().filter(|g| g.problem.is_none() && !g.decor) {
            let used = g.id == chosen;
            let (dye, coat, worn) = if used { (s.mascot_color.clone(), s.mascot_coat.clone(), s.mascot_worn.clone()) } else { (None, String::new(), Vec::new()) };
            let key = format!("vitrine|{}|{}|{}|{:?}|{coat}|{}|{side}", g.id, g.version, s.flat, dye.as_ref().map(|d| &d.id), worn.join(","));
            let picture = c.gallery.as_mut().and_then(|x| x.get(key, || Wardrobe::dressed(&g.folder, s.flat, dye, &coat, &worn), "wave", false, None, side));
            cards.push(showcase(c, Shown { certified: st.certified.contains(&g.id), ..Shown::of(picture, &g.title(c.say.tongue), &g.author) }, used, adopt(&g.id), Some((g, st.removing == g.id))));
            renew(st, c, g, &mut cards);
        }
    }
    all.push(El::column(grid(cards, 3)).margin(-6.0, 12.0, -6.0, 0.0));
    for g in &st.extensions { if let Some((why, what)) = &g.problem {
        let text = c.say.with("« {0} » n'est pas acceptée. {1}", &[&g.id, &c.say.with(why, &[what])]);
        let bin = if st.removing == g.id { kit.main(None, c.say.it("Désinstaller ?"), Act::Remove(g.id.clone(), true)) } else { kit.tool("bin", c.say.it("Désinstaller"), false, Act::Remove(g.id.clone(), false)) };
        all.push(El::row(vec![wrapped(&text, 13.0, look.muted).grow().down(Place::Middle), bin.margin(12.0, 0.0, 0.0, 0.0)]).margin(16.0, 9.0, 16.0, 0.0));
    } }
    if let Some(why) = &st.kept { all.push(wrapped(&c.say.with("« {0} » n'a pas pu être désinstallée. Ferme les dossiers ouverts et réessaie.", &[why]), 13.0, look.clay).margin(16.0, 9.0, 16.0, 0.0)); }
    offers(st, c, &mut all);
    let complete = matches!(st.shop.reading, Reading::Done) && st.shop.offers.iter().filter(|o| o.decor == st.decors).all(|o| st.extensions.iter().any(|e| e.id == o.id));
    let title = if !complete { "Tu as créé une extension ?" } else if st.decors { "Tu as tous les décors" } else { "Tu as toutes les mascottes" };
    let words = El::column(vec![label(c.say.it(title), 14.0, true, look.text), wrapped(c.say.it("Propose ta création pour le catalogue. Des images seulement, et chaque fichier est vérifié."), 13.0, look.muted).margin(0.0, 1.0, 0.0, 0.0)]);
    all.push(El::row(vec![El::icon("gift", 20.0, look.clay).margin(0.0, 0.0, 14.0, 0.0), words.down(Place::Middle).margin(0.0, 0.0, 14.0, 0.0).grow(), kit.plain(None, c.say.it("Proposer"), Act::Propose).tip(c.say.it("Ouvre un formulaire sur GitHub.")).down(Place::Middle)]).pad(16.0, 13.0, 14.0, 13.0).bg(look.raised).round(look.corner(14.0)).margin(0.0, 20.0, 0.0, 0.0));
    all
}

fn renew(st: &State, c: &Context, g: &Extension, cards: &mut [Node]) {
    let Some(offer) = st.shop.newer(g) else { return };
    let Some(stage) = cards.last_mut().and_then(|k| k.kids.first_mut()) else { return };
    let (now, act, tip) = match st.shop.step(&g.id) {
        Some(now) => (Some(format!("{now} %")), Act::Fetch(g.id.clone(), false), c.say.it("Annuler").to_string()),
        None => (None, Act::Fetch(g.id.clone(), true), format!("{} ({})", c.say.it("Mettre à jour"), c.say.with("Version {0}, {1} Mo", &[&offer.version, &ext::megabytes(offer.weight)]))),
    };
    let wide = if now.is_some() { 52.0 } else { 30.0 };
    let sign = match now { Some(now) => label(&now, 12.5, true, c.look.ink).across(Place::Middle), None => El::icon("renew", 17.0, c.look.ink) };
    stage.kids.push(El::layer(vec![sign]).wide(wide).tall(30.0).round(c.look.corner(9.0)).press(c.look.clay_fill, c.look.clay_hover, act).tip(tip).across(Place::End).down(Place::Start).margin(0.0, 7.0, 43.0, 0.0));
}

fn offers(st: &State, c: &mut Context, all: &mut Vec<Node>) {
    let look = c.look;
    let kit = Kit { look };
    let fresh = |o: &&crate::catalogue::Offer| o.decor == st.decors && !st.extensions.iter().any(|e| e.id == o.id);
    if matches!(st.shop.reading, Reading::Done) && st.shop.missed.is_none() && !st.shop.offers.iter().any(|o| fresh(&o)) { return; }
    all.push(label(c.say.it("À installer"), 14.0, true, look.soft).margin(0.0, 26.0, 0.0, 0.0));
    if let Some((name, why)) = &st.shop.missed { all.push(wrapped(&c.say.with("« {0} » n'a pas pu être installée. {1}", &[name, c.say.it(why)]), 13.0, look.clay).margin(0.0, 7.0, 0.0, 3.0)); }
    let line = |text: &str| wrapped(text, 13.0, look.muted).margin(16.0, 9.0, 16.0, 0.0);
    match st.shop.reading {
        Reading::Never | Reading::Now => all.push(line(c.say.it("Lecture du catalogue…"))),
        Reading::Failed => all.push(El::row(vec![wrapped(c.say.it("Le catalogue n'est pas joignable pour l'instant."), 13.0, look.muted).grow().down(Place::Middle), kit.plain(None, c.say.it("Réessayer"), Act::Browse)]).margin(16.0, 9.0, 0.0, 0.0)),
        Reading::Done => {
            let cards: Vec<Node> = st.shop.offers.iter().filter(fresh).map(|o| {
                let end = match st.shop.step(&o.id) {
                    Some(now) => kit.chip(&format!("{now} %"), false, Act::Fetch(o.id.clone(), false)).tip(c.say.it("Annuler")),
                    None => kit.main(None, c.say.it("Installer"), Act::Fetch(o.id.clone(), true)),
                };
                let shown = Shown { certified: o.certified, decor: o.decor, weight: Some(o.weight), ..Shown::of(o.picture.clone(), &ext::named(&o.names, c.say.tongue, &o.id), &o.author) };
                card(c, shown, false, None, end.margin(0.0, 0.0, 0.0, 0.0).down(Place::Middle))
            }).collect();
            if !cards.is_empty() { all.push(El::column(grid(cards, 3)).margin(-6.0, 6.0, -6.0, 0.0)); }
        }
    }
}

fn sky() -> Paint { Paint::Down(vec![(0.0, 0xFF6F8CA3), (1.0, 0xFF8DA0A0)]) }

#[derive(Default)]
struct Shown { picture: Option<std::sync::Arc<crate::ui::Picture>>, over: Option<std::sync::Arc<crate::ui::Picture>>, name: String, author: String, certified: bool, decor: bool, weight: Option<u64> }

impl Shown { fn of(picture: Option<std::sync::Arc<crate::ui::Picture>>, name: &str, author: &str) -> Shown { Shown { picture, name: name.into(), author: author.into(), ..Default::default() } } }

fn showcase(c: &Context, mut shown: Shown, used: bool, act: Act, guest: Option<(&Extension, bool)>) -> Node {
    let look = c.look;
    let kit = Kit { look };
    let end = if let Some((g, true)) = guest { kit.main(None, c.say.it("Désinstaller ?"), Act::Remove(g.id.clone(), true)).down(Place::Middle) }
        else if used { El::icon("check", 20.0, look.green).margin(0.0, 0.0, 6.0, 0.0) }
        else { kit.chip(c.say.it("Utiliser"), false, act).margin(0.0, 0.0, 0.0, 0.0).down(Place::Middle) };
    let corner = guest.map(|(g, asked)| {
        El::layer(vec![El::icon(if asked { "close" } else { "bin" }, 17.0, 0xFFFFFFFF)]).wide(30.0).tall(30.0).round(look.corner(9.0)).press(0x33000000, 0x66000000, Act::Remove(if asked { String::new() } else { g.id.clone() }, false))
            .tip(if asked { c.say.it("Annuler") } else { c.say.it("Désinstaller") }).across(Place::End).down(Place::Start).margin(0.0, 7.0, 7.0, 0.0)
    });
    shown.weight = guest.map(|(g, _)| g.weight);
    card(c, shown, used, corner, end)
}

fn card(c: &Context, shown: Shown, used: bool, corner: Option<Node>, end: Node) -> Node {
    let look = c.look;
    let r = look.corner(12.0);
    let mut layers = vec![El::picture(shown.picture, 124.0).margin(0.0, -6.0, 0.0, -6.0)];
    if shown.over.is_some() { layers.push(El::picture(shown.over, 74.4).across(Place::Middle).down(Place::Middle).margin(0.0, 11.2, 0.0, 0.0)); }
    layers.extend(corner);
    let stage = El::layer(layers).tall(112.0).bg(sky()).rounds([r, r, 0.0, 0.0]);
    let mut proof = vec![if shown.certified {
        El::row(vec![El::icon("seal", 15.0, look.blue).margin(-1.0, 0.0, 5.0, 0.0), label(c.say.it("Certifiée"), 12.5, false, look.blue)]).tip(c.say.it("Faite par Klaybou, et ses fichiers n'ont pas été modifiés."))
    } else { label(if shown.author.is_empty() || shown.author == "Klaybou" { c.say.it(if shown.decor { "Décor" } else { "Mascotte" }) } else { &shown.author }, 12.5, false, look.muted) }];
    if let Some(weight) = shown.weight { proof.push(label(&c.say.with("{0} Mo", &[&ext::megabytes(weight)]), 12.5, false, look.muted).margin(10.0, 0.0, 0.0, 0.0)); }
    let row = El::row(vec![El::column(vec![label(&shown.name, 14.0, true, look.text), El::row(proof)]).down(Place::Middle).margin(0.0, 0.0, 8.0, 0.0).grow(), end]).tall(38.0).margin(12.0, 9.0, 10.0, 10.0);
    El::column(vec![stage, row]).bg(look.raised).round(r).border(2.0, if used { look.clay_fill } else { 0 }).margin(6.0, 6.0, 6.0, 6.0)
}

fn colors(st: &State, c: &mut Context) -> Vec<Node> {
    let (s, look) = (c.settings, c.look);
    let caption = |t: &str| label(c.say.it(t), 14.0, true, look.soft).margin(0.0, 18.0, 0.0, 0.0);
    let mut all = vec![caption("Thèmes tout prêts")];
    let mut themes = look::ready();
    if !s.own_look.is_empty() { themes.push(look::own(&s.own_look)); }
    let tiles = themes.into_iter().map(|p| {
        let worn = p.id == look.palette.id && p.name == look.palette.name;
        let act = Act::Set(vec![("look", p.id.to_string()), ("white", if p.light { "yes" } else { "no" }.into())]);
        let t = Look::with(p);
        let dots = El::row([t.clay, t.blue, t.green].map(|d| El::space(14.0, 14.0).round(7.0).bg(d).margin(0.0, 0.0, 6.0, 0.0)).to_vec()).margin(0.0, 8.0, 0.0, 0.0);
        let card = El::column(vec![El::column(vec![label(c.say.it(t.palette.name), 14.0, true, t.text), dots]).down(Place::Middle).grow().across(Place::Start)]).tall(66.0).round(11.0).pad(14.0, 11.0, 10.0, 0.0).border(1.0, t.rim).press(Paint::Down(vec![(0.0, t.panel.0), (1.0, t.panel.1)]), t.raised, act);
        El::column(vec![card]).pad(2.0, 2.0, 2.0, 2.0).round(14.0).border(2.0, if worn { look.clay_fill } else { 0 }).margin(3.0, 3.0, 3.0, 3.0)
    }).collect();
    all.push(El::column(grid(tiles, 3)).margin(-5.0, 10.0, -5.0, 0.0));

    all.push(caption("Tes couleurs"));
    let stage = El::layer(vec![sample(look)]).wide(206.0).bg(sky()).round(look.corner(10.0)).down(Place::Fill);
    let picks = [("background", "Fond"), ("raised", "Cases"), ("text", "Textes"), ("accent", "Couleur principale"), ("blue", "En cours"), ("green", "Terminé")].map(|(id, name)| {
        let here = id == st.pick;
        El::row(vec![El::space(18.0, 18.0).round(9.0).bg(look.palette.chosen[id]).border(1.0, look.glass_hover).margin(0.0, 0.0, 8.0, 0.0).down(Place::Middle), label(c.say.it(name), 13.0, false, if here { look.text } else { look.soft })])
            .tall(34.0).round(look.corner(9.0)).border(2.0, if here { look.clay_fill } else { 0 }).pad(8.0, 0.0, 11.0, 0.0).margin(0.0, 0.0, 5.0, 5.0).press(look.glass, look.glass_hover, Act::Pick(id))
    }).into_iter().collect();
    let (h, v, l) = split(look.palette.chosen[st.pick]);
    let (tones, vivid) = dye_paints(h, v, l, 0.0, 1.0);
    let slides = El::wrap(vec![slide("hue", h / 360.0, 128.0, Paint::Across(rainbow(0.85, 0.58))).margin(0.0, 3.0, 12.0, 0.0), slide("tone", l, 92.0, tones).margin(0.0, 3.0, 12.0, 0.0), slide("vivid", v, 72.0, vivid).margin(0.0, 3.0, 12.0, 0.0), field("code", &st.code, 88.0, 32.0, c).pad(8.0, 0.0, 4.0, 0.0)]).margin(0.0, 4.0, 0.0, 0.0);
    let tools = El::column(vec![El::wrap(picks), slides]).down(Place::Middle).margin(18.0, 0.0, 0.0, 0.0).grow();
    all.push(El::row(vec![stage, tools]).pad(14.0, 14.0, 14.0, 14.0).bg(look.raised).round(look.corner(14.0)).margin(0.0, 10.0, 0.0, 0.0));
    let (corners, glass) = (slide("corners", look.palette.corners / 1.6, 190.0, Paint::Solid(look.glass_hover)), slide("glass", (1.0 - look.palette.opacity) / 0.2, 190.0, Paint::Solid(look.glass_hover)));
    all.extend(section(c, None, vec![line(c, c.say.it("Arrondi des coins"), None, corners), line(c, c.say.it("Transparence"), None, glass)]));
    all.push(note(c, "Si un texte devenait illisible, Klaybou corrige sa couleur tout seul."));
    all
}

fn sample(look: &Look) -> Node {
    let mut bar = Vec::new();
    for (dot, wide) in [(look.clay, 34.0), (look.blue, 28.0), (look.green, 22.0)] {
        bar.push(El::space(8.0, 8.0).round(4.0).bg(dot).margin(0.0, 0.0, 5.0, 0.0).down(Place::Middle));
        bar.push(El::space(wide, 4.0).round(2.0).bg(look.soft).margin(0.0, 0.0, 11.0, 0.0).down(Place::Middle));
    }
    let texts = El::column(vec![El::space(62.0, 5.0).round(2.5).bg(look.text).across(Place::Start), El::space(44.0, 4.0).round(2.0).bg(look.muted).across(Place::Start).margin(0.0, 6.0, 0.0, 0.0)]).down(Place::Middle).grow();
    let button = El::layer(vec![El::space(18.0, 4.0).round(2.0).bg(look.ink).across(Place::Middle).down(Place::Middle)]).wide(34.0).tall(17.0).round(look.corner(5.0)).bg(look.clay_fill).down(Place::Middle);
    let row = El::row(vec![texts, El::space(30.0, 17.0).round(look.corner(5.0)).bg(look.glass).margin(0.0, 0.0, 5.0, 0.0).down(Place::Middle), button]).pad(9.0, 10.0, 9.0, 10.0).margin(7.0, 0.0, 7.0, 8.0).bg(look.asking).round(look.corner(8.0));
    let r = look.corner(14.0);
    El::column(vec![El::row(bar).margin(12.0, 9.0, 12.0, 8.0), row]).wide(178.0).bg(Paint::Down(vec![(0.0, look.panel.0), (1.0, look.panel.1)])).border(1.0, look.rim).rounds([0.0, 0.0, r, r]).across(Place::Middle).down(Place::Start)
}

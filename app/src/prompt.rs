use crate::act::{Act, Context};
use crate::assistants;
use crate::gfx::{Face, Font};
use crate::ui::{El, Kind, Kit, Place};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Asked { Install, Replace, Older, Uninstall, Tell }

pub struct State { pub kind: Asked, pub launch: &'static str, pub text: String, pub found: [bool; 4], pub follows: [bool; 4], pub mascot: bool, pub place: PathBuf, pub refused: bool }

impl State {
    pub fn new(kind: Asked, text: &str) -> State { State { kind, launch: "Windows", text: text.into(), found: if kind == Asked::Install { assistants::present() } else { [false; 4] }, follows: [true; 4], mascot: true, place: crate::setup::usual(), refused: false } }

    pub fn chosen(&self) -> Vec<(&'static str, String)> {
        let mut all = vec![("launch", self.launch.to_string()), ("installed", self.place.display().to_string())];
        all.extend((0..4).filter(|i| self.found[*i] && !self.follows[*i]).map(|i| (assistants::ALL[i].1, "no".to_string())));
        if !self.mascot { all.push(("mascot", "Off".into())); }
        all
    }
}

type Node = El<Act>;

pub fn build(st: &State, c: &mut Context) -> Node {
    let kit = Kit { look: c.look };
    let heading = |text: &str, size: f32| El::<Act>::text(text, Font { face: Face::Title, wraps: true, ..Font::bold(size) }, c.look.text);
    let wrapped = |text: &str, size: f32, color: u32| El::<Act>::text(text, Font { wraps: true, ..Font::text(size) }, color);
    let hero = |size: f32| El { down: Place::Middle, ..El::new(Kind::Mascot) }.wide(size).tall(size);
    let (yes, no) = match st.kind { Asked::Install => ("Installer", "Juste l'essayer"), Asked::Replace => ("Remplacer", "Annuler"), Asked::Older => ("Mettre à jour", "Annuler"), Asked::Uninstall => ("Désinstaller", "Annuler"), Asked::Tell => ("Fermer", "") };
    let mut buttons = vec![El::filler()];
    if !no.is_empty() { buttons.push(kit.plain(None, c.say.it(no), Act::Reply(false)).margin(0.0, 0.0, 8.0, 0.0)); }
    buttons.push(kit.main(None, c.say.it(yes), Act::Reply(true)));
    let buttons = El::row(buttons).margin(28.0, 18.0, 28.0, 24.0);
    if st.kind != Asked::Install {
        let right = El::column(vec![heading(&st.text, 16.0).margin(4.0, 30.0, 28.0, 0.0), El::filler(), buttons]).wide(350.0).least(170.0);
        return El::row(vec![hero(120.0).margin(18.0, 0.0, 8.0, 0.0), right]);
    }
    let rows = [("Windows", "Quand j'allume mon ordinateur", "Il est là dès que ta session s'ouvre."), ("Claude", "Quand j'ouvre un assistant", "Il apparaît avec l'un d'eux et disparaît quand tu les quittes."), ("Never", "Seulement quand je l'ouvre", "Il ne se lance jamais tout seul.")].map(|(when, title, detail)| {
        let chosen = st.launch == when;
        let dot = El::space(18.0, 18.0).round(9.0).border(if chosen { 5.5 } else { 1.5 }, if chosen { c.look.clay } else { c.look.muted }).down(Place::Middle).margin(0.0, 0.0, 13.0, 0.0);
        El::row(vec![dot, El::column(vec![El::text(c.say.it(title), Font::text(14.0), c.look.text), wrapped(c.say.it(detail), 12.5, c.look.muted)]).down(Place::Middle).grow()]).pad(14.0, 8.0, 14.0, 10.0).margin(0.0, 0.0, 0.0, 6.0).round(12.0).press(c.look.glass, c.look.glass_hover, Act::Start(when))
    });
    let part = |text: &str, above: f32| El::<Act>::text(c.say.it(text), Font::bold(13.5), c.look.text).margin(0.0, above, 0.0, 8.0);
    let mut texts = vec![heading(c.say.it("Installer Klaybou"), 24.0), wrapped(c.say.it("Tes assistants de code, sans quitter ton jeu."), 14.0, c.look.soft).margin(0.0, 4.0, 0.0, 0.0), part("Qui suivre ?", 16.0)];
    let found: Vec<usize> = (0..4).filter(|i| st.found[*i]).collect();
    if found.is_empty() { texts.push(wrapped(c.say.it("Aucun pour l'instant. Klaybou suivra ceux que tu installeras."), 12.5, c.look.muted)); }
    let logos: Vec<_> = found.iter().map(|i| c.logo(*i as u8, 20.0)).collect();
    let tiles = found.iter().zip(logos).map(|(i, logo)| {
        let on = st.follows[*i];
        let sign = El::layer(if on { vec![El::icon("check", 12.0, c.look.ink)] } else { vec![] }).wide(18.0).tall(18.0).round(6.0).bg(if on { c.look.clay_fill } else { 0 }).border(1.5, if on { c.look.clay_fill } else { c.look.muted }).down(Place::Middle);
        let name = El::text(assistants::ALL[*i].0, Font::text(14.0), if on { c.look.text } else { c.look.muted }).margin(10.0, 0.0, 8.0, 0.0).grow();
        El::row(vec![El::picture(logo, 20.0).fade(if on { 1.0 } else { 0.45 }), name, sign]).tall(40.0).pad(12.0, 0.0, 12.0, 0.0).round(12.0).press(c.look.glass, c.look.glass_hover, Act::Follow(*i)).wide(204.0)
    });
    let mut tiles: Vec<Node> = tiles.collect();
    while !tiles.is_empty() {
        let two: Vec<Node> = tiles.drain(..tiles.len().min(2)).enumerate().map(|(n, t)| t.margin(n as f32 * 6.0, 0.0, 0.0, 0.0)).collect();
        texts.push(El::row(two).margin(0.0, 0.0, 0.0, 6.0));
    }
    texts.push(part("Quand le lancer ?", 10.0));
    texts.extend(rows);
    texts.push(part("Où l'installer ?", 10.0));
    let path = El::text(st.place.display().to_string(), Font::text(13.0), c.look.soft).grow();
    texts.push(El::row(vec![path, kit.plain(None, c.say.it("Changer"), Act::ChoosePlace).margin(10.0, 0.0, 0.0, 0.0)]).pad(14.0, 5.0, 5.0, 5.0).round(12.0).bg(c.look.glass));
    if st.refused { texts.push(wrapped(c.say.it("Klaybou ne peut pas s'installer dans ce dossier. Choisis-en un autre."), 12.5, c.look.lost).margin(0.0, 6.0, 0.0, 0.0)); }
    let figure = if st.mascot { hero(220.0) } else { El::layer(vec![wrapped(c.say.it("Klaybou reste dans la barre, sans personnage."), 13.5, c.look.muted).down(Place::Middle)]).wide(190.0).tall(220.0) };
    let shown = El::row(vec![El::text(c.say.it("Afficher la mascotte"), Font::text(13.5), c.look.text).grow(), kit.toggle(st.mascot, Act::ShowMascot(!st.mascot)).margin(12.0, 0.0, 0.0, 0.0)]).margin(24.0, 0.0, 24.0, 28.0);
    let side = El::column(vec![El::filler(), figure.across(Place::Middle), El::filler(), shown]).wide(270.0).bg(c.look.raised);
    let right = El::column(vec![El::column(texts).margin(28.0, 24.0, 28.0, 0.0), buttons]).wide(470.0);
    El::layer(vec![El::row(vec![side, right]), kit.tool("close", c.say.it("Fermer"), false, Act::Close).across(Place::End).down(Place::Start).margin(0.0, 14.0, 14.0, 0.0)])
}

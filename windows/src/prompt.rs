use crate::act::{Act, Context};
use crate::gfx::{Face, Font};
use crate::ui::{El, Kind, Kit, Place};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Asked { Install, Replace, Older, Uninstall, Tell }

pub struct State { pub kind: Asked, pub launch: &'static str, pub text: String }

type Node = El<Act>;

pub fn build(st: &State, c: &Context) -> Node {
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
    let rows = [("Windows", "Quand j'allume mon ordinateur", "Il est là dès que ta session s'ouvre."), ("Claude", "Quand j'ouvre Claude", "Il apparaît avec l'app Claude et disparaît quand tu la quittes."), ("Never", "Seulement quand je l'ouvre", "Il ne se lance jamais tout seul.")].map(|(when, title, detail)| {
        let chosen = st.launch == when;
        let dot = El::space(18.0, 18.0).round(9.0).border(if chosen { 5.5 } else { 1.5 }, if chosen { c.look.clay } else { c.look.muted }).down(Place::Middle).margin(0.0, 0.0, 13.0, 0.0);
        El::row(vec![dot, El::column(vec![El::text(c.say.it(title), Font::text(14.0), c.look.text), wrapped(c.say.it(detail), 12.5, c.look.muted)]).down(Place::Middle).grow()]).pad(14.0, 8.0, 14.0, 10.0).margin(0.0, 0.0, 0.0, 6.0).round(12.0).press(c.look.glass, c.look.glass_hover, Act::Start(when))
    });
    let mut texts = vec![heading(c.say.it("Installer Klaybou"), 24.0), wrapped(c.say.it("Tes sessions Claude Code, sans quitter ton jeu."), 14.0, c.look.soft).margin(0.0, 4.0, 0.0, 18.0), El::text(c.say.it("Quand le lancer ?"), Font::bold(13.5), c.look.text).margin(0.0, 0.0, 0.0, 8.0)];
    texts.extend(rows);
    let side = El::layer(vec![hero(220.0).across(Place::Middle)]).wide(250.0).bg(c.look.raised);
    let right = El::column(vec![El::column(texts).margin(28.0, 24.0, 28.0, 0.0), buttons]).wide(450.0);
    El::layer(vec![El::row(vec![side, right]), kit.tool("close", c.say.it("Fermer"), false, Act::Close).across(Place::End).down(Place::Start).margin(0.0, 14.0, 14.0, 0.0)])
}

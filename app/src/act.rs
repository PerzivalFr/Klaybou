use crate::gfx::Gfx;
use crate::look::Look;
use crate::say::Say;
use crate::settings::Settings;
use crate::sprites::{logo, Gallery};
use crate::ui::Picture;
use crate::usage::currency;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    Header,
    Open(String),
    Recall(String),
    Dismiss(String),
    Customize,
    Tokens,
    Close,
    Quit,
    Page(usize),
    Set(Vec<(&'static str, String)>),
    Unfold(&'static str),
    Reset(bool),
    Shelf(usize),
    Pick(&'static str),
    Paint(&'static str, u32),
    Folder,
    Propose,
    Remove(String, bool),
    Fetch(String, bool),
    Browse,
    FetchAll,
    Aisle(bool),
    Period(i32),
    BySession(bool),
    Trophies(bool),
    Limits(bool),
    Share,
    Recap(bool),
    RecapDays(i32),
    RecapCopy,
    RecapSave,
    Quiet(bool),
    Level(usize),
    Slot(usize),
    Focus(&'static str),
    Talk(String),
    PickUp(String),
    HangUp,
    Write(String),
    Submit,
    CloseMessage,
    PickOption(usize),
    Confirm,
    SkipAsk,
    BackAsk,
    Decide(bool),
    TurnItem(i32),
    CloseItem,
    CopyItem,
    OpenItem,
    RevealItem,
    AwaitKey(&'static str),
    Hook(bool),
    CheckUpdate,
    GetUpdate,
    Release,
    Sharing(bool),
    CopyShare,
    SaveShare,
    MakeGif,
    Reply(bool),
    Start(&'static str),
    Follow(usize),
    ShowMascot(bool),
    ChoosePlace,
    Uninstall,
}

pub fn set(key: &'static str, value: impl Into<String>) -> Act { Act::Set(vec![(key, value.into())]) }

pub struct Context<'a> {
    pub settings: &'a Settings,
    pub look: &'a Look,
    pub say: &'a Say,
    pub gfx: &'a Gfx,
    pub zoom: f32,
    pub logos: &'a mut HashMap<(u8, u32), Option<Arc<Picture>>>,
    pub gallery: Option<&'a mut Gallery>,
    pub hears: bool,
    pub newer: &'a str,
}

impl Context<'_> {
    pub fn currency(&self) -> &'static str { currency(&self.settings.money, self.say.tongue) }

    pub fn priced(&self) -> bool { self.currency() != "none" && self.settings.costs }

    pub fn logo(&mut self, brand: u8, size: f32) -> Option<Arc<Picture>> {
        let side = (size * self.zoom).round() as u32;
        self.logos.entry((brand, side)).or_insert_with(|| logo(brand, side as usize).map(Arc::new)).clone()
    }
}

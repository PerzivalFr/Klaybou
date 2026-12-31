use crate::desk::{emblem, post, WM_LBUTTONDBLCLK, WM_RBUTTONUP};
use crate::gfx::Window;
use crate::say::Say;
use crate::settings::Settings;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use zbus::blocking::{connection::Builder, fdo::DBusProxy, Connection};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

pub const CALLED: u32 = 0x8001;

const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const ITEM: &str = "org.kde.StatusNotifierItem";
const MENU: &str = "com.canonical.dbusmenu";
const ITEM_PLACE: &str = "/StatusNotifierItem";
const MENU_PLACE: &str = "/MenuBar";

const ENTRIES: [&str; 8] = ["Paramètres", "Voir mes tokens", "Que lui demander ?", "Lancer la démo", "Couper les alertes", "", "Désinstaller…", "Quitter"];

type Traits = HashMap<String, OwnedValue>;
type Branch = (i32, Traits, Vec<OwnedValue>);
type Images = Vec<(i32, i32, Vec<u8>)>;

struct Shared { window: Window, name: Mutex<String>, chosen: AtomicUsize, revision: AtomicU32, link: OnceLock<Connection> }

impl Shared {
    fn name(&self) -> String { self.name.lock().map(|n| n.clone()).unwrap_or_default() }

    fn call(&self, message: u32) { post(self.window, CALLED, 0, message as isize); }

    fn choose(&self, id: i32) {
        if !(1..=ENTRIES.len() as i32).contains(&id) { return; }
        self.chosen.store(id as usize, Ordering::SeqCst);
        self.call(WM_RBUTTONUP);
    }

    fn tell(&self) {
        let revision = self.revision.fetch_add(1, Ordering::SeqCst) + 1;
        let Some(link) = self.link.get() else { return };
        for signal in ["NewTitle", "NewToolTip"] { let _ = link.emit_signal(None::<&str>, ITEM_PLACE, ITEM, signal, &()); }
        let _ = link.emit_signal(None::<&str>, MENU_PLACE, MENU, "LayoutUpdated", &(revision, 0i32));
    }
}

fn images() -> Images {
    [22, 32, 48, 64].into_iter().filter_map(|side| emblem::sized(side).map(|p| (side as i32, side as i32, p.chunks_exact(4).flat_map(|c| [c[3], c[0], c[1], c[2]]).collect()))).collect()
}

struct Item(Arc<Shared>);

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Item {
    #[zbus(property)]
    fn category(&self) -> &str { "ApplicationStatus" }
    #[zbus(property)]
    fn id(&self) -> &str { "klaybou" }
    #[zbus(property)]
    fn title(&self) -> String { self.0.name() }
    #[zbus(property)]
    fn status(&self) -> &str { "Active" }
    #[zbus(property)]
    fn window_id(&self) -> i32 { 0 }
    #[zbus(property)]
    fn icon_name(&self) -> &str { "" }
    #[zbus(property)]
    fn icon_theme_path(&self) -> &str { "" }
    #[zbus(property)]
    fn icon_pixmap(&self) -> Images { images() }
    #[zbus(property)]
    fn overlay_icon_name(&self) -> &str { "" }
    #[zbus(property)]
    fn overlay_icon_pixmap(&self) -> Images { Vec::new() }
    #[zbus(property)]
    fn attention_icon_name(&self) -> &str { "" }
    #[zbus(property)]
    fn attention_icon_pixmap(&self) -> Images { Vec::new() }
    #[zbus(property)]
    fn attention_movie_name(&self) -> &str { "" }
    #[zbus(property)]
    fn tool_tip(&self) -> (String, Images, String, String) { (String::new(), Vec::new(), self.0.name(), String::new()) }
    #[zbus(property)]
    fn item_is_menu(&self) -> bool { false }
    #[zbus(property)]
    fn menu(&self) -> OwnedObjectPath { OwnedObjectPath::try_from(MENU_PLACE).unwrap_or_default() }

    fn activate(&self, _x: i32, _y: i32) { self.0.call(WM_LBUTTONDBLCLK); }
    fn secondary_activate(&self, _x: i32, _y: i32) {}
    fn context_menu(&self, _x: i32, _y: i32) {}
    fn scroll(&self, _delta: i32, _orientation: &str) {}
}

struct Menu(Arc<Shared>);

fn owned(value: Value) -> Option<OwnedValue> { value.try_to_owned().ok() }

fn traits(id: i32) -> Option<Traits> {
    let all: Vec<(&str, Value)> = match id {
        0 => vec![("children-display", "submenu".into())],
        1.. => {
            let settings = Settings::load();
            match *ENTRIES.get(id as usize - 1)? {
                "" => vec![("type", "separator".into()), ("visible", true.into())],
                label => {
                    let label = if id == 5 && settings.yes("quiet") { "Réactiver les alertes" } else { label };
                    vec![("label", Say::new(&settings.language).it(label).replace('_', "__").into()), ("enabled", true.into()), ("visible", true.into())]
                }
            }
        }
        _ => return None,
    };
    Some(all.into_iter().filter_map(|(k, v)| Some((k.to_string(), owned(v)?))).collect())
}

fn branch(id: i32, deep: bool) -> Branch {
    let below = if id == 0 && deep { (1..=ENTRIES.len() as i32).filter_map(|i| owned(Value::from((i, traits(i)?, Vec::<OwnedValue>::new())))).collect() } else { Vec::new() };
    (id, traits(id).unwrap_or_default(), below)
}

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Menu {
    #[zbus(property)]
    fn version(&self) -> u32 { 3 }
    #[zbus(property)]
    fn text_direction(&self) -> &str { "ltr" }
    #[zbus(property)]
    fn status(&self) -> &str { "normal" }
    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> { Vec::new() }

    #[zbus(out_args("revision", "layout"))]
    fn get_layout(&self, parent_id: i32, recursion_depth: i32, _property_names: Vec<String>) -> (u32, Branch) { (self.0.revision.load(Ordering::SeqCst), branch(parent_id, recursion_depth != 0)) }

    fn get_group_properties(&self, ids: Vec<i32>, _property_names: Vec<String>) -> Vec<(i32, Traits)> {
        let ids = if ids.is_empty() { (0..=ENTRIES.len() as i32).collect() } else { ids };
        ids.into_iter().filter_map(|id| Some((id, traits(id)?))).collect()
    }

    fn get_property(&self, id: i32, name: &str) -> zbus::fdo::Result<OwnedValue> { traits(id).and_then(|mut t| t.remove(name)).ok_or_else(|| zbus::fdo::Error::InvalidArgs(name.into())) }

    fn event(&self, id: i32, event_id: &str, _data: Value<'_>, _timestamp: u32) { if event_id == "clicked" { self.0.choose(id); } }

    fn event_group(&self, events: Vec<(i32, String, OwnedValue, u32)>) -> Vec<i32> {
        for e in events { if e.1 == "clicked" { self.0.choose(e.0); } }
        Vec::new()
    }

    fn about_to_show(&self, _id: i32) -> bool { false }

    #[zbus(out_args("updates_needed", "id_errors"))]
    fn about_to_show_group(&self, _ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) { (Vec::new(), Vec::new()) }
}

fn live(shared: Arc<Shared>) -> zbus::Result<()> {
    let name = format!("{ITEM}-{}-1", std::process::id());
    let link = Builder::session()?.serve_at(ITEM_PLACE, Item(shared.clone()))?.serve_at(MENU_PLACE, Menu(shared.clone()))?.name(name.as_str())?.build()?;
    let _ = shared.link.set(link.clone());
    let changes = DBusProxy::new(&link)?.receive_name_owner_changed_with_args(&[(0, WATCHER)])?;
    let enter = || { let _ = link.call_method(Some(WATCHER), "/StatusNotifierWatcher", Some(WATCHER), "RegisterStatusNotifierItem", &name.as_str()); };
    enter();
    for change in changes { if change.args().is_ok_and(|a| a.new_owner().is_some()) { enter(); } }
    Ok(())
}

pub struct Tray { shared: Arc<Shared>, pub reborn: u32 }

impl Tray {
    pub fn new(window: Window, name: &str) -> Tray {
        let shared = Arc::new(Shared { window, name: Mutex::new(name.into()), chosen: AtomicUsize::new(0), revision: AtomicU32::new(1), link: OnceLock::new() });
        let own = shared.clone();
        let _ = std::thread::Builder::new().name("icône".into()).spawn(move || { let _ = live(own); });
        Tray { shared, reborn: 0 }
    }

    pub fn show(&self) {}

    pub fn rename(&mut self, name: &str) {
        if let Ok(mut n) = self.shared.name.lock() { *n = name.into(); }
        self.shared.tell();
    }

    pub fn menu(&self, _say: &Say, _quiet: bool) -> usize { self.shared.chosen.swap(0, Ordering::SeqCst) }
}

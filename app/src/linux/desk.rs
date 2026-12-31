use crate::fault::Fault;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::properties::{WmHints, WmHintsState, WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::randr::{self, ConnectionExt as _};
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xfixes::{ConnectionExt as _, SelectionEventMask};
use x11rb::protocol::xkb::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::protocol::Event as Told;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{cursor, resource_manager, CURRENT_TIME, NONE};

pub mod emblem;
mod keymap;
pub mod outline;
mod trial;

use keymap::{Grade, Key, Layout, Typist};
use outline::Area;

pub use crate::gfx::{Result, Window};

pub const WM_CLOSE: u32 = 0x0010;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_DISPLAYCHANGE: u32 = 0x007E;
pub const WM_INPUT: u32 = 0x00FF;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_HOTKEY: u32 = 0x0312;
const WM_MOUSELEAVE: u32 = 0x02A3;

const FAINT: u8 = 24;
const HALF: u8 = 127;
const CELL: i32 = 4;
const OUTLINE_EVERY: Duration = Duration::from_millis(200);
const PATIENCE: Duration = Duration::from_millis(60);
const LIFT_AFTER_CHANGE: Duration = Duration::from_millis(1500);
const LIFT_ANYWAY: Duration = Duration::from_secs(10);

pub struct Event(pub Window, pub u32, pub usize, pub isize);

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Overlay, Ghost, Dialog }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cursor { Arrow, Hand, Across, Down, Falling, Rising }

pub trait Quiet { fn quiet(&mut self) -> &mut Self; fn humble(&mut self) -> &mut Self; }

impl Quiet for Command {
    fn quiet(&mut self) -> &mut Command { self }
    fn humble(&mut self) -> &mut Command { unsafe { self.pre_exec(|| { libc::setpriority(libc::PRIO_PROCESS, 0, 10); Ok(()) }) } }
}

x11rb::atom_manager! {
    Names: NamesCookie {
        WM_PROTOCOLS, WM_DELETE_WINDOW, UTF8_STRING,
        _NET_ACTIVE_WINDOW, _NET_CURRENT_DESKTOP, _NET_SUPPORTING_WM_CHECK, _NET_WORKAREA,
        _NET_WM_DESKTOP, _NET_WM_ICON, _NET_WM_NAME, _NET_WM_PID, _NET_WM_PING, _NET_WM_USER_TIME,
        _NET_WM_STATE, _NET_WM_STATE_ABOVE, _NET_WM_STATE_SKIP_PAGER, _NET_WM_STATE_SKIP_TASKBAR, _NET_WM_STATE_STICKY, _KDE_NET_WM_STATE_SKIP_SWITCHER,
        _NET_WM_WINDOW_TYPE, _NET_WM_WINDOW_TYPE_DOCK, _NET_WM_WINDOW_TYPE_NORMAL, _KDE_NET_WM_WINDOW_TYPE_CRITICAL_NOTIFICATION,
        _MOTIF_WM_HINTS,
    }
}

type Place = (i32, i32, i32, i32);

struct Pane {
    kind: Kind,
    title: String,
    wanted: bool,
    mapped: bool,
    drawn: bool,
    place: (i32, i32),
    drift: (i32, i32),
    asked: Place,
    sheet: Pixmap,
    size: (i32, i32),
    alpha: u8,
    solid: bool,
    held: Option<Instant>,
    touch: Vec<Area>,
    late: Option<Vec<Area>>,
    outlined: Instant,
    contour: Vec<Area>,
    shape: Cursor,
    raised: Instant,
}

struct Desk {
    link: RustConnection,
    root: u32,
    depth: u8,
    visual: Visualid,
    colors: Colormap,
    pen: Gcontext,
    names: Names,
    shade: Atom,
    most: usize,
    swapped: bool,
    managed: bool,
    composited: bool,
    kde: bool,
    whole: Area,
    others: Vec<Area>,
    room: Area,
    rate: f64,
    scale: f32,
    cursors: Option<cursor::Handle>,
    pointers: HashMap<Cursor, u32>,
    panes: HashMap<u32, Pane>,
    layout: Layout,
    typist: Typist,
    over: u32,
    held: u32,
    moment: Timestamp,
    shuffled: Instant,
    writer: Option<(u32, u32)>,
    waiting: VecDeque<Told>,
    lost: bool,
}

thread_local! { static DESK: RefCell<Option<Desk>> = const { RefCell::new(None) }; }
static POSTED: Mutex<Vec<Event>> = Mutex::new(Vec::new());
static BELL: AtomicUsize = AtomicUsize::new(0);

fn on<T>(act: impl FnOnce(&mut Desk) -> T) -> Option<T> { DESK.with(|d| d.try_borrow_mut().ok()?.as_mut().map(act)) }

fn fault(e: impl std::fmt::Display) -> Fault { Fault(e.to_string()) }

pub fn post(window: Window, message: u32, wide: usize, long: isize) {
    if let Ok(mut all) = POSTED.lock() { all.push(Event(window, message, wide, long)); }
    ring(BELL.load(Ordering::SeqCst));
}

fn on_wayland() -> bool { std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) }

impl Desk {
    fn open() -> Result<Desk> {
        let (link, number) = RustConnection::connect(None).map_err(fault)?;
        let most = link.maximum_request_bytes().clamp(16 << 10, 4 << 20) - 64;
        let setup = link.setup();
        let screen = setup.roots.get(number).ok_or_else(|| Fault("aucun écran X11".into()))?.clone();
        let clear = |v: &&Visualtype| v.class == VisualClass::TRUE_COLOR && (v.red_mask, v.green_mask, v.blue_mask) == (0xFF0000, 0xFF00, 0xFF);
        let roomy = |depth: u8| setup.pixmap_formats.iter().any(|f| f.depth == depth && f.bits_per_pixel == 32);
        let found = [32, screen.root_depth].into_iter().filter(|d| roomy(*d)).find_map(|d| screen.allowed_depths.iter().filter(|a| a.depth == d).flat_map(|a| &a.visuals).find(clear).map(|v| (d, v.visual_id)));
        let (depth, visual) = found.ok_or_else(|| Fault("l'écran X11 n'a pas de couleurs sur 24 bits".into()))?;
        let swapped = setup.image_byte_order == ImageOrder::MSB_FIRST;
        let (colors, pen, small) = (link.generate_id().map_err(fault)?, link.generate_id().map_err(fault)?, link.generate_id().map_err(fault)?);
        link.create_colormap(ColormapAlloc::NONE, colors, screen.root, visual).map_err(fault)?.check().map_err(fault)?;
        link.create_pixmap(depth, small, screen.root, 1, 1).map_err(fault)?;
        link.create_gc(pen, small, &CreateGCAux::new().graphics_exposures(0)).map_err(fault)?.check().map_err(fault)?;
        link.free_pixmap(small).map_err(fault)?;
        link.shape_query_version().map_err(fault)?.reply().map_err(fault)?;
        let names = Names::new(&link).map_err(fault)?.reply().map_err(fault)?;
        let shade = link.intern_atom(false, format!("_NET_WM_CM_S{number}").as_bytes()).map_err(fault)?.reply().map_err(fault)?.atom;
        let base = resource_manager::new_from_default(&link).ok();
        let scale = base.as_ref().and_then(|b| b.get_value::<f32>("Xft.dpi", "").ok().flatten()).filter(|d| d.is_finite() && *d > 0.0).map_or(1.0, |d| (d / 96.0).clamp(0.5, 4.0));
        let cursors = base.as_ref().and_then(|b| cursor::Handle::new(&link, number, b).ok()?.reply().ok());
        let _ = link.change_window_attributes(screen.root, &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE));
        if link.randr_query_version(1, 5).is_ok_and(|c| c.reply().is_ok()) { let _ = link.randr_select_input(screen.root, randr::NotifyMask::SCREEN_CHANGE | randr::NotifyMask::CRTC_CHANGE | randr::NotifyMask::OUTPUT_CHANGE); }
        if link.xfixes_query_version(5, 0).is_ok_and(|c| c.reply().is_ok()) { let _ = link.xfixes_select_selection_input(screen.root, shade, SelectionEventMask::SET_SELECTION_OWNER | SelectionEventMask::SELECTION_WINDOW_DESTROY | SelectionEventMask::SELECTION_CLIENT_CLOSE); }
        let known = link.xkb_use_extension(1, 0).is_ok_and(|c| c.reply().is_ok_and(|r| r.supported));
        let mut desk = Desk {
            link, root: screen.root, depth, visual, colors, pen, names, shade, most, swapped, managed: false, composited: false,
            kde: std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("KDE")),
            whole: (0, 0, screen.width_in_pixels as i32, screen.height_in_pixels as i32), others: Vec::new(), room: (0, 0, 0, 0), rate: 60.0, scale,
            cursors, pointers: HashMap::new(), panes: HashMap::new(), layout: Layout::default(), typist: Typist::default(), over: 0, held: 0, moment: CURRENT_TIME,
            shuffled: Instant::now(), writer: None, waiting: VecDeque::new(), lost: false,
        };
        if known { desk.learn_keys(); }
        desk.look_around();
        desk.measure();
        Ok(desk)
    }

    fn numbers(&self, window: u32, name: Atom) -> Vec<u32> {
        let reply = self.link.get_property(false, window, name, AtomEnum::ANY, 0, 1024).ok().and_then(|c| c.reply().ok());
        reply.and_then(|r| r.value32().map(|v| v.collect())).unwrap_or_default()
    }

    fn look_around(&mut self) {
        let check = self.names._NET_SUPPORTING_WM_CHECK;
        self.managed = self.numbers(self.root, check).first().is_some_and(|w| *w != 0 && self.numbers(*w, check).first() == Some(w));
        let shaded = self.link.get_selection_owner(self.shade).ok().and_then(|c| c.reply().ok()).is_some_and(|r| r.owner != NONE);
        self.composited = self.depth == 32 && (shaded || on_wayland());
    }

    fn learn_keys(&mut self) {
        let (first, last) = (self.link.setup().min_keycode, self.link.setup().max_keycode);
        let parts = xkb::MapPart::KEY_TYPES | xkb::MapPart::KEY_SYMS;
        let asked = self.link.xkb_get_map(xkb::ID::USE_CORE_KBD.into(), parts, 0u16.into(), 0, 0, first, last - first + 1, 0, 0, 0, 0, 0u16.into(), 0, 0, 0, 0, 0, 0);
        let Some(map) = asked.ok().and_then(|c| c.reply().ok()) else { return };
        let grades = map.map.types_rtrn.unwrap_or_default().into_iter().map(|t| Grade { mask: u16::from(t.mods_mask) as u8, levels: t.map.iter().filter(|e| e.active).map(|e| (u16::from(e.mods_mask) as u8, e.level)).collect() }).collect();
        let keys = map.map.syms_rtrn.unwrap_or_default().into_iter().map(|k| Key { grades: k.kt_index, groups: k.group_info, width: k.width, signs: k.syms }).collect();
        self.layout = Layout { first: map.first_key_sym, grades, keys };
    }

    fn measure(&mut self) {
        let all: Vec<randr::MonitorInfo> = self.link.randr_get_monitors(self.root, true).ok().and_then(|c| c.reply().ok()).map(|r| r.monitors).unwrap_or_default().into_iter().filter(|m| m.width > 0 && m.height > 0).collect();
        let area = |m: &randr::MonitorInfo| (m.x as i32, m.y as i32, m.x as i32 + m.width as i32, m.y as i32 + m.height as i32);
        match all.iter().find(|m| m.primary).or(all.first()) {
            Some(main) => {
                self.whole = area(main);
                self.others = all.iter().map(area).filter(|a| *a != self.whole).collect();
                self.rate = main.outputs.iter().find_map(|o| self.rate_of(*o)).unwrap_or(60.0);
            }
            None => if let Some(g) = self.link.get_geometry(self.root).ok().and_then(|c| c.reply().ok()) { self.whole = (0, 0, g.width as i32, g.height as i32); self.others.clear(); },
        }
        self.clear_room();
    }

    fn rate_of(&self, output: u32) -> Option<f64> {
        let known = self.link.randr_get_screen_resources_current(self.root).ok()?.reply().ok()?;
        let crtc = self.link.randr_get_output_info(output, known.config_timestamp).ok()?.reply().ok()?.crtc;
        let mode = self.link.randr_get_crtc_info(crtc, known.config_timestamp).ok()?.reply().ok()?.mode;
        known.modes.iter().find(|m| m.id == mode).map(|m| outline::rate(m.dot_clock, m.htotal, m.vtotal, u32::from(m.mode_flags)))
    }

    fn clear_room(&mut self) -> bool {
        let desktop = self.numbers(self.root, self.names._NET_CURRENT_DESKTOP).first().copied().unwrap_or(0) as usize;
        let free = self.numbers(self.root, self.names._NET_WORKAREA);
        let one = free.get(desktop * 4..desktop * 4 + 4).or(free.get(..4)).map_or((0, 0, 0, 0), |f| { let f: Vec<i32> = f.iter().map(|v| *v as i32).collect(); (f[0], f[1], f[0].saturating_add(f[2]), f[1].saturating_add(f[3])) });
        let room = outline::room(self.whole, one, &self.others);
        std::mem::replace(&mut self.room, room) != room
    }

    fn words(&self, window: u32, name: Atom, kind: AtomEnum, values: &[u32]) { let _ = self.link.change_property32(PropMode::REPLACE, window, name, kind, values); }

    fn hint_keyboard(&self, window: u32, takes: bool) { let _ = WmHints { input: Some(takes), initial_state: Some(WmHintsState::Normal), ..WmHints::new() }.set(&self.link, window); }

    fn hint_place(&self, window: u32, at: Place) {
        let user = WmSizeHintsSpecification::UserSpecified;
        let hints = WmSizeHints { position: Some((user, at.0, at.1)), size: Some((user, at.2, at.3)), min_size: Some((at.2, at.3)), max_size: Some((at.2, at.3)), win_gravity: Some(Gravity::STATIC), ..WmSizeHints::new() };
        let _ = hints.set_normal_hints(&self.link, window);
    }

    fn create(&mut self, kind: Kind, title: &str, size: (i32, i32), at: (i32, i32)) -> Result<Window> {
        let id = self.link.generate_id().map_err(fault)?;
        let asked = self.raw(at, (0, 0), size);
        let heard = EventMask::KEY_PRESS | EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION | EventMask::LEAVE_WINDOW | EventMask::EXPOSURE | EventMask::STRUCTURE_NOTIFY;
        let look = CreateWindowAux::new().background_pixel(0).border_pixel(0).bit_gravity(Gravity::NORTH_WEST).colormap(self.colors).event_mask(heard);
        self.link.create_window(self.depth, id, self.root, asked.0 as i16, asked.1 as i16, asked.2 as u16, asked.3 as u16, 0, WindowClass::INPUT_OUTPUT, self.visual, &look).map_err(fault)?.check().map_err(fault)?;
        let now = Instant::now();
        let title = if title.is_empty() { "Klaybou" } else { title }.to_string();
        self.panes.insert(id, Pane { kind, title, wanted: false, mapped: false, drawn: false, place: at, drift: (0, 0), asked, sheet: NONE, size: (0, 0), alpha: 255, solid: false, held: None, touch: Vec::new(), late: None, outlined: now, contour: Vec::new(), shape: Cursor::Arrow, raised: now });
        self.hint_place(id, asked);
        self.introduce(id);
        self.point(id, Cursor::Arrow);
        if kind != Kind::Dialog { self.touch(id, &[]); }
        Ok(id as Window)
    }

    fn introduce(&self, id: u32) {
        let Some(pane) = self.panes.get(&id) else { return };
        let (n, dialog) = (&self.names, pane.kind == Kind::Dialog);
        let latin: Vec<u8> = pane.title.chars().map(|c| u8::try_from(c as u32).unwrap_or(b'?')).collect();
        let _ = self.link.change_property8(PropMode::REPLACE, id, AtomEnum::WM_NAME, AtomEnum::STRING, &latin);
        let _ = self.link.change_property8(PropMode::REPLACE, id, n._NET_WM_NAME, n.UTF8_STRING, pane.title.as_bytes());
        let _ = self.link.change_property8(PropMode::REPLACE, id, AtomEnum::WM_CLASS, AtomEnum::STRING, b"klaybou\0Klaybou\0");
        self.words(id, n._NET_WM_PID, AtomEnum::CARDINAL, &[std::process::id()]);
        self.words(id, n.WM_PROTOCOLS, AtomEnum::ATOM, &[n.WM_DELETE_WINDOW, n._NET_WM_PING]);
        let _ = self.link.change_property32(PropMode::REPLACE, id, n._MOTIF_WM_HINTS, n._MOTIF_WM_HINTS, &[2, 0, 0, 0, 0]);
        self.hint_keyboard(id, dialog);
        if dialog {
            let icon: Vec<u32> = [32, 64, 128].into_iter().filter_map(|side| emblem::sized(side).map(|p| (side as u32, p))).flat_map(|(side, p)| [side, side].into_iter().chain(p.chunks_exact(4).map(|c| u32::from_be_bytes([c[3], c[0], c[1], c[2]])).collect::<Vec<_>>())).collect();
            self.words(id, n._NET_WM_ICON, AtomEnum::CARDINAL, &icon);
        }
        self.dress(id, pane.kind);
    }

    fn states(&self) -> [u32; 5] { let n = &self.names; [n._NET_WM_STATE_ABOVE, n._NET_WM_STATE_SKIP_TASKBAR, n._NET_WM_STATE_SKIP_PAGER, n._NET_WM_STATE_STICKY, n._KDE_NET_WM_STATE_SKIP_SWITCHER] }

    fn dress(&self, id: u32, kind: Kind) {
        let n = &self.names;
        let types: &[u32] = if kind != Kind::Dialog && self.kde { &[n._KDE_NET_WM_WINDOW_TYPE_CRITICAL_NOTIFICATION, n._NET_WM_WINDOW_TYPE_DOCK] } else { &[n._NET_WM_WINDOW_TYPE_NORMAL] };
        self.words(id, n._NET_WM_WINDOW_TYPE, AtomEnum::ATOM, types);
        if kind == Kind::Dialog { return; }
        self.words(id, n._NET_WM_STATE, AtomEnum::ATOM, &self.states());
        self.words(id, n._NET_WM_DESKTOP, AtomEnum::CARDINAL, &[u32::MAX]);
        self.words(id, n._NET_WM_USER_TIME, AtomEnum::CARDINAL, &[0]);
    }

    fn raw(&self, at: (i32, i32), drift: (i32, i32), size: (i32, i32)) -> Place {
        let fit = |v: i32| v.clamp(-32_000, 32_000);
        (fit(at.0 + self.whole.0 + drift.0), fit(at.1 + self.whole.1 + drift.1), size.0.clamp(1, 32_000), size.1.clamp(1, 32_000))
    }

    fn touch(&self, id: u32, parts: &[Area]) { let _ = self.link.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, id, 0, 0, &boxes(parts)); }

    fn blit(&mut self, id: u32, pixels: &[u8], size: (i32, i32), at: (i32, i32), alpha: u8, dirty: Option<Area>) {
        let solid = !self.composited;
        let Some(pane) = self.panes.get(&id) else { return };
        if size.0 <= 0 || size.1 <= 0 || size.0 > 32_000 || size.1 > 32_000 || pixels.len() < size.0 as usize * size.1 as usize * 4 { return; }
        let fresh = pane.size != size;
        let whole = fresh || !pane.drawn || pane.alpha != alpha || pane.solid != solid || dirty.is_none();
        let part = outline::within(dirty.filter(|_| !whole).unwrap_or((0, 0, size.0, size.1)), size);
        let (asked, before) = (self.raw(at, pane.drift, size), pane.asked);
        let mut sheet = pane.sheet;
        if fresh {
            if sheet != NONE { let _ = self.link.free_pixmap(sheet); }
            let Ok(new) = self.link.generate_id() else { self.lost = true; return };
            sheet = new;
            let _ = self.link.create_pixmap(self.depth, sheet, self.root, size.0 as u16, size.1 as u16);
        }
        for r in outline::rows(part, self.most) {
            let ink = outline::ink(pixels, size.0, r, alpha, solid, self.swapped);
            let _ = self.link.put_image(ImageFormat::Z_PIXMAP, sheet, self.pen, (r.2 - r.0) as u16, (r.3 - r.1) as u16, r.0 as i16, r.1 as i16, 0, self.depth, &ink);
        }
        let resized = (asked.2, asked.3) != (before.2, before.3);
        if resized { self.hint_place(id, asked); }
        if asked != before { let _ = self.link.configure_window(id, &ConfigureWindowAux::new().x(asked.0).y(asked.1).width(asked.2 as u32).height(asked.3 as u32)); }
        let cut = solid && whole || solid && pane.kind != Kind::Dialog;
        let contour = cut.then(|| if alpha <= FAINT { Vec::new() } else { outline::drawn(pixels, size, 1, HALF) });
        let felt = (pane.kind != Kind::Ghost && (whole || pane.kind == Kind::Overlay)).then(|| if alpha <= FAINT { Vec::new() } else { outline::drawn(pixels, size, CELL, FAINT) });
        let was_solid = pane.solid;
        if let Some(contour) = contour.filter(|c| !was_solid || *c != pane.contour) {
            let _ = self.link.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::UNSORTED, id, 0, 0, &boxes(&contour));
            if let Some(p) = self.panes.get_mut(&id) { p.contour = contour; }
        } else if !solid && was_solid {
            let _ = self.link.shape_mask(shape::SO::SET, shape::SK::BOUNDING, id, 0, 0, NONE);
        }
        let waits = resized && self.managed && self.panes.get(&id).is_some_and(|p| p.mapped);
        if let Some(p) = self.panes.get_mut(&id) {
            (p.sheet, p.size, p.place, p.asked, p.alpha, p.solid, p.drawn) = (sheet, size, at, asked, alpha, solid, true);
            if waits { p.held.get_or_insert_with(Instant::now); }
            if let Some(felt) = felt { p.late = (felt != p.touch).then_some(felt); }
        }
        if !waits { self.copy(id, part); }
        self.outline(id, fresh);
        self.appear(id);
        self.flush();
    }

    fn outline(&mut self, id: u32, now: bool) {
        let busy = self.held == id;
        let Some(p) = self.panes.get_mut(&id).filter(|p| p.late.is_some() && !busy && (now || !p.mapped || p.outlined.elapsed() > OUTLINE_EVERY)) else { return };
        let parts = p.late.take().unwrap_or_default();
        p.touch = parts.clone();
        p.outlined = Instant::now();
        self.touch(id, &parts);
    }

    fn copy(&self, id: u32, part: Area) {
        let Some(p) = self.panes.get(&id).filter(|p| p.sheet != NONE && part.2 > part.0 && part.3 > part.1) else { return };
        let _ = self.link.copy_area(p.sheet, id, self.pen, part.0 as i16, part.1 as i16, part.0 as i16, part.1 as i16, (part.2 - part.0) as u16, (part.3 - part.1) as u16);
    }

    fn redraw(&mut self, id: u32) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        p.held = None;
        let size = p.size;
        self.copy(id, (0, 0, size.0, size.1));
    }

    fn appear(&mut self, id: u32) {
        let Some(p) = self.panes.get_mut(&id).filter(|p| p.wanted && p.drawn && !p.mapped) else { return };
        p.mapped = true;
        let kind = p.kind;
        self.dress(id, kind);
        let _ = self.link.map_window(id);
        self.shuffled = Instant::now();
    }

    fn show(&mut self, id: u32, on: bool) {
        let Some(p) = self.panes.get_mut(&id) else { return };
        p.wanted = on;
        if on { self.appear(id); } else if p.mapped {
            p.mapped = false;
            self.unfocus(id);
            let _ = self.link.unmap_window(id);
            let gone = UnmapNotifyEvent { response_type: UNMAP_NOTIFY_EVENT, sequence: 0, event: self.root, window: id, from_configure: false };
            let _ = self.link.send_event(false, self.root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, gone);
        }
        self.flush();
    }

    fn destroy(&mut self, id: u32) {
        self.unfocus(id);
        let Some(p) = self.panes.remove(&id) else { return };
        if p.sheet != NONE { let _ = self.link.free_pixmap(p.sheet); }
        let _ = self.link.destroy_window(id);
        if self.held == id { self.held = 0; }
        if self.over == id { self.over = 0; }
        self.flush();
    }

    fn ask_manager(&self, id: u32, name: Atom, data: [u32; 5]) { let _ = self.link.send_event(false, self.root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ClientMessageEvent::new(32, id, name, data)); }

    fn activate(&self, id: u32, insist: bool) {
        if self.panes.contains_key(&id) { let _ = self.link.configure_window(id, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE)); }
        if self.managed { self.ask_manager(id, self.names._NET_ACTIVE_WINDOW, [2, self.moment, 0, 0, 0]); }
        if insist || !self.managed { let _ = self.link.set_input_focus(InputFocus::POINTER_ROOT, id, CURRENT_TIME); }
        let _ = self.link.flush();
    }

    fn in_front(&self) -> u32 {
        let active = self.numbers(self.root, self.names._NET_ACTIVE_WINDOW).first().copied().unwrap_or(0);
        if self.managed && active != 0 { return active; }
        self.link.get_input_focus().ok().and_then(|c| c.reply().ok()).map_or(0, |r| r.focus)
    }

    fn keyboard(&mut self, id: u32) {
        let Some(kind) = self.panes.get(&id).map(|p| p.kind) else { return };
        if kind != Kind::Dialog {
            let before = self.in_front();
            if self.writer.is_none_or(|w| w.0 != id) { self.writer = Some((id, if before == id { 0 } else { before })); }
            self.hint_keyboard(id, true);
        }
        self.activate(id, true);
    }

    fn unfocus(&mut self, id: u32) {
        let Some((_, before)) = self.writer.take_if(|w| w.0 == id) else { return };
        let front = self.in_front() == id;
        self.hint_keyboard(id, false);
        if front && before > 1 && self.link.get_window_attributes(before).is_ok_and(|c| c.reply().is_ok_and(|r| r.map_state == MapState::VIEWABLE)) { self.activate(before, !self.managed); }
        else if front { let _ = self.link.set_input_focus(InputFocus::POINTER_ROOT, u32::from(InputFocus::POINTER_ROOT), CURRENT_TIME); }
        self.flush();
    }

    fn point(&mut self, id: u32, shape: Cursor) {
        let names: &[&str] = match shape { Cursor::Arrow => &["left_ptr", "default"], Cursor::Hand => &["pointer", "hand2"], Cursor::Across => &["ew-resize", "sb_h_double_arrow"], Cursor::Down => &["ns-resize", "sb_v_double_arrow"], Cursor::Falling => &["nwse-resize", "size_fdiag", "bottom_right_corner"], Cursor::Rising => &["nesw-resize", "size_bdiag", "bottom_left_corner"] };
        let found = match self.pointers.get(&shape) { Some(p) => *p, None => { let p = self.cursors.as_ref().and_then(|c| names.iter().find_map(|n| c.load_cursor(&self.link, n).ok().filter(|p| *p != NONE))).unwrap_or(NONE); self.pointers.insert(shape, p); p } };
        if let Some(p) = self.panes.get_mut(&id) { p.shape = shape; }
        let _ = self.link.change_window_attributes(id, &ChangeWindowAttributesAux::new().cursor(found));
    }

    fn pointer(&self) -> Option<(i32, i32)> { self.link.query_pointer(self.root).ok()?.reply().ok().map(|p| (p.root_x as i32 - self.whole.0, p.root_y as i32 - self.whole.1)) }

    fn lift(&mut self, id: u32) {
        let recent = self.shuffled.elapsed() < LIFT_AFTER_CHANGE;
        let Some(p) = self.panes.get_mut(&id).filter(|p| p.mapped && (recent || p.raised.elapsed() > LIFT_ANYWAY)) else { return };
        p.raised = Instant::now();
        let _ = self.link.configure_window(id, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
    }

    fn flush(&mut self) { if self.link.flush().is_err() { self.lost = true; } }

    fn gather(&mut self) -> bool {
        self.flush();
        loop { match self.link.poll_for_event() { Ok(Some(e)) => self.waiting.push_back(e), Ok(None) => break, Err(_) => { self.lost = true; break; } } }
        self.lost || !self.waiting.is_empty()
    }

    fn hear(&mut self, out: &mut Vec<Event>) -> bool {
        self.gather();
        let (mut screens, mut room) = (false, false);
        while let Some(told) = self.waiting.pop_front() {
            match told {
                Told::RandrScreenChangeNotify(_) | Told::RandrNotify(_) => screens = true,
                Told::XfixesSelectionNotify(e) if e.selection == self.shade => { let before = self.composited; self.look_around(); if before != self.composited { out.push(Event(0, WM_DISPLAYCHANGE, 0, 0)); } }
                Told::PropertyNotify(e) if e.window == self.root => {
                    let n = &self.names;
                    if e.atom == n._NET_WORKAREA || e.atom == n._NET_CURRENT_DESKTOP { room = true; }
                    if e.atom == n._NET_ACTIVE_WINDOW { self.shuffled = Instant::now(); }
                    if e.atom == n._NET_SUPPORTING_WM_CHECK { self.look_around(); }
                }
                Told::MappingNotify(e) if e.request != Mapping::POINTER => self.learn_keys(),
                other => self.translate(other, out),
            }
        }
        if screens { self.measure(); out.push(Event(0, WM_DISPLAYCHANGE, 0, 0)); } else if room && self.clear_room() { out.push(Event(0, WM_SETTINGCHANGE, 0, 0)); }
        let all: Vec<u32> = self.panes.keys().copied().collect();
        for id in all {
            if self.panes.get(&id).is_some_and(|p| p.held.is_some_and(|h| h.elapsed() > PATIENCE)) { self.redraw(id); }
            self.outline(id, false);
        }
        self.flush();
        !self.lost
    }

    fn translate(&mut self, told: Told, out: &mut Vec<Event>) {
        match told {
            Told::MotionNotify(e) => {
                (self.moment, self.over) = (e.time, e.event);
                crate::grip::note_held(keymap::held(u16::from(e.state)));
                let fresh = Event(e.event as Window, WM_MOUSEMOVE, 0, outline::spot(e.event_x as i32, e.event_y as i32));
                match out.last_mut() { Some(last) if last.1 == WM_MOUSEMOVE && last.0 == fresh.0 => *last = fresh, _ => out.push(fresh) }
            }
            Told::ButtonPress(e) => self.press(&e, out),
            Told::ButtonRelease(e) => {
                self.moment = e.time;
                let message = match e.detail { 1 => WM_LBUTTONUP, 3 => WM_RBUTTONUP, _ => return };
                out.push(Event(e.event as Window, message, 0, outline::spot(e.event_x as i32, e.event_y as i32)));
            }
            Told::LeaveNotify(e) if self.held == 0 && e.detail != NotifyDetail::INFERIOR => {
                if self.over == e.event { self.over = 0; }
                out.push(Event(e.event as Window, WM_MOUSELEAVE, 0, 0));
            }
            Told::KeyPress(e) => {
                self.moment = e.time;
                let state = u16::from(e.state);
                crate::grip::note_held(keymap::held(state));
                let (key, window) = (self.layout.virtual_key(e.detail, state), e.event as Window);
                if key != 0 { out.push(Event(window, WM_KEYDOWN, key as usize | (keymap::held(state) as usize) << 16, 0)); }
                for unit in self.typist.units(&self.layout, e.detail, state) { out.push(Event(window, WM_CHAR, unit as usize, 0)); }
            }
            Told::Expose(e) if e.count == 0 => self.redraw(e.window),
            Told::ConfigureNotify(e) => if self.panes.get(&e.window).is_some_and(|p| p.held.is_some() && (e.width as i32, e.height as i32) == (p.asked.2, p.asked.3)) { self.redraw(e.window); },
            Told::MapNotify(e) => self.settle(e.window),
            Told::ClientMessage(e) if e.type_ == self.names.WM_PROTOCOLS && e.format == 32 => {
                let data = e.data.as_data32();
                if data[0] == self.names.WM_DELETE_WINDOW { out.push(Event(e.window as Window, WM_CLOSE, 0, 0)); }
                if data[0] == self.names._NET_WM_PING { let _ = self.link.send_event(false, self.root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ClientMessageEvent { response_type: CLIENT_MESSAGE_EVENT, window: self.root, ..e }); }
            }
            _ => {}
        }
    }

    fn press(&mut self, e: &ButtonPressEvent, out: &mut Vec<Event>) {
        self.moment = e.time;
        self.over = e.event;
        crate::grip::note_held(keymap::held(u16::from(e.state)));
        let Some(p) = self.panes.get_mut(&e.event) else { return };
        let (x, y) = (e.event_x as i32, e.event_y as i32);
        match e.detail {
            1 => {
                if p.kind == Kind::Dialog && self.held == 0 {
                    let real = (e.root_x as i32 - x, e.root_y as i32 - y);
                    p.drift = (real.0 - self.whole.0 - p.place.0, real.1 - self.whole.1 - p.place.1);
                    (p.asked.0, p.asked.1) = real;
                }
                if self.writer.is_some_and(|w| w.0 == e.event) { self.activate(e.event, true); }
                out.push(Event(e.event as Window, WM_LBUTTONDOWN, 0, outline::spot(x, y)));
            }
            4 | 5 => { let by: i16 = if e.detail == 4 { 120 } else { -120 }; out.push(Event(e.event as Window, WM_MOUSEWHEEL, (by as u16 as usize) << 16, outline::spot(p.place.0 + x, p.place.1 + y))); }
            _ => {}
        }
    }

    fn settle(&mut self, id: u32) {
        let Some(p) = self.panes.get(&id).filter(|_| self.managed) else { return };
        let _ = self.link.configure_window(id, &ConfigureWindowAux::new().x(p.asked.0).y(p.asked.1));
        if p.kind == Kind::Dialog { return; }
        self.touch(id, &p.touch);
        let s = self.states();
        for (a, b) in [(s[0], s[3]), (s[1], s[2]), (s[4], 0)] { self.ask_manager(id, self.names._NET_WM_STATE, [1, a, b, 1, 0]); }
    }

    fn release(&mut self) {
        let id = std::mem::take(&mut self.held);
        let Some((at, p)) = self.pointer().zip(self.panes.get(&id)) else { return };
        let (x, y) = (at.0 - p.place.0 - p.drift.0, at.1 - p.place.1 - p.drift.1);
        if x < 0 || y < 0 || x >= p.size.0 || y >= p.size.1 { post(id as Window, WM_MOUSELEAVE, 0, 0); }
    }
}

fn boxes(parts: &[Area]) -> Vec<Rectangle> { parts.iter().map(|a| Rectangle { x: a.0 as i16, y: a.1 as i16, width: (a.2 - a.0) as u16, height: (a.3 - a.1) as u16 }).collect() }

pub fn blit(window: Window, pixels: &[u8], size: (i32, i32), at: (i32, i32), alpha: u8, dirty: Option<(i32, i32, i32, i32)>) { on(|d| d.blit(window as u32, pixels, size, at, alpha, dirty)); }

pub fn harden() {
    let told = match crate::option("--check").as_deref() { Some("bureau") => report(), Some("bureau-essai") => trial::run(), _ => return };
    println!("{told}");
    let _ = std::io::Write::flush(&mut std::io::stdout());
    leave(told.contains("RATÉ") as u32)
}

pub fn leave(code: u32) -> ! { unsafe { libc::_exit(code as i32) } }

pub fn start() -> Result<()> {
    if on(|_| ()).is_some() { return Ok(()); }
    match Desk::open() {
        Ok(desk) => { DESK.with(|d| *d.borrow_mut() = Some(desk)); Ok(()) }
        Err(e) => {
            let e = Fault(format!("Klaybou n'a pas trouvé d'affichage X11 (DISPLAY={}) : {e}", std::env::var("DISPLAY").unwrap_or_default()));
            eprintln!("{e}");
            Err(e)
        }
    }
}

pub fn scale() -> f32 { on(|d| d.scale).unwrap_or(1.0) }

pub fn create(kind: Kind, title: &str, size: (i32, i32), at: (i32, i32)) -> Result<Window> { on(|d| d.create(kind, title, size, at)).unwrap_or_else(|| Err(Fault("pas d'affichage X11".into()))) }

pub fn destroy(window: Window) { on(|d| d.destroy(window as u32)); }

pub fn show(window: Window, on_: bool) { on(|d| d.show(window as u32, on_)); }

pub fn present(window: Window, focus: bool) {
    on(|d| {
        if !focus { d.words(window as u32, d.names._NET_WM_USER_TIME, AtomEnum::CARDINAL, &[0]); }
        d.show(window as u32, true);
        if focus { d.activate(window as u32, false); }
    });
}

pub fn above(_window: Window, _parent: Window) {}

pub fn focus(window: Window) { on(|d| { d.show(window as u32, true); d.activate(window as u32, false); }); }

pub fn keyboard(window: Window) { on(|d| d.keyboard(window as u32)); }

pub fn unfocus(window: Window) { on(|d| d.unfocus(window as u32)); }

pub fn lift(window: Window) { on(|d| d.lift(window as u32)); }

pub fn capture(window: Window) { on(|d| d.held = window as u32); }

pub fn release() { on(|d| d.release()); }

pub fn watch_leaving(_window: Window) {}

pub fn pointer() -> (i32, i32) { on(|d| d.pointer()).flatten().unwrap_or((0, 0)) }

pub fn cursor(shape: Cursor) { on(|d| if d.panes.get(&d.over).is_some_and(|p| p.shape != shape) { d.point(d.over, shape); }); }

pub fn work() -> (i32, i32, i32, i32) { on(|d| (d.room.0 - d.whole.0, d.room.1 - d.whole.1, d.room.2 - d.whole.0, d.room.3 - d.whole.1)).unwrap_or((0, 0, 1920, 1080)) }

pub fn screen() -> (i32, i32) { on(|d| (d.whole.2 - d.whole.0, d.whole.3 - d.whole.1)).unwrap_or((1920, 1080)) }

pub fn refresh_rate() -> f64 { on(|d| d.rate).unwrap_or(60.0) }

pub fn gentle() { unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 5); } }

pub fn hush() {
    const OWN_THREAD: libc::c_long = 1;
    const IDLE: libc::c_long = 3 << 13;
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
        libc::syscall(libc::SYS_ioprio_set, OWN_THREAD, 0 as libc::c_long, IDLE);
    }
}

pub fn bell() -> Result<usize> {
    let bell = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
    if bell < 0 { return Err(fault(std::io::Error::last_os_error())); }
    BELL.store(bell as usize, Ordering::SeqCst);
    crate::grip::on_press(move || ring(bell as usize));
    Ok(bell as usize)
}

pub fn ring(bell: usize) { if bell > 0 { let one = 1u64; unsafe { libc::write(bell as i32, (&raw const one).cast(), 8); } } }

pub struct Clock { bell: i32 }

impl Clock {
    pub fn new(bell: usize) -> Result<Clock> { Ok(Clock { bell: bell as i32 }) }

    pub fn wait(&self, until: Instant) {
        let stream = on(|d| if d.gather() { None } else { Some(d.link.stream().as_raw_fd()) });
        if let Some(None) = stream { return; }
        let left = until.saturating_duration_since(Instant::now());
        let limit = libc::timespec { tv_sec: left.as_secs().min(3600) as _, tv_nsec: left.subsec_nanos() as _ };
        let watch = |fd: i32| libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        let mut all = [watch(self.bell), watch(stream.flatten().unwrap_or(-1))];
        let mut count = 0u64;
        unsafe {
            libc::ppoll(all.as_mut_ptr(), all.len() as _, &limit, std::ptr::null());
            if all[0].revents != 0 { libc::read(self.bell, (&raw mut count).cast(), 8); }
        }
    }
}

pub fn pump() -> Option<Vec<Event>> {
    let mut all = Vec::new();
    let alive = on(|d| d.hear(&mut all)).unwrap_or(true);
    if let Ok(mut posted) = POSTED.lock() { all.append(&mut posted); }
    all.extend(crate::grip::pressed().into_iter().map(|id| Event(0, WM_HOTKEY, id as usize, 0)));
    alive.then_some(all)
}

pub struct Gate(Option<File>);

impl Drop for Gate { fn drop(&mut self) { if let Some(f) = &self.0 { unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_UN); } } } }

pub fn alone() -> Option<Gate> {
    let own = unsafe { libc::getuid() };
    let place = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).filter(|p| p.is_absolute() && p.is_dir()).map_or_else(|| format!("/tmp/klaybou-{own}.lock").into(), |p| p.join("klaybou.lock"));
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(place);
    let Some(file) = file.ok().filter(|f| f.metadata().is_ok_and(|m| m.uid() == own)) else { return Some(Gate(None)) };
    let taken = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::WouldBlock;
    (!taken).then_some(Gate(Some(file)))
}

pub fn press(key: u16) {
    on(|d| {
        let Some(code) = d.layout.code_of(key) else { return };
        for kind in [KEY_PRESS_EVENT, KEY_RELEASE_EVENT] { let _ = d.link.xtest_fake_input(kind, code, CURRENT_TIME, d.root, 0, 0, 0); }
        d.flush();
    });
}

pub fn report() -> String {
    if let Err(e) = start() { return format!("RATÉ : {e}"); }
    on(|d| {
        let yes = |b: bool| if b { "oui" } else { "non" };
        let vendor = String::from_utf8_lossy(&d.link.setup().vendor).into_owned();
        let extensions: Vec<&str> = ["RANDR", "SHAPE", "XFIXES", "RENDER", "XKEYBOARD", "XTEST", "XInputExtension", "XWAYLAND"].into_iter().filter(|n| d.link.query_extension(n.as_bytes()).ok().and_then(|c| c.reply().ok()).is_some_and(|r| r.present)).collect();
        [
            format!("serveur : {vendor}, {}", extensions.join(" ")),
            format!("visuel : 0x{:x}, {} bits, transparence {}", d.visual, d.depth, yes(d.depth == 32)),
            format!("compositeur : {}, gestionnaire de fenêtres : {}, KDE : {}, Wayland : {}", yes(d.composited), yes(d.managed), yes(d.kde), yes(on_wayland())),
            format!("échelle : {}, fréquence : {:.1} Hz, plus gros envoi : {} octets, octets inversés : {}", d.scale, d.rate, d.most, yes(d.swapped)),
            format!("écran principal : {:?}, autres : {:?}, zone de travail : {:?}", d.whole, d.others, d.room),
            format!("clavier : {} touches, {} sortes, curseurs : {}", d.layout.keys.iter().filter(|k| k.width > 0).count(), d.layout.grades.len(), yes(d.cursors.is_some())),
        ].join("\n")
    }).unwrap_or_default()
}

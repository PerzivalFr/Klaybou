use crate::ui::Picture;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{CURRENT_TIME, NONE};

mod folders;

const READING: Duration = Duration::from_millis(1200);
const SENDING: Duration = Duration::from_secs(20);
const MOST_READ: usize = 16 << 20;

type Oops = Box<dyn std::error::Error>;

x11rb::atom_manager! {
    Names: NamesCookie { CLIPBOARD, TARGETS, TIMESTAMP, MULTIPLE, INCR, ATOM_PAIR, UTF8_STRING, KLAYBOU, }
}

fn home() -> Option<PathBuf> { std::env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_absolute()) }

fn base(name: &str, usual: &str) -> Option<PathBuf> { std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| home().map(|h| h.join(usual))) }

pub fn pictures() -> Option<PathBuf> {
    let home = home()?;
    let chosen = base("XDG_CONFIG_HOME", ".config").and_then(|c| std::fs::read_to_string(c.join("user-dirs.dirs")).ok()).and_then(|t| folders::pictures(&t, &home));
    Some(chosen.unwrap_or_else(|| home.join("Pictures")))
}

fn local_time() -> (i32, i32, i32, i32, i32, i32) {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut t: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut t);
        (t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec)
    }
}

fn own_folder(place: &Path) -> bool {
    let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(place);
    std::fs::symlink_metadata(place).is_ok_and(|m| m.is_dir() && m.uid() == unsafe { libc::getuid() })
}

fn throw(place: &Path, bin: &Path, named: &Path) -> Option<()> {
    let (files, info) = (bin.join("files"), bin.join("info"));
    if ![bin, &files, &info].into_iter().all(own_folder) { return None; }
    let name = place.file_name()?.to_string_lossy().into_owned();
    for i in 0..1000 {
        let called = folders::numbered(&name, i);
        let (to, ticket) = (files.join(&called), info.join(format!("{called}.trashinfo")));
        let mut slip = match std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&ticket) { Ok(f) => f, Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue, Err(_) => return None };
        if to.symlink_metadata().is_ok() { let _ = std::fs::remove_file(&ticket); continue; }
        let done = slip.write_all(folders::ticket(named.as_os_str().as_bytes(), local_time()).as_bytes()).and_then(|_| std::fs::rename(place, &to));
        if done.is_err() { let _ = std::fs::remove_file(&ticket); }
        return done.ok();
    }
    None
}

pub fn trash(place: &Path) -> bool {
    let Some(place) = place.parent().and_then(|p| p.canonicalize().ok()).zip(place.file_name()).map(|(p, n)| p.join(n)).filter(|p| folders::sober(p)) else { return false };
    let Ok(device) = place.symlink_metadata().map(|m| m.dev()) else { return false };
    if base("XDG_DATA_HOME", ".local/share").is_some_and(|d| throw(&place, &d.join("Trash"), &place).is_some()) { return true; }
    let Some(top) = place.ancestors().skip(1).take_while(|a| a.metadata().is_ok_and(|m| m.dev() == device)).last() else { return false };
    let bin = top.join(format!(".Trash-{}", unsafe { libc::getuid() }));
    throw(&place, &bin, place.strip_prefix(top).unwrap_or(&place)).is_some()
}

struct Desk { link: RustConnection, own: u32, names: Names }

impl Desk {
    fn open() -> Result<Desk, Oops> {
        let (link, number) = RustConnection::connect(None)?;
        let (own, root) = (link.generate_id()?, link.setup().roots[number].root);
        link.create_window(0, own, root, -10, -10, 1, 1, 0, WindowClass::INPUT_ONLY, x11rb::COPY_FROM_PARENT, &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE))?.check()?;
        let names = Names::new(&link)?.reply()?;
        Ok(Desk { link, own, names })
    }

    fn next(&self, until: Instant) -> Result<Option<Event>, Oops> {
        loop {
            self.link.flush()?;
            if let Some(e) = self.link.poll_for_event()? { return Ok(Some(e)); }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() { return Ok(None); }
            let mut watched = libc::pollfd { fd: self.link.stream().as_raw_fd(), events: libc::POLLIN, revents: 0 };
            unsafe { libc::poll(&mut watched, 1, left.as_millis().clamp(1, 60_000) as i32); }
        }
    }

    fn read(&self, kind: Atom) -> Result<Vec<u8>, Oops> {
        let (n, until) = (&self.names, Instant::now() + READING);
        self.link.delete_property(self.own, n.KLAYBOU)?;
        self.link.convert_selection(self.own, n.CLIPBOARD, kind, n.KLAYBOU, CURRENT_TIME)?;
        loop { match self.next(until)? { Some(Event::SelectionNotify(e)) if e.requestor == self.own => { if e.property == NONE { return Err("refus".into()); } break; } Some(_) => {} None => return Err("trop long".into()) } }
        let take = || -> Result<GetPropertyReply, Oops> { Ok(self.link.get_property(true, self.own, n.KLAYBOU, AtomEnum::ANY, 0, MOST_READ as u32 / 4)?.reply()?) };
        let first = take()?;
        if first.type_ != n.INCR { return Ok(first.value); }
        let mut all = Vec::new();
        loop {
            match self.next(until)? {
                Some(Event::PropertyNotify(e)) if e.window == self.own && e.atom == n.KLAYBOU && e.state == Property::NEW_VALUE => {
                    let part = take()?.value;
                    if part.is_empty() || all.len() > MOST_READ { return Ok(all); }
                    all.extend(part);
                }
                Some(_) => {}
                None => return Ok(all),
            }
        }
    }
}

pub fn pasted(most: usize) -> String {
    let Ok(desk) = Desk::open() else { return String::new() };
    let text = desk.read(desk.names.UTF8_STRING).map(|b| String::from_utf8_lossy(&b).into_owned()).or_else(|_| desk.read(AtomEnum::STRING.into()).map(|b| b.iter().map(|c| *c as char).collect()));
    folders::flat(&text.unwrap_or_default(), most)
}

struct Parcel { bytes: std::rc::Rc<Vec<u8>>, kind: Atom, at: usize, since: Instant }

struct Shop { desk: Desk, goods: HashMap<Atom, (Atom, std::rc::Rc<Vec<u8>>)>, since: Timestamp, part: usize, parcels: HashMap<(u32, Atom), Parcel>, open: bool }

impl Shop {
    fn new(parts: Vec<(&'static str, &'static str, Vec<u8>)>) -> Result<Shop, Oops> {
        let desk = Desk::open()?;
        let atom = |name: &str| -> Result<Atom, Oops> { Ok(desk.link.intern_atom(false, name.as_bytes())?.reply()?.atom) };
        let mut goods = HashMap::new();
        for (name, kind, bytes) in parts { goods.insert(atom(name)?, (atom(kind)?, std::rc::Rc::new(bytes))); }
        desk.link.change_property8(PropMode::APPEND, desk.own, desk.names.KLAYBOU, AtomEnum::STRING, &[])?;
        let until = Instant::now() + READING;
        let since = loop { match desk.next(until)? { Some(Event::PropertyNotify(e)) if e.window == desk.own => break e.time, Some(_) => {} None => return Err("trop long".into()) } };
        desk.link.set_selection_owner(desk.own, desk.names.CLIPBOARD, since)?;
        if desk.link.get_selection_owner(desk.names.CLIPBOARD)?.reply()?.owner != desk.own { return Err("refus".into()); }
        let part = (desk.link.maximum_request_bytes() / 2).clamp(8 << 10, 256 << 10);
        Ok(Shop { desk, goods, since, part, parcels: HashMap::new(), open: true })
    }

    fn give(&mut self, to: u32, kind: Atom, place: Atom) -> Result<bool, Oops> {
        let (link, n) = (&self.desk.link, &self.desk.names);
        if kind == n.TARGETS {
            let all: Vec<u32> = [n.TARGETS, n.TIMESTAMP, n.MULTIPLE].into_iter().chain(self.goods.keys().copied()).collect();
            link.change_property32(PropMode::REPLACE, to, place, AtomEnum::ATOM, &all)?;
            return Ok(true);
        }
        if kind == n.TIMESTAMP { link.change_property32(PropMode::REPLACE, to, place, AtomEnum::INTEGER, &[self.since])?; return Ok(true); }
        let Some((written, bytes)) = self.goods.get(&kind).cloned() else { return Ok(false) };
        if bytes.len() <= self.part { link.change_property8(PropMode::REPLACE, to, place, written, &bytes)?; return Ok(true); }
        link.change_window_attributes(to, &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE))?;
        link.change_property32(PropMode::REPLACE, to, place, n.INCR, &[bytes.len() as u32])?;
        self.parcels.insert((to, place), Parcel { bytes, kind: written, at: 0, since: Instant::now() });
        Ok(true)
    }

    fn give_many(&mut self, to: u32, place: Atom) -> Result<bool, Oops> {
        let pair = self.desk.names.ATOM_PAIR;
        let asked: Vec<u32> = self.desk.link.get_property(false, to, place, pair, 0, 256)?.reply().ok().and_then(|r| r.value32().map(|v| v.collect())).unwrap_or_default();
        let mut told = Vec::new();
        for one in asked.chunks_exact(2) { let done = one[1] != NONE && one[0] != self.desk.names.MULTIPLE && self.give(to, one[0], one[1])?; told.extend([one[0], if done { one[1] } else { NONE }]); }
        self.desk.link.change_property32(PropMode::REPLACE, to, place, pair, &told)?;
        Ok(!told.is_empty())
    }

    fn answer(&mut self, e: SelectionRequestEvent) -> Result<(), Oops> {
        let n = &self.desk.names;
        let place = if e.property == NONE { e.target } else { e.property };
        let ours = e.selection == n.CLIPBOARD && self.open;
        let done = ours && if e.target == n.MULTIPLE { e.property != NONE && self.give_many(e.requestor, place)? } else { self.give(e.requestor, e.target, place)? };
        let told = SelectionNotifyEvent { response_type: SELECTION_NOTIFY_EVENT, sequence: 0, time: e.time, requestor: e.requestor, selection: e.selection, target: e.target, property: if done { place } else { NONE } };
        self.desk.link.send_event(false, e.requestor, EventMask::NO_EVENT, told)?;
        Ok(())
    }

    fn follow(&mut self, e: PropertyNotifyEvent) -> Result<(), Oops> {
        if e.state != Property::DELETE { return Ok(()); }
        let Some(p) = self.parcels.get_mut(&(e.window, e.atom)) else { return Ok(()) };
        let end = (p.at + self.part).min(p.bytes.len());
        self.desk.link.change_property8(PropMode::REPLACE, e.window, e.atom, p.kind, &p.bytes[p.at..end])?;
        let last = p.at == end;
        (p.at, p.since) = (end, Instant::now());
        if last { self.parcels.remove(&(e.window, e.atom)); }
        Ok(())
    }

    fn serve(mut self) -> Result<(), Oops> {
        while self.open || !self.parcels.is_empty() {
            let wait = if self.parcels.is_empty() { Duration::from_secs(3600) } else { Duration::from_secs(1) };
            match self.desk.next(Instant::now() + wait)? {
                Some(Event::SelectionRequest(e)) => self.answer(e)?,
                Some(Event::PropertyNotify(e)) => self.follow(e)?,
                Some(Event::SelectionClear(e)) if e.selection == self.desk.names.CLIPBOARD => self.open = false,
                _ => {}
            }
            self.parcels.retain(|_, p| p.since.elapsed() < SENDING);
        }
        Ok(())
    }
}

fn offer(parts: Vec<(&'static str, &'static str, Vec<u8>)>) -> bool {
    let (tell, told) = channel();
    let work = move |tell: Sender<bool>| match Shop::new(parts) { Ok(shop) => { let _ = tell.send(true); let _ = shop.serve(); } Err(_) => { let _ = tell.send(false); } };
    std::thread::Builder::new().name("presse-papiers".into()).spawn(move || work(tell)).is_ok() && told.recv_timeout(2 * READING).unwrap_or(false)
}

pub fn copy_text(text: &str) -> bool {
    let latin: Vec<u8> = text.chars().map(|c| u8::try_from(c as u32).unwrap_or(b'?')).collect();
    let whole = || text.as_bytes().to_vec();
    offer(vec![("UTF8_STRING", "UTF8_STRING", whole()), ("text/plain;charset=utf-8", "text/plain;charset=utf-8", whole()), ("text/plain", "text/plain", whole()), ("STRING", "STRING", latin)])
}

pub fn copy_picture(_picture: &Picture, png: Vec<u8>) -> bool { offer(vec![("image/png", "image/png", png)]) }

pub fn copy_file(file: &Path) -> bool {
    let Ok(file) = file.canonicalize() else { return false };
    let address = format!("file://{}", folders::escaped(OsStr::as_bytes(file.as_os_str())));
    offer(vec![("text/uri-list", "text/uri-list", format!("{address}\r\n").into_bytes()), ("x-special/gnome-copied-files", "x-special/gnome-copied-files", format!("copy\n{address}").into_bytes())])
}

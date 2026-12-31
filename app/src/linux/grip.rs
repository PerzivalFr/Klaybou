use crate::keys::{read, NAMES};
use crate::say::Say;
use crate::settings::Settings;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

mod kde;

use kde::{Kde, Wish};

const SERVED: [(&str, &str); 4] = [("list", "Ouvrir ou replier la liste"), ("yes", "Autoriser ou valider"), ("no", "Refuser ou passer"), ("close", "Plus tard, ou fermer la carte")];
const NAMED: [(u32, &str); 18] = [(8, "Backspace"), (9, "Tab"), (13, "Enter"), (20, "Caps Lock"), (32, "Space"), (33, "Page Up"), (34, "Page Down"), (35, "End"), (36, "Home"), (37, "Left"), (38, "Up"), (39, "Right"), (40, "Down"), (44, "Print Screen"), (45, "Insert"), (46, "Delete"), (144, "Num Lock"), (145, "Scroll Lock")];

type Wake = Box<dyn Fn() + Send>;

static HELD: AtomicU32 = AtomicU32::new(0);
static PRESSED: Mutex<Vec<i32>> = Mutex::new(Vec::new());
static WAKE: Mutex<Option<Wake>> = Mutex::new(None);
static ORDERS: Mutex<Option<Sender<Order>>> = Mutex::new(None);
static ENDED: AtomicI32 = AtomicI32::new(-1);

enum Order { Bind(Vec<Wish>, Sender<()>), Free(Sender<()>) }

#[derive(Default)]
struct Shared { taken: Mutex<HashSet<String>>, broken: AtomicBool }

fn lock<T>(it: &Mutex<T>) -> MutexGuard<'_, T> { it.lock().unwrap_or_else(|e| e.into_inner()) }

pub fn key_name(key: u32) -> Option<String> { match key { 48..=57 | 65..=90 => char::from_u32(key).map(String::from), _ => NAMED.iter().find(|n| n.0 == key).map(|n| n.1.into()) } }

pub fn note_held(modifiers: u32) { HELD.store(modifiers & 15, Ordering::Relaxed); }

pub fn held_now() -> u32 { HELD.load(Ordering::Relaxed) }

pub fn pressed() -> Vec<i32> { std::mem::take(&mut *lock(&PRESSED)) }

pub fn on_press(wake: impl Fn() + Send + 'static) { *lock(&WAKE) = Some(Box::new(wake)); }

pub fn copy(text: &str) { crate::clip::copy_text(text); }

fn heard(name: &str) {
    let Some(i) = NAMES.iter().position(|n| *n == name) else { return };
    lock(&PRESSED).push(i as i32 + 1);
    if let Some(wake) = &*lock(&WAKE) { wake(); }
}

fn works() -> bool { !crate::win::tested() && std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("KDE")) }

fn serve(orders: Receiver<Order>, shared: Arc<Shared>) {
    let mut kde: Option<Kde> = None;
    let mut last = Vec::new();
    for order in orders {
        match order {
            Order::Bind(wishes, done) => {
                let kept = kde.take().map_or_else(|| Kde::reach(&wishes, heard), Ok);
                match kept.and_then(|k| match k.apply(&wishes) { Ok(taken) => Ok((k, taken)), Err(e) => { k.close(); Err(e) } }) {
                    Ok((k, taken)) => { *lock(&shared.taken) = taken; kde = Some(k); }
                    Err(e) => { crate::log::log(&format!("shortcuts refused by KDE: {e}")); shared.broken.store(true, Ordering::Release); }
                }
                last = wishes;
                let _ = done.send(());
            }
            Order::Free(done) => { if let Some(k) = kde.take() { k.free(&last); } let _ = done.send(()); }
        }
    }
}

fn free() {
    let Some(orders) = lock(&ORDERS).take() else { return };
    let (done, freed) = channel();
    if orders.send(Order::Free(done)).is_ok() { let _ = freed.recv_timeout(Duration::from_secs(1)); }
}

extern "C" fn stopped(_signal: libc::c_int) {
    let door = ENDED.load(Ordering::Relaxed);
    if door >= 0 { unsafe { libc::write(door, [1u8].as_ptr().cast(), 1); } }
}

fn free_when_stopped() {
    let mut ends = [0; 2];
    unsafe {
        let mut now: libc::sigaction = std::mem::zeroed();
        if libc::sigaction(libc::SIGTERM, std::ptr::null(), &mut now) != 0 || now.sa_sigaction != libc::SIG_DFL { return; }
        if libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) != 0 { return; }
        ENDED.store(ends[1], Ordering::Relaxed);
        now.sa_sigaction = stopped as extern "C" fn(libc::c_int) as usize;
        now.sa_flags = libc::SA_RESTART;
        libc::sigaction(libc::SIGTERM, &now, std::ptr::null_mut());
    }
    std::thread::spawn(move || {
        let mut told = [0u8];
        while unsafe { libc::read(ends[0], told.as_mut_ptr().cast(), 1) } != 1 {}
        free();
        crate::desk::leave(0)
    });
}

pub struct Keys { works: bool, shared: Arc<Shared>, paused: bool, needed: String, known: Option<Vec<Wish>>, unfit: HashSet<String>, pressed: HashMap<String, Instant> }

impl Keys {
    pub fn new(_window: crate::gfx::Window) -> Keys { Keys { works: works(), shared: Arc::default(), paused: false, needed: "list talk".into(), known: None, unfit: HashSet::new(), pressed: HashMap::new() } }

    pub fn is_taken(&self, name: &str) -> bool { self.unfit.contains(name) || lock(&self.shared.taken).contains(name) }

    pub fn pause(&mut self, on: bool, s: &Settings) { if self.paused != on { self.paused = on; self.ask(s); } }

    pub fn need(&mut self, names: &str, _digits: usize, s: &Settings) {
        if self.needed == names { return; }
        self.needed = names.into();
        self.ask(s);
    }

    pub fn renew(&mut self, s: &Settings) { if let Some(done) = self.ask(s) { let _ = done.recv_timeout(Duration::from_millis(300)); } }

    pub fn hot(&mut self, id: i32) -> Option<String> {
        let name = NAMES.get(usize::try_from(id).ok()?.checked_sub(1)?)?.to_string();
        if self.pressed.get(&name).is_some_and(|p| p.elapsed().as_millis() < 150) { return None; }
        self.pressed.insert(name.clone(), Instant::now());
        Some(name)
    }

    pub fn raw(&mut self, _key: u32, _down: bool) -> Option<String> { None }

    fn wishes(&self, s: &Settings) -> Vec<Wish> {
        let say = Say::new(&s.language);
        SERVED.iter().map(|(name, label)| {
            let code = read(s.raw(&format!("key-{name}"))).filter(|_| !self.paused).and_then(|(held, key)| kde::code(held, key)).unwrap_or(0);
            Wish { name: name.to_string(), label: say.it(label).into(), code, used: self.needed.split(' ').any(|n| n == *name) }
        }).collect()
    }

    fn ask(&mut self, s: &Settings) -> Option<Receiver<()>> {
        if !self.works { return None; }
        self.unfit = SERVED.iter().filter(|k| read(s.raw(&format!("key-{}", k.0))).is_some_and(|(held, key)| kde::code(held, key).is_none())).map(|k| k.0.to_string()).collect();
        let wishes = self.wishes(s);
        if self.shared.broken.swap(false, Ordering::AcqRel) { self.known = None; }
        if self.known.as_ref() == Some(&wishes) || self.known.is_none() && wishes.iter().all(|w| w.code == 0) { return None; }
        let mut orders = lock(&ORDERS);
        if orders.is_none() {
            let (send, receive) = channel();
            let shared = self.shared.clone();
            std::thread::spawn(move || serve(receive, shared));
            free_when_stopped();
            *orders = Some(send);
        }
        let (done, bound) = channel();
        orders.as_ref()?.send(Order::Bind(wishes.clone(), done)).ok()?;
        self.known = Some(wishes);
        Some(bound)
    }
}

impl Drop for Keys { fn drop(&mut self) { if self.works { free(); } } }

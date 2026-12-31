use block2::RcBlock;
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::AnyObject;
use objc2::{sel, ClassType, MainThreadMarker};
use objc2_app_kit::*;
use objc2_core_foundation::{kCFRunLoopCommonModes, CFRetained, CFRunLoop, CFRunLoopSource, CFRunLoopSourceContext};
use objc2_core_graphics::{CGEvent, CGEventTapLocation};
use objc2_foundation::{ns_string, NSActivityOptions, NSArray, NSDate, NSDefaultRunLoopMode, NSDictionary, NSNumber, NSPoint, NSProcessInfo, NSUserDefaults};
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::fmt::Write;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub mod codes;
mod measure;
mod pane;

use crate::fault::Fault;
pub use crate::gfx::{Result, Window};
use measure::{pack, Box4, Sight};
use pane::Pane;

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
const WM_MOUSELEAVE: u32 = 0x02A3;
pub const WM_HOTKEY: u32 = 0x0312;

pub struct Event(pub Window, pub u32, pub usize, pub isize);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Overlay, Ghost, Dialog }

#[derive(Clone, Copy, PartialEq)]
pub enum Cursor { Arrow, Hand, Across, Down, Falling, Rising }

pub trait Quiet { fn quiet(&mut self) -> &mut Self; fn humble(&mut self) -> &mut Self; }

impl Quiet for Command {
    fn quiet(&mut self) -> &mut Command { self }
    fn humble(&mut self) -> &mut Command { unsafe { self.pre_exec(|| { libc::setpriority(libc::PRIO_PROCESS, 0, 10); Ok(()) }) } }
}

const WAKE: NSEventSubtype = NSEventSubtype(0x4B4C);
const UNSEEN: Sight = Sight { scale: 1.0, wide: 1920.0, tall: 1080.0, area: Box4 { x: 0.0, y: 0.0, w: 1920.0, h: 1055.0 } };

static RUNG: AtomicBool = AtomicBool::new(false);

thread_local! {
    static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
    static HELD: RefCell<Vec<Retained<NSEvent>>> = const { RefCell::new(Vec::new()) };
    static PANES: RefCell<Vec<Rc<Pane>>> = const { RefCell::new(Vec::new()) };
    static SIGHT: Cell<Sight> = const { Cell::new(UNSEEN) };
    static LOOKED: Cell<Option<Instant>> = const { Cell::new(None) };
    static LAST: Cell<Window> = const { Cell::new(0) };
    static OVER: Cell<Window> = const { Cell::new(0) };
    static PRESSED: Cell<Window> = const { Cell::new(0) };
    static CAPTURED: Cell<Window> = const { Cell::new(0) };
    static POINT: Cell<(i32, i32)> = const { Cell::new((i32::MIN, i32::MIN)) };
    static REST: Cell<f64> = const { Cell::new(0.0) };
    static FRESH: Cell<Option<(Window, Instant)>> = const { Cell::new(None) };
    static BEFORE: RefCell<Option<Retained<NSRunningApplication>>> = const { RefCell::new(None) };
}

pub fn tell(event: Event) { EVENTS.with(|e| e.borrow_mut().push(event)); }

fn calm<T>(work: impl FnOnce(MainThreadMarker) -> T) -> Option<T> { let mtm = MainThreadMarker::new()?; Some(autoreleasepool(|_| work(mtm))) }

fn panes() -> Vec<Rc<Pane>> { PANES.with(|p| p.borrow().clone()) }

fn pane(id: Window) -> Option<Rc<Pane>> { PANES.with(|p| p.borrow().iter().find(|p| p.id == id).cloned()) }

fn with(id: Window, work: impl FnOnce(&Pane, MainThreadMarker)) { calm(|mtm| if let Some(p) = pane(id) { work(&p, mtm); }); }

fn see(mtm: MainThreadMarker) -> Option<Sight> {
    let first = NSScreen::screens(mtm).firstObject()?;
    let (all, free) = (first.frame(), first.visibleFrame());
    let scale = if LOOKED.get().is_some() { SIGHT.get().scale } else { first.backingScaleFactor().max(1.0) };
    Some(Sight { scale, wide: all.size.width, tall: all.size.height, area: Box4 { x: free.origin.x, y: free.origin.y, w: free.size.width, h: free.size.height } })
}

fn look_around(mtm: MainThreadMarker) {
    if LOOKED.get().is_some_and(|l| l.elapsed() < Duration::from_millis(200)) { return; }
    let Some(now) = see(mtm) else { return };
    let first = LOOKED.replace(Some(Instant::now())).is_none();
    let before = SIGHT.replace(now);
    if first || before == now { return; }
    for p in panes() { p.settle(&now); }
    tell(Event(0, if (before.wide, before.tall) != (now.wide, now.tall) { WM_DISPLAYCHANGE } else { WM_SETTINGCHANGE }, 0, 0));
}

pub fn blit(window: Window, pixels: &[u8], size: (i32, i32), at: (i32, i32), alpha: u8, _dirty: Option<(i32, i32, i32, i32)>) { with(window, |p, _| p.draw(pixels, size, at, alpha, &SIGHT.get())); }

pub fn harden() {}

pub fn leave(code: u32) -> ! { unsafe { libc::_exit(code as i32) } }

pub fn start() -> Result<()> {
    calm(|mtm| {
        let off = NSNumber::new_bool(false);
        let off: &AnyObject = &off;
        unsafe { NSUserDefaults::standardUserDefaults().registerDefaults(&NSDictionary::from_slices(&[ns_string!("ApplePressAndHoldEnabled")], &[off])); }
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        app.finishLaunching();
        look_around(mtm);
        std::mem::forget(NSProcessInfo::processInfo().beginActivityWithOptions_reason(NSActivityOptions::UserInitiatedAllowingIdleSystemSleep, ns_string!("Klaybou")));
        let moves = NSEventMask::MouseMoved | NSEventMask::LeftMouseDragged | NSEventMask::RightMouseDragged | NSEventMask::OtherMouseDragged;
        let heard = RcBlock::new(|_: NonNull<NSEvent>| { follow(pointer(), None); if EVENTS.with(|e| !e.borrow().is_empty()) { wake(); } });
        std::mem::forget(NSEvent::addGlobalMonitorForEventsMatchingMask_handler(moves, &heard));
    }).ok_or_else(|| Fault("AppKit needs the main thread".into()))
}

pub fn scale() -> f32 { SIGHT.get().scale as f32 }

pub fn create(kind: Kind, title: &str, size: (i32, i32), at: (i32, i32)) -> Result<Window> {
    calm(|mtm| {
        let id = LAST.get() + 1;
        LAST.set(id);
        let made = Rc::new(Pane::new(mtm, id, kind, title, size, at, &SIGHT.get()));
        PANES.with(|p| p.borrow_mut().push(made));
        id
    }).ok_or_else(|| Fault("a window needs the main thread".into()))
}

fn step_aside(mtm: MainThreadMarker) {
    if !NSApplication::sharedApplication(mtm).isActive() || panes().iter().any(|p| p.kind == Kind::Dialog && p.shown.get()) { return; }
    if let Some(app) = BEFORE.take().filter(|a| !a.isTerminated()) { app.activateFromApplication_options(&NSRunningApplication::currentApplication(), NSApplicationActivationOptions::empty()); }
}

pub fn destroy(window: Window) {
    calm(|mtm| {
        let gone = PANES.with(|p| { let mut p = p.borrow_mut(); p.iter().position(|p| p.id == window).map(|i| p.remove(i)) });
        for held in [&OVER, &PRESSED, &CAPTURED] { if held.get() == window { held.set(0); } }
        if let Some(p) = gone { p.window.close(); if p.kind == Kind::Dialog && p.shown.get() { step_aside(mtm); } }
    });
}

pub fn show(window: Window, on: bool) { with(window, |p, _| if p.shown.replace(on) != on { if on { p.raise(); } else { p.window.orderOut(None); } }); }

#[allow(deprecated)]
pub fn present(window: Window, focus: bool) {
    with(window, |p, mtm| {
        p.shown.set(true);
        if focus {
            let front = NSWorkspace::sharedWorkspace().frontmostApplication().filter(|a| *a != NSRunningApplication::currentApplication());
            if front.is_some() { BEFORE.replace(front); }
            NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
            p.window.makeKeyAndOrderFront(None);
            FRESH.set(Some((window, Instant::now())));
        }
        p.raise();
    });
}

fn keep_in_front() {
    let Some((window, since)) = FRESH.get() else { return };
    if since.elapsed() > Duration::from_millis(800) { FRESH.set(None); }
    if PRESSED.get() != 0 { return; }
    if let Some(p) = pane(window).filter(|p| p.shown.get() && !p.window.isKeyWindow()) { p.window.makeKeyAndOrderFront(None); p.raise(); }
}

pub fn focus(window: Window) { present(window, true); }

pub fn keyboard(window: Window) { with(window, |p, _| p.listen(true)); }

#[allow(dead_code)]
pub fn let_focus(window: Window, allowed: bool) { with(window, |p, _| p.listen(allowed)); }

pub fn lift(window: Window) {
    with(window, |p, _| p.raise());
    PANES.with(|p| { let mut p = p.borrow_mut(); if let Some(i) = p.iter().position(|p| p.id == window) { let top = p.remove(i); p.push(top); } });
}

pub fn capture(window: Window) { CAPTURED.set(window); }

pub fn release() { CAPTURED.set(0); }

pub fn watch_leaving(_window: Window) {}

pub fn pointer() -> (i32, i32) { let at = NSEvent::mouseLocation(); SIGHT.get().from_bottom(at.x, at.y) }

#[allow(deprecated)]
pub fn cursor(shape: Cursor) {
    calm(|_| {
        let corner = |position| if NSCursor::class().class_method(sel!(frameResizeCursorFromPosition:inDirections:)).is_some() { NSCursor::frameResizeCursorFromPosition_inDirections(position, NSCursorFrameResizeDirections::All) } else { NSCursor::crosshairCursor() };
        match shape {
            Cursor::Arrow => NSCursor::arrowCursor(),
            Cursor::Hand => NSCursor::pointingHandCursor(),
            Cursor::Across => NSCursor::resizeLeftRightCursor(),
            Cursor::Down => NSCursor::resizeUpDownCursor(),
            Cursor::Falling => corner(NSCursorFrameResizePosition::TopLeft),
            Cursor::Rising => corner(NSCursorFrameResizePosition::TopRight),
        }.set();
    });
}

pub fn work() -> (i32, i32, i32, i32) { SIGHT.get().work() }

pub fn screen() -> (i32, i32) { SIGHT.get().screen() }

pub fn refresh_rate() -> f64 { calm(|mtm| NSScreen::screens(mtm).firstObject().map(|s| s.maximumFramesPerSecond() as f64)).flatten().unwrap_or(60.0).clamp(60.0, 142.0) }

pub fn gentle() { unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_UTILITY, 0); } }

pub fn hush() { unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_BACKGROUND, 0); } }

fn wake() {
    calm(|mtm| {
        let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(NSEventType::ApplicationDefined, NSPoint::ZERO, NSEventModifierFlags::empty(), 0.0, 0, None, WAKE.0, 0, 0);
        if let Some(event) = event { NSApplication::sharedApplication(mtm).postEvent_atStart(&event, false); }
    });
}

unsafe extern "C-unwind" fn rung(_: *mut c_void) { wake(); }

pub fn bell() -> Result<usize> {
    let mut context = CFRunLoopSourceContext { version: 0, info: std::ptr::null_mut(), retain: None, release: None, copyDescription: None, equal: None, hash: None, schedule: None, cancel: None, perform: Some(rung) };
    let source = unsafe { CFRunLoopSource::new(None, 0, &mut context) };
    let (Some(source), Some(main)) = (source, CFRunLoop::main()) else { return Err(Fault("no run loop".into())) };
    main.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
    Ok(CFRetained::into_raw(source).as_ptr() as usize)
}

pub fn ring(bell: usize) {
    RUNG.store(true, Ordering::SeqCst);
    let (Some(source), Some(main)) = (NonNull::new(bell as *mut CFRunLoopSource), CFRunLoop::main()) else { return };
    unsafe { source.as_ref() }.signal();
    main.wake_up();
}

pub struct Clock;

impl Clock {
    pub fn new(_bell: usize) -> Result<Clock> { Ok(Clock) }

    pub fn wait(&self, until: Instant) {
        if RUNG.swap(false, Ordering::SeqCst) || EVENTS.with(|e| !e.borrow().is_empty()) { return; }
        calm(|mtm| {
            let date = NSDate::dateWithTimeIntervalSinceNow(until.saturating_duration_since(Instant::now()).as_secs_f64());
            if let Some(event) = next(&NSApplication::sharedApplication(mtm), &date) { HELD.with(|h| h.borrow_mut().push(event)); }
        });
        RUNG.store(false, Ordering::SeqCst);
    }
}

fn next(app: &NSApplication, until: &NSDate) -> Option<Retained<NSEvent>> { app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(until), unsafe { NSDefaultRunLoopMode }, true) }

pub fn pump() -> Option<Vec<Event>> {
    calm(|mtm| {
        let app = NSApplication::sharedApplication(mtm);
        look_around(mtm);
        for event in HELD.take() { heed(&app, &event); }
        while let Some(event) = next(&app, &NSDate::distantPast()) { heed(&app, &event); }
        if PRESSED.get() != 0 && NSEvent::pressedMouseButtons() & 1 == 0 { let_go(pointer()); }
        keep_in_front();
        if PRESSED.get() == 0 { let at = pointer(); follow(at, pane(OVER.get()).filter(|p| p.kind == Kind::Dialog && p.has(at)).map(|p| p.id)); }
    });
    Some(EVENTS.take())
}

fn source(event: &NSEvent) -> Option<Rc<Pane>> { let number = event.windowNumber(); panes().into_iter().find(|p| number > 0 && p.window.windowNumber() == number) }

fn place(event: &NSEvent) -> (i32, i32) { event.CGEvent().map(|e| { let at = CGEvent::location(Some(&e)); SIGHT.get().from_top(at.x, at.y) }).unwrap_or_else(pointer) }

fn held(event: &NSEvent) -> u32 { flags(event.modifierFlags()) }

pub fn flags(all: NSEventModifierFlags) -> u32 {
    let on = |flag, bit| if all.contains(flag) { bit } else { 0 };
    on(NSEventModifierFlags::Option, codes::ALT) | on(NSEventModifierFlags::Control, codes::CTRL) | on(NSEventModifierFlags::Shift, codes::SHIFT) | on(NSEventModifierFlags::Command, codes::COMMAND)
}

fn touch(p: &Pane, message: u32, at: (i32, i32)) { let from = p.at.get(); tell(Event(p.id, message, 0, pack((at.0 - from.0, at.1 - from.1)))); }

fn follow(at: (i32, i32), dialog: Option<Window>) {
    let mut under = None;
    for p in panes().iter().rev().filter(|p| p.kind == Kind::Overlay) {
        let solid = p.solid(at);
        if PRESSED.get() != p.id { p.deafen(!solid); }
        if solid && under.is_none() { under = Some(p.id); }
    }
    let under = under.or(dialog).unwrap_or(0);
    let (before, moved) = (OVER.replace(under), POINT.replace(at) != at);
    if before != under { if let Some(p) = pane(before) { tell(Event(before, WM_MOUSELEAVE, 0, 0)); if p.kind == Kind::Dialog { cursor(Cursor::Arrow); } } }
    if before != under || moved { if let Some(p) = pane(under) { touch(&p, WM_MOUSEMOVE, at); } }
}

fn let_go(at: (i32, i32)) {
    let (pressed, captured) = (PRESSED.replace(0), CAPTURED.replace(0));
    if pressed == 0 { return; }
    if let Some(p) = pane(captured).or_else(|| pane(pressed)) { touch(&p, WM_LBUTTONUP, at); }
}

fn heed(app: &NSApplication, event: &NSEvent) {
    let kind = event.r#type();
    match kind {
        NSEventType::KeyUp => return,
        NSEventType::KeyDown => { if let Some(p) = source(event).or_else(|| panes().into_iter().find(|p| p.window.isKeyWindow())) { typed(&p, event); } return; }
        NSEventType::ApplicationDefined if event.subtype() == WAKE => return,
        NSEventType::LeftMouseDown => if let Some(p) = source(event) {
            let at = place(event);
            if p.kind == Kind::Overlay && !p.solid(at) { follow(at, None); }
            else if held(event) & codes::CTRL > 0 { touch(&p, WM_RBUTTONUP, at); }
            else { PRESSED.set(p.id); touch(&p, WM_LBUTTONDOWN, at); }
        },
        NSEventType::LeftMouseDragged if PRESSED.get() != 0 => match pane(CAPTURED.get()) {
            Some(p) => { let at = place(event); if POINT.replace(at) != at { touch(&p, WM_MOUSEMOVE, at); } }
            None => follow(place(event), source(event).filter(|p| p.kind == Kind::Dialog && p.has(place(event))).map(|p| p.id)),
        },
        NSEventType::LeftMouseUp => let_go(place(event)),
        NSEventType::RightMouseUp => if let Some(p) = source(event) { touch(&p, WM_RBUTTONUP, place(event)); },
        NSEventType::MouseMoved | NSEventType::MouseEntered | NSEventType::MouseExited => { let at = if kind == NSEventType::MouseMoved { place(event) } else { pointer() }; follow(at, source(event).filter(|p| p.kind == Kind::Dialog && p.has(at)).map(|p| p.id)); }
        NSEventType::ScrollWheel => if let Some(p) = source(event) {
            let (units, rest) = measure::wheel(event.scrollingDeltaY(), event.hasPreciseScrollingDeltas(), if p.kind == Kind::Dialog { 60.0 } else { 50.0 }, REST.get());
            REST.set(rest);
            if units != 0 { tell(Event(p.id, WM_MOUSEWHEEL, (units as u16 as usize) << 16, pack(place(event)))); }
        },
        _ => {}
    }
    app.sendEvent(event);
}

fn typed(p: &Pane, event: &NSEvent) {
    let held = held(event);
    let press = codes::press(event.keyCode(), event.charactersIgnoringModifiers().and_then(|c| c.to_string().chars().next()), held);
    if !p.sheet.composing() {
        if p.kind == Kind::Dialog && held & codes::COMMAND > 0 && matches!(press.key, 0x51 | 0x57) { tell(Event(p.id, WM_CLOSE, 0, 0)); return; }
        tell(Event(p.id, WM_KEYDOWN, press.key as usize | (press.held as usize) << 16, 0));
        if let Some(code) = press.control { tell(Event(p.id, WM_CHAR, code as usize, 0)); }
        if !press.text { return; }
    }
    p.sheet.interpretKeyEvents(&NSArray::from_slice(&[event]));
}

pub struct Gate { _lock: Option<std::fs::File> }

pub fn alone() -> Option<Gate> {
    let folder = crate::settings::folder();
    let _ = std::fs::create_dir_all(&folder);
    let Ok(file) = std::fs::File::options().create(true).truncate(false).write(true).open(folder.join("klaybou.lock")) else { return Some(Gate { _lock: None }) };
    match file.try_lock() { Err(std::fs::TryLockError::WouldBlock) => None, _ => Some(Gate { _lock: Some(file) }) }
}

pub fn press(key: u16) {
    calm(|mtm| {
        let Some(code) = codes::mac_code(key as u32) else { return };
        let own = panes().iter().any(|p| p.window.isKeyWindow());
        for down in [true, false] {
            let Some(event) = CGEvent::new_keyboard_event(None, code, down) else { return };
            if !own { CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event)); }
            else if let Some(event) = NSEvent::eventWithCGEvent(&event) { NSApplication::sharedApplication(mtm).postEvent_atStart(&event, false); }
        }
    });
}

#[allow(dead_code)]
pub fn report() -> String {
    calm(|mtm| {
        let mut text = String::new();
        for (i, s) in NSScreen::screens(mtm).iter().enumerate() {
            let (all, free) = (s.frame(), s.visibleFrame());
            let _ = writeln!(text, "screen {i} \"{}\" at {},{} size {}x{} free {},{} {}x{} scale {} rate {}", s.localizedName(), all.origin.x, all.origin.y, all.size.width, all.size.height, free.origin.x, free.origin.y, free.size.width, free.size.height, s.backingScaleFactor(), s.maximumFramesPerSecond());
        }
        let app = NSApplication::sharedApplication(mtm);
        let _ = writeln!(text, "scale {} screen {:?} work {:?} rate {} pointer {:?}", scale(), screen(), work(), refresh_rate(), pointer());
        let _ = writeln!(text, "policy {} active {} over {} pressed {} captured {}", app.activationPolicy().0, app.isActive(), OVER.get(), PRESSED.get(), CAPTURED.get());
        for p in panes() {
            let (w, f) = (&p.window, p.window.frame());
            let _ = writeln!(text, "window {} {:?} \"{}\" number {} level {} spaces {:#x} at {:?} size {:?} frame {},{} {}x{} shown {} visible {} seen {} here {} key {} deaf {} alpha {}", p.id, p.kind, w.title(), w.windowNumber(), w.level(), w.collectionBehavior().0, p.at.get(), p.size.get(), f.origin.x, f.origin.y, f.size.width, f.size.height, p.shown.get(), w.isVisible(), w.occlusionState().contains(NSWindowOcclusionState::Visible), w.isOnActiveSpace(), w.isKeyWindow(), w.ignoresMouseEvents(), p.solid(pointer()));
        }
        text
    }).unwrap_or_else(|| "not on the main thread".into())
}

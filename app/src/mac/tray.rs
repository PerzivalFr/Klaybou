use crate::desk::{tell, Event, WM_RBUTTONUP};
use crate::gfx::Window;
use crate::say::Say;
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSEventMask, NSImage, NSMenu, NSMenuItem, NSSquareStatusItemLength, NSStatusBar, NSStatusItem};
use objc2_foundation::{NSData, NSDate, NSDefaultRunLoopMode, NSPoint, NSRunLoop, NSSize, NSString};
use std::cell::Cell;

pub const CALLED: u32 = 0x8001;

static ICON: &[u8] = include_bytes!("../../../art/icon/klaybou.png");

struct Choice { window: Window, chosen: Cell<usize> }

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KlaybouCaller"]
    #[ivars = Choice]
    struct Caller;

    impl Caller {
        #[unsafe(method(called:))]
        fn called(&self, _sender: Option<&AnyObject>) { tell(Event(self.ivars().window, CALLED, 0, WM_RBUTTONUP as isize)); }

        #[unsafe(method(chose:))]
        fn chose(&self, item: &NSMenuItem) { self.ivars().chosen.set(item.tag().max(0) as usize); }
    }

    unsafe impl NSObjectProtocol for Caller {}
);

struct Held { item: Retained<NSStatusItem>, caller: Retained<Caller> }

pub struct Tray { held: Option<Held>, pub reborn: u32 }

fn hang(window: Window, mtm: MainThreadMarker) -> Held {
    let caller = Caller::alloc(mtm).set_ivars(Choice { window, chosen: Cell::new(0) });
    let caller: Retained<Caller> = unsafe { msg_send![super(caller), init] };
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
    if let Some(button) = item.button(mtm) {
        let icon = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(ICON));
        if let Some(icon) = &icon { icon.setSize(NSSize { width: 18.0, height: 18.0 }); }
        button.setImage(icon.as_deref());
        let target: &AnyObject = &caller;
        unsafe { button.setTarget(Some(target)); button.setAction(Some(sel!(called:))); }
        button.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
    }
    Held { item, caller }
}

impl Tray {
    pub fn new(window: Window, name: &str) -> Tray {
        let mut tray = Tray { held: MainThreadMarker::new().map(|mtm| autoreleasepool(|_| hang(window, mtm))), reborn: 0 };
        tray.rename(name);
        tray
    }

    pub fn show(&self) { if let Some(h) = &self.held { h.item.setVisible(true); } }

    pub fn rename(&mut self, name: &str) {
        let (Some(h), Some(mtm)) = (&self.held, MainThreadMarker::new()) else { return };
        autoreleasepool(|_| if let Some(button) = h.item.button(mtm) { button.setToolTip(Some(&NSString::from_str(name))); });
    }

    pub fn menu(&self, say: &Say, quiet: bool) -> usize {
        let items = ["Paramètres", "Voir mes tokens", "Que lui demander ?", "Lancer la démo", if quiet { "Réactiver les alertes" } else { "Couper les alertes" }, "", "Désinstaller…", "Quitter"];
        let (Some(h), Some(mtm)) = (&self.held, MainThreadMarker::new()) else { return 0 };
        autoreleasepool(|_| {
            let Some(button) = h.item.button(mtm) else { return 0 };
            let menu = NSMenu::new(mtm);
            menu.setAutoenablesItems(false);
            let target: &AnyObject = &h.caller;
            for (i, item) in items.iter().enumerate() {
                if item.is_empty() { menu.addItem(&NSMenuItem::separatorItem(mtm)); continue; }
                let line = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(say.it(item)), Some(sel!(chose:)), &NSString::new()) };
                unsafe { line.setTarget(Some(target)); }
                line.setTag(i as isize + 1);
                menu.addItem(&line);
            }
            let chosen = &h.caller.ivars().chosen;
            chosen.set(0);
            button.highlight(true);
            let picked = menu.popUpMenuPositioningItem_atLocation_inView(None, NSPoint { x: 0.0, y: button.bounds().size.height + 5.0 }, Some(&button));
            button.highlight(false);
            if picked && chosen.get() == 0 { NSRunLoop::currentRunLoop().runMode_beforeDate(unsafe { NSDefaultRunLoopMode }, &NSDate::dateWithTimeIntervalSinceNow(0.05)); }
            chosen.get()
        })
    }
}

impl Drop for Tray { fn drop(&mut self) { if let (Some(h), Some(_)) = (&self.held, MainThreadMarker::new()) { autoreleasepool(|_| NSStatusBar::systemStatusBar().removeStatusItem(&h.item)); } } }

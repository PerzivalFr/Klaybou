use super::measure::{self, Box4, Sight};
use super::{tell, Event, Kind, Window, WM_CHAR};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, Sel};
use objc2::{define_class, msg_send, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_core_foundation::{CFData, CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{kCGColorSpaceSRGB, CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo, CGImageByteOrderInfo};
use objc2_foundation::{NSArray, NSAttributedString, NSAttributedStringKey, NSNotFound, NSPoint, NSRange, NSRangePointer, NSRect, NSString, NSUInteger};
use objc2_quartz_core::{CALayer, CATransaction};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub struct Rights { keys: Rc<Cell<bool>>, main: bool }

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "KlaybouPanel"]
    #[ivars = Rights]
    struct Panel;

    impl Panel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool { self.ivars().keys.get() }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool { self.ivars().main }

        #[unsafe(method(constrainFrameRect:toScreen:))]
        fn constrain(&self, frame: NSRect, _screen: Option<&NSScreen>) -> NSRect { frame }
    }

    unsafe impl NSObjectProtocol for Panel {}
);

#[derive(Default)]
pub struct Writing { window: Window, marked: Cell<usize> }

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "KlaybouSheet"]
    #[ivars = Writing]
    pub struct Sheet;

    impl Sheet {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first(&self) -> bool { true }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, _event: &NSEvent) {}
    }

    unsafe impl NSObjectProtocol for Sheet {}

    unsafe impl NSTextInputClient for Sheet {
        #[unsafe(method(insertText:replacementRange:))]
        fn insert(&self, text: &AnyObject, _range: NSRange) {
            self.ivars().marked.set(0);
            for unit in written(text).encode_utf16().filter(|u| *u >= 32 && *u != 127 && !(0xF700..=0xF8FF).contains(u)) { tell(Event(self.ivars().window, WM_CHAR, unit as usize, 0)); }
        }

        #[unsafe(method(doCommandBySelector:))]
        fn command(&self, _command: Sel) {}

        #[unsafe(method(setMarkedText:selectedRange:replacementRange:))]
        fn mark(&self, text: &AnyObject, _selected: NSRange, _range: NSRange) { self.ivars().marked.set(written(text).encode_utf16().count()); }

        #[unsafe(method(unmarkText))]
        fn unmark(&self) { self.ivars().marked.set(0); }

        #[unsafe(method(selectedRange))]
        fn selected(&self) -> NSRange { NSRange { location: self.ivars().marked.get(), length: 0 } }

        #[unsafe(method(markedRange))]
        fn marked(&self) -> NSRange { match self.ivars().marked.get() { 0 => NSRange { location: NSNotFound as usize, length: 0 }, length => NSRange { location: 0, length } } }

        #[unsafe(method(hasMarkedText))]
        fn has_marked(&self) -> bool { self.composing() }

        #[unsafe(method_id(attributedSubstringForProposedRange:actualRange:))]
        fn part(&self, _range: NSRange, _actual: NSRangePointer) -> Option<Retained<NSAttributedString>> { None }

        #[unsafe(method_id(validAttributesForMarkedText))]
        fn attributes(&self) -> Retained<NSArray<NSAttributedStringKey>> { NSArray::new() }

        #[unsafe(method(firstRectForCharacterRange:actualRange:))]
        fn spot(&self, _range: NSRange, _actual: NSRangePointer) -> NSRect { self.window().map(|w| w.frame()).unwrap_or(NSRect::ZERO) }

        #[unsafe(method(characterIndexForPoint:))]
        fn index(&self, _point: NSPoint) -> NSUInteger { 0 }
    }
);

impl Sheet {
    pub fn composing(&self) -> bool { self.ivars().marked.get() > 0 }
    pub fn forget(&self) { self.ivars().marked.set(0); }
}

fn written(text: &AnyObject) -> String {
    if let Some(text) = text.downcast_ref::<NSString>() { return text.to_string(); }
    text.downcast_ref::<NSAttributedString>().map(|t| t.string().to_string()).unwrap_or_default()
}

fn rect(b: Box4) -> CGRect { CGRect { origin: CGPoint { x: b.x, y: b.y }, size: CGSize { width: b.w, height: b.h } } }

thread_local! { static COLORS: Option<CFRetained<CGColorSpace>> = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB })); }

fn picture(data: &CFData, size: (i32, i32)) -> Option<CFRetained<CGImage>> {
    let provider = CGDataProvider::with_cf_data(Some(data))?;
    let layout = CGBitmapInfo(CGImageByteOrderInfo::Order32Little.0 | CGImageAlphaInfo::PremultipliedFirst.0);
    let (w, h) = (size.0 as usize, size.1 as usize);
    COLORS.with(|space| unsafe { CGImage::new(w, h, 8, 32, w * 4, space.as_deref(), layout, Some(&provider), std::ptr::null(), false, CGColorRenderingIntent::RenderingIntentDefault) })
}

pub struct Pane {
    pub id: Window,
    pub kind: Kind,
    pub window: Retained<NSWindow>,
    pub sheet: Retained<Sheet>,
    pub at: Cell<(i32, i32)>,
    pub size: Cell<(i32, i32)>,
    pub shown: Cell<bool>,
    pub deaf: Cell<bool>,
    keys: Rc<Cell<bool>>,
    layer: Retained<CALayer>,
    faded: Cell<bool>,
    bits: RefCell<Option<CFRetained<CFData>>>,
}

impl Pane {
    pub fn new(mtm: MainThreadMarker, id: Window, kind: Kind, title: &str, size: (i32, i32), at: (i32, i32), sight: &Sight) -> Pane {
        let dialog = kind == Kind::Dialog;
        let keys = Rc::new(Cell::new(dialog));
        let frame = rect(sight.place(at, size).window);
        let style = if dialog { NSWindowStyleMask::Borderless } else { NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel };
        let panel = Panel::alloc(mtm).set_ivars(Rights { keys: keys.clone(), main: dialog });
        let panel: Retained<Panel> = unsafe { msg_send![super(panel), initWithContentRect: frame, styleMask: style, backing: NSBackingStoreType::Buffered, defer: false] };
        let window: Retained<NSWindow> = panel.into_super().into_super();
        unsafe { window.setReleasedWhenClosed(false); }
        window.setTitle(&NSString::from_str(title));
        window.setOpaque(false);
        window.setBackgroundColor(Some(&NSColor::clearColor()));
        window.setHasShadow(false);
        window.setHidesOnDeactivate(false);
        window.setAnimationBehavior(NSWindowAnimationBehavior::None);
        window.setIgnoresMouseEvents(!dialog);
        window.setLevel(match kind { Kind::Dialog => NSNormalWindowLevel, Kind::Overlay => NSScreenSaverWindowLevel, Kind::Ghost => NSScreenSaverWindowLevel + 1 });
        type Lives = NSWindowCollectionBehavior;
        window.setCollectionBehavior(if dialog { Lives::MoveToActiveSpace | Lives::FullScreenAuxiliary } else { Lives::CanJoinAllSpaces | Lives::Stationary | Lives::FullScreenAuxiliary | Lives::IgnoresCycle });
        window.setCanHide(dialog);
        let inside = NSRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: frame.size };
        let sheet = Sheet::alloc(mtm).set_ivars(Writing { window: id, marked: Cell::new(0) });
        let sheet: Retained<Sheet> = unsafe { msg_send![super(sheet), initWithFrame: inside] };
        let (root, layer) = (CALayer::new(), CALayer::new());
        sheet.setLayer(Some(&root));
        sheet.setWantsLayer(true);
        root.addSublayer(&layer);
        let wanted = NSTrackingAreaOptions::MouseEnteredAndExited | NSTrackingAreaOptions::MouseMoved | NSTrackingAreaOptions::ActiveAlways | NSTrackingAreaOptions::InVisibleRect;
        let owner: &AnyObject = &sheet;
        let area = unsafe { NSTrackingArea::initWithRect_options_owner_userInfo(NSTrackingArea::alloc(), inside, wanted, Some(owner), None) };
        sheet.addTrackingArea(&area);
        window.setContentView(Some(&sheet));
        window.makeFirstResponder(Some(&sheet));
        Pane { id, kind, window, sheet, at: Cell::new(at), size: Cell::new(size), shown: Cell::new(false), deaf: Cell::new(!dialog), keys, layer, faded: Cell::new(false), bits: RefCell::new(None) }
    }

    pub fn settle(&self, sight: &Sight) {
        let place = sight.place(self.at.get(), self.size.get());
        let frame = rect(place.window);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        if self.window.frame() != frame { self.window.setFrame_display(frame, false); }
        self.layer.setFrame(rect(place.layer));
        CATransaction::commit();
    }

    pub fn draw(&self, pixels: &[u8], size: (i32, i32), at: (i32, i32), alpha: u8, sight: &Sight) {
        let need = size.0.max(0) as usize * size.1.max(0) as usize * 4;
        if need == 0 || pixels.len() < need { return; }
        let pixels = &pixels[..need];
        let same = self.size.get() == size && self.bits.borrow().as_ref().is_some_and(|b| unsafe { b.as_bytes_unchecked() } == pixels);
        let fresh = if same { None } else { let data = CFData::from_bytes(pixels); picture(&data, size).map(|image| (data, image)) };
        self.at.set(at);
        self.size.set(size);
        self.faded.set(alpha == 0);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.settle(sight);
        if let Some((data, image)) = fresh {
            let contents: &AnyObject = (*image).as_ref();
            unsafe { self.layer.setContents(Some(contents)); }
            self.bits.replace(Some(data));
        }
        self.layer.setOpacity(alpha as f32 / 255.0);
        CATransaction::commit();
        CATransaction::flush();
    }

    pub fn has(&self, at: (i32, i32)) -> bool {
        let (from, size) = (self.at.get(), self.size.get());
        self.shown.get() && at.0 >= from.0 && at.1 >= from.1 && at.0 < from.0 + size.0 && at.1 < from.1 + size.1
    }

    pub fn solid(&self, at: (i32, i32)) -> bool {
        if self.faded.get() || !self.has(at) { return false; }
        let from = self.at.get();
        self.bits.borrow().as_ref().is_some_and(|b| measure::solid(unsafe { b.as_bytes_unchecked() }, self.size.get(), (at.0 - from.0, at.1 - from.1)))
    }

    pub fn deafen(&self, on: bool) { if self.deaf.replace(on) != on { self.window.setIgnoresMouseEvents(on); } }

    pub fn raise(&self) { if self.shown.get() { self.window.orderFrontRegardless(); } }

    pub fn listen(&self, on: bool) {
        if self.kind != Kind::Overlay { return; }
        self.keys.set(on);
        self.sheet.forget();
        if on {
            self.raise();
            self.window.makeKeyWindow();
            self.window.makeFirstResponder(Some(&self.sheet));
        } else if self.window.isKeyWindow() {
            self.window.orderOut(None);
            self.raise();
        }
    }
}

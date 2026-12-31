//! What macOS talks to: the windows, what lies in them, and somebody for all the news. Nothing is decided here; it all goes on to
//! app.rs. Everything in here runs on the main thread, as AppKit wants it.
use crate::app::{self, note};
use crate::desk;
use crate::drop;
use crate::popup::Key;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_core_graphics::CGEvent;
use objc2_foundation::*;

/// Is this one to have the keyboard when it is asked to?
pub struct Keys(bool);

define_class!(
    // SAFETY: NSPanel asks nothing special of those that come after it.
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GagaPanel"]
    #[ivars = Keys]
    pub struct Panel;

    impl Panel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            self.ivars().0
        }
        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool {
            false
        }
        /// Where it goes is our own business.
        #[unsafe(method(constrainFrameRect:toScreen:))]
        fn constrain(&self, frame: NSRect, _screen: Option<&NSScreen>) -> NSRect {
            frame
        }
        /// (Without a word to those above: they would beep.)
        #[unsafe(method(keyDown:))]
        fn key_down(&self, e: &NSEvent) {
            const SPACE: u16 = 49;
            if app::browses() {
                // (What the keys are called on any Mac, whatever is printed on them.)
                let key = match e.keyCode() {
                    125 => Key::Down,
                    126 => Key::Up,
                    123 => Key::Left,
                    124 => Key::Right,
                    115 | 116 => Key::First,
                    119 | 121 => Key::Last,
                    SPACE | 36 | 76 => Key::Take,
                    53 => Key::Back,
                    48 => Key::Away,
                    _ => return,
                };
                if !(e.isARepeat() && matches!(key, Key::Take | Key::Back)) {
                    app::browse(key);
                }
            } else if e.keyCode() == SPACE && !e.isARepeat() {
                app::key();
            }
        }
    }

    unsafe impl NSObjectProtocol for Panel {}
);

impl Panel {
    /// A window without anything: no frame, no shadow, no colour, on all desktops, above others, and never the one people work in.
    pub fn new(mtm: MainThreadMarker, keys: bool) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Keys(keys));
        let at = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let p: Retained<Self> = unsafe { msg_send![super(this), initWithContentRect: at, styleMask: style, backing: NSBackingStoreType::Buffered, defer: false] };
        unsafe { p.setReleasedWhenClosed(false) };
        p.setOpaque(false);
        p.setBackgroundColor(Some(&NSColor::clearColor()));
        p.setHasShadow(false);
        p.setMovable(false);
        p.setHidesOnDeactivate(false);
        p.setCanHide(false);
        p.setBecomesKeyOnlyIfNeeded(!keys);
        p.setAnimationBehavior(NSWindowAnimationBehavior::None);
        p.setLevel(NSFloatingWindowLevel);
        p.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
        p.setTitle(ns_string!("GAGA"));
        p
    }
}

define_class!(
    // SAFETY: NSView asks nothing special of those that come after it.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GagaSkin"]
    pub struct Skin;

    impl Skin {
        /// The first click counts, whatever program people are in.
        #[unsafe(method(acceptsFirstMouse:))]
        fn first(&self, _e: Option<&NSEvent>) -> bool {
            true
        }
        #[unsafe(method(mouseDown:))]
        fn down(&self, e: &NSEvent) {
            if e.modifierFlags().contains(NSEventModifierFlags::Control) {
                app::menu(self.mtm(), Some(place(e)));
            } else {
                app::press(place(e));
            }
        }
        #[unsafe(method(mouseUp:))]
        fn up(&self, e: &NSEvent) {
            app::release(place(e));
        }
        #[unsafe(method(rightMouseDown:))]
        fn right(&self, e: &NSEvent) {
            app::menu(self.mtm(), Some(place(e)));
        }
        #[unsafe(method(scrollWheel:))]
        fn wheel(&self, e: &NSEvent) {
            let by = e.scrollingDeltaY() as f32;
            // A trackpad tells points; a wheel tells lines, more of them the faster it is turned.
            let notches = if e.hasPreciseScrollingDeltas() { by / 60.0 } else { by.clamp(-3.0, 3.0) };
            if notches != 0.0 {
                app::wheel(place(e), notches);
            }
        }
        /// Words are dragged over it, or let go there. (Nobody tells us before drop.rs has asked for that.)
        #[unsafe(method(draggingEntered:))]
        fn enters(&self, what: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            drop::enters(what)
        }
        #[unsafe(method(draggingExited:))]
        fn leaves(&self, _what: Option<&ProtocolObject<dyn NSDraggingInfo>>) {
            drop::leaves();
        }
        #[unsafe(method(performDragOperation:))]
        fn lets(&self, what: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            drop::lets(what)
        }
    }

    unsafe impl NSObjectProtocol for Skin {}
);

impl Skin {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(mtm), init] }
    }
}

define_class!(
    // SAFETY: NSView asks nothing special of those that come after it.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GagaSheet"]
    /// What lies in the windows of the menu. Where the pointer rests, and clicks elsewhere, sheets.rs finds out by itself.
    pub struct Sheet;

    impl Sheet {
        #[unsafe(method(acceptsFirstMouse:))]
        fn first(&self, _e: Option<&NSEvent>) -> bool {
            true
        }
        #[unsafe(method(mouseDown:))]
        fn down(&self, _e: &NSEvent) {}
        #[unsafe(method(rightMouseDown:))]
        fn right(&self, _e: &NSEvent) {}
        #[unsafe(method(mouseUp:))]
        fn up(&self, e: &NSEvent) {
            app::sheet_up(place(e));
        }
        #[unsafe(method(rightMouseUp:))]
        fn right_up(&self, e: &NSEvent) {
            app::sheet_up(place(e));
        }
        #[unsafe(method(scrollWheel:))]
        fn wheel(&self, e: &NSEvent) {
            let by = e.scrollingDeltaY() as f32;
            app::sheet_wheel(place(e), if e.hasPreciseScrollingDeltas() { -by } else { -by.clamp(-4.0, 4.0) * 24.0 });
        }
    }

    unsafe impl NSObjectProtocol for Sheet {}
);

impl Sheet {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(mtm), init] }
    }
}

/// Where the mouse was when that happened. By now it may be elsewhere, and the window as well.
fn place(e: &NSEvent) -> gaga_core::glam::Vec2 {
    e.CGEvent().map_or_else(desk::pointer, |c| desk::spot_below(CGEvent::location(Some(&c))))
}

define_class!(
    // SAFETY: NSObject asks nothing of those that come after it.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GagaHub"]
    pub struct Hub;

    impl Hub {
        #[unsafe(method(beat:))]
        fn beat(&self, _t: &NSTimer) {
            app::wake();
        }
        /// The duck in the menu bar was pressed.
        #[unsafe(method(tray:))]
        fn tray(&self, _b: Option<&AnyObject>) {
            app::menu(self.mtm(), None);
        }
        /// Something was chosen from a menu.
        #[unsafe(method(choose:))]
        fn choose(&self, item: &NSMenuItem) {
            app::chosen(item.tag() as u32);
        }
        #[unsafe(method(sleeps:))]
        fn sleeps(&self, _n: &NSNotification) {
            app::tell(note::SAVE);
        }
        #[unsafe(method(wakes:))]
        fn wakes(&self, _n: &NSNotification) {
            app::tell(note::SCREENS);
        }
        #[unsafe(method(dark:))]
        fn dark(&self, _n: &NSNotification) {
            app::lit(false);
        }
        #[unsafe(method(light:))]
        fn light(&self, _n: &NSNotification) {
            app::lit(true);
        }
        /// The program was started once more, and says so.
        #[unsafe(method(called:))]
        fn called(&self, n: &NSNotification) {
            if let Some(o) = n.object() {
                let word: Retained<NSString> = unsafe { msg_send![&*o, description] };
                app::called(&word.to_string());
            }
        }
    }

    unsafe impl NSObjectProtocol for Hub {}

    unsafe impl NSApplicationDelegate for Hub {
        #[unsafe(method(applicationDidChangeScreenParameters:))]
        fn screens(&self, _n: &NSNotification) {
            app::tell(note::SCREENS);
        }
        /// Double-clicked again, or chosen in the Launchpad: macOS starts no second one, but says this.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopen(&self, _a: &NSApplication, _visible: bool) -> bool {
            app::called_now();
            false
        }
        /// The login ends, say. When we return from here there may be no more time.
        #[unsafe(method(applicationShouldTerminate:))]
        fn terminate(&self, _a: &NSApplication) -> NSApplicationTerminateReply {
            app::save_now();
            NSApplicationTerminateReply::TerminateNow
        }
    }

    unsafe impl NSMenuDelegate for Hub {
        #[unsafe(method(menuWillOpen:))]
        fn opens(&self, m: &NSMenu) {
            app::opens(m);
        }
        #[unsafe(method(menuDidClose:))]
        fn closes(&self, m: &NSMenu) {
            app::closes(m);
        }
        #[unsafe(method(menu:willHighlightItem:))]
        fn over(&self, _m: &NSMenu, item: Option<&NSMenuItem>) {
            app::over(item.map_or(0, |i| i.tag() as u32));
        }
    }

    unsafe impl NSWindowDelegate for Hub {
        /// The page on how to play.
        #[unsafe(method(windowWillClose:))]
        fn page_closes(&self, _n: &NSNotification) {
            crate::help::closed();
        }
    }
);

impl Hub {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(mtm), init] }
    }
    pub fn any(&self) -> &AnyObject {
        self
    }
    /// From now on it hears of what happens to the computer, and of others that are started.
    pub fn listen(&self, app: &NSApplication) {
        app.setDelegate(Some(ProtocolObject::from_ref(self)));
        let news = NSWorkspace::sharedWorkspace().notificationCenter();
        unsafe {
            for (what, name) in [
                (sel!(sleeps:), NSWorkspaceWillSleepNotification),
                (sel!(wakes:), NSWorkspaceDidWakeNotification),
                (sel!(dark:), NSWorkspaceScreensDidSleepNotification),
                (sel!(light:), NSWorkspaceScreensDidWakeNotification),
            ] {
                news.addObserver_selector_name_object(self.any(), what, Some(name), None);
            }
            // (At once: a program that is not in front would get it only when it comes there.)
            NSDistributedNotificationCenter::defaultCenter().addObserver_selector_name_object_suspensionBehavior(
                self.any(), sel!(called:), Some(ns_string!("com.nm-technology.gaga.call")), None, NSNotificationSuspensionBehavior::DeliverImmediately,
            );
        }
    }
    /// The heart: `beat:` is called when it is due. It beats while a menu is open or something is dragged as well.
    pub fn heart(&self) -> Retained<NSTimer> {
        unsafe {
            let t = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(3600.0, self.any(), sel!(beat:), None, true);
            NSRunLoop::mainRunLoop().addTimer_forMode(&t, NSRunLoopCommonModes);
            t
        }
    }
}

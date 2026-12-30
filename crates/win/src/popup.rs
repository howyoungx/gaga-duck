//! The menu: windows of our own that look like the menu of the page (panel.rs). Where somebody has the screen read out, it is the one that
//! Windows makes: that can be read.
use crate::panel::{beside, first, seat, Marks, Panel};
use crate::scene::last_input;
use crate::screens::{Rect, Screen};
use crate::wide;
use crate::window::{Layer, Past};
use gaga_core::glam::Vec2;
use gaga_core::menu::Item;
use std::cell::{Cell, RefCell};
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use std::time::Instant;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::Ime::ImmAssociateContext;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// 「叫到眼前来」 stands in the menu of the icon only, so the core knows nothing of it. Far above all its numbers.
pub const COME: u32 = 0xE000;

unsafe fn build(items: &[Item]) -> HMENU {
    let menu = CreatePopupMenu();
    for i in items {
        match i {
            Item::Line => AppendMenuW(menu, MF_SEPARATOR, 0, null()),
            Item::Do { id, text, on, ticked } => {
                let how = if *on { 0 } else { MF_GRAYED } | if *ticked { MF_CHECKED } else { 0 };
                AppendMenuW(menu, MF_STRING | how, *id as usize, label(text).as_ptr())
            }
            Item::Sub { text, items } => AppendMenuW(menu, MF_POPUP, build(items) as usize, label(text).as_ptr()),
        };
    }
    menu
}

/// A single & would vanish and underline the next letter.
fn label(text: &str) -> Vec<u16> {
    wide(&text.replace('&', "&&"))
}

/// The one that Windows makes.
unsafe fn native(hub: HWND, items: &[Item], at: POINT, clear: Option<Rect>) -> u32 {
    let menu = build(items);
    // (With TPM_NONOTIFY nobody would tell `hub` where in it people are: see `line`.)
    let clear = clear.map(|r| TPMPARAMS { cbSize: size_of::<TPMPARAMS>() as u32, rcExclude: r.into() });
    let id = TrackPopupMenuEx(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_VERTICAL, at.x, at.y, hub, clear.as_ref().map_or(null(), |c| c)) as u32;
    // Microsoft's own advice: without it the next menu may close by itself.
    PostMessageW(hub, WM_NULL, 0, 0);
    DestroyMenu(menu);
    id
}

/// Somebody has the screen read out.
fn read_out() -> bool {
    let mut on: i32 = 0;
    unsafe { SystemParametersInfoW(SPI_GETSCREENREADER, 0, &mut on as *mut i32 as _, 0) != 0 && on != 0 }
}

/// Shows the menu with its corner at a place of the desktop, or beside the duck's face if it would cover that, and comes back when
/// something was chosen (0: nothing). Meanwhile it hears what Windows has to say: whoever wants to go on needs a timer. `over` is told
/// which line people are on.
///
/// It takes the keyboard: so a click into any other program closes it. `back` gets it afterwards.
pub fn choose(hub: HWND, items: Vec<Item>, at: POINT, screen: Option<Screen>, face: &dyn Fn() -> Option<Rect>, over: &dyn Fn(u32), back: impl FnOnce(u32) -> HWND) -> u32 {
    unsafe {
        // On the screen of the menu, so that it gets the right size there.
        SetWindowPos(hub, null_mut(), at.x, at.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        // Its keys are keys, whatever language people write in.
        ImmAssociateContext(hub, null_mut());
        SetForegroundWindow(hub);
        let ours = screen.filter(|_| !read_out()).and_then(|s| Menu::open(items.clone(), at, s, face, over));
        let id = match ours {
            Some(mut m) => {
                let id = m.run(hub);
                let t = now();
                LEAVING.with_borrow_mut(|l| l.extend(m.panels.drain(..).map(|(p, mut w)| {
                    w.let_through(Past::Bare, true);
                    (p, w, t)
                })));
                id
            }
            None => native(hub, &items, at, face()),
        };
        let back = back(id);
        // If somebody has clicked into another program meanwhile, that one is to keep it.
        if GetForegroundWindow() == hub && IsWindow(back) != 0 {
            SetForegroundWindow(back);
        }
        id
    }
}

/// Seconds, from wherever.
fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Seconds a menu needs to go, and those a pointer has to rest on a line before its menu opens: long enough to cross a neighbour on the
/// way into the open one.
const LEAVES: f64 = 0.14;
const RESTS: f64 = 0.13;

thread_local! {
    /// Menus that are closed and still to be seen, since then.
    static LEAVING: RefCell<Vec<(Panel, Layer, f64)>> = const { RefCell::new(Vec::new()) };
    /// The screens are not what they were: nothing stands where it should.
    static SHAKEN: Cell<bool> = const { Cell::new(false) };
}

/// Menus that are closed go on fading. Returns whether there are any.
pub fn fade() -> bool {
    LEAVING.with_borrow_mut(|l| {
        let t = now();
        l.retain_mut(|(p, w, since)| {
            let k = 1.0 - ((t - *since) / LEAVES) as f32;
            if k > 0.0 {
                show(p, w, t, k);
            }
            k > 0.0
        });
        !l.is_empty()
    })
}

/// Hands the picture of a panel to its window. Returns whether that is to be seen.
fn show(p: &Panel, w: &mut Layer, t: f64, strength: f32) -> bool {
    let r = w.ready(t, &p.out, [0, 0, p.out.w, p.out.h], p.corner(), false, strength, |r| r);
    r.is_none() || w.give(r)
}

const CLASS: &str = "GAGA.menu";

unsafe extern "system" fn hears(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        // It has the size for its screen already.
        WM_GETDPISCALEDSIZE => 1,
        WM_DPICHANGED => 0,
        WM_DISPLAYCHANGE => {
            SHAKEN.set(true);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// What becomes of the menu after a message.
enum Then {
    /// It stays. (False: and nobody else is to hear of that message.)
    Stays(bool),
    Chosen(u32),
    Closes,
}

struct Menu<'a> {
    panels: Vec<(Panel, Layer)>,
    screen: Rect,
    scale: f32,
    face: &'a dyn Fn() -> Option<Rect>,
    over: &'a dyn Fn(u32),
    /// The marked line, and which panel it is in; it was marked with the keys.
    focus: Option<(usize, usize)>,
    ring: bool,
    /// Menus open to the right.
    right: bool,
    /// Where the pointer is, and on what line.
    pointer: POINT,
    under: Option<(usize, usize)>,
    /// When a line will have been pointed at long enough.
    rests: Option<(f64, usize, usize)>,
    last: f64,
}

impl<'a> Menu<'a> {
    fn open(items: Vec<Item>, at: POINT, screen: Screen, face: &'a dyn Fn() -> Option<Rect>, over: &'a dyn Fn(u32)) -> Option<Self> {
        unsafe {
            let name = wide(CLASS);
            let mut c: WNDCLASSW = zeroed();
            c.lpfnWndProc = Some(hears);
            c.hInstance = GetModuleHandleW(null());
            c.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            c.lpszClassName = name.as_ptr();
            // (Only the first time.)
            RegisterClassW(&c);
        }
        SHAKEN.set(false);
        let a = &screen.area;
        let (scale, screen) = (a.scale, Rect::new(a.x as i32, a.y as i32, (a.x + a.w) as i32, (a.y + a.h) as i32));
        let t = now();
        let mut p = Panel::new(items, scale, &screen, t);
        let (x, y, right) = beside(&p.at, &screen, scale, (at.x, at.y), face());
        p.put(x, y, Vec2::new(x as f32, y as f32));
        let mut pointer = at;
        unsafe { GetCursorPos(&mut pointer) };
        let mut m = Menu { panels: Vec::new(), screen, scale, face, over, focus: None, ring: false, right, pointer, under: None, rests: None, last: t };
        m.panels.push((p, Layer::new(CLASS, null_mut(), false)));
        m.step().then_some(m)
    }

    /// (The keyboard has `hub`, which nobody sees: so none of the menus comes to stand behind the duck when they get it.)
    fn run(&mut self, hub: HWND) -> u32 {
        unsafe {
            let first = GetForegroundWindow();
            let mut held = first == hub;
            let (mut input, mut was) = (last_input(), self.pointer);
            loop {
                let mut m: MSG = zeroed();
                if GetMessageW(&mut m, null_mut(), 0, 0) <= 0 {
                    PostQuitMessage(0);
                    return 0;
                }
                let then = self.hear(&m);
                if !matches!(then, Then::Stays(false)) {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                match then {
                    Then::Stays(_) => {}
                    Then::Chosen(id) => return id,
                    Then::Closes => return 0,
                }
                // People have turned to something else.
                let front = GetForegroundWindow();
                held |= front == hub;
                if front != hub && (held || front != first && !front.is_null()) || SHAKEN.get() || IsWindow(hub) == 0 {
                    return 0;
                }
                // Windows has not given us the keyboard, so nobody tells us of a click elsewhere: something was pressed, and not here.
                if !held {
                    let mut p = was;
                    GetCursorPos(&mut p);
                    let rests = (p.x, p.y) == (was.x, was.y);
                    if std::mem::replace(&mut input, last_input()) != input && rests && self.at(p).is_none() {
                        return 0;
                    }
                    was = p;
                }
                self.step();
            }
        }
    }

    fn hear(&mut self, m: &MSG) -> Then {
        let ours = self.panels.iter().any(|p| p.1.hwnd == m.hwnd);
        match m.message {
            WM_MOUSEMOVE if ours => self.point(m.pt),
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDBLCLK | WM_NCLBUTTONDOWN | WM_NCRBUTTONDOWN => {
                // (Its shadow is not the menu.)
                if !ours || self.at(m.pt).is_none() {
                    return Then::Closes;
                }
            }
            WM_LBUTTONUP | WM_RBUTTONUP if ours => {
                if let Some((depth, Some(row))) = self.at(m.pt) {
                    self.mark(Some((depth, row)), false);
                    return self.take(depth, row, false);
                }
            }
            WM_MOUSEWHEEL => {
                if let Some((depth, _)) = self.at(m.pt) {
                    self.panels[depth].0.wheel(-((m.wParam >> 16) as u16 as i16 as f32) * 0.6);
                }
                return Then::Stays(false);
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => return self.key(m.wParam as VIRTUAL_KEY),
            WM_KEYUP | WM_SYSKEYUP | WM_CHAR | WM_SYSCHAR => return Then::Stays(false),
            _ => {}
        }
        Then::Stays(true)
    }

    /// Which panel is there, and which line of it.
    fn at(&self, p: POINT) -> Option<(usize, Option<usize>)> {
        (0..self.panels.len()).rev().find(|i| self.panels[*i].0.holds(p.x, p.y)).map(|i| (i, self.panels[i].0.hit(p.x, p.y)))
    }

    fn point(&mut self, p: POINT) {
        // A menu opens below a mouse that has kept still: nobody has pointed at that line.
        if (p.x, p.y) != (self.pointer.x, self.pointer.y) {
            self.pointer = p;
            self.pointed();
        }
    }
    fn pointed(&mut self) {
        let under = self.at(self.pointer).and_then(|(depth, row)| Some((depth, row?)));
        if under != self.under {
            self.under = under;
            if let Some((depth, row)) = under {
                self.mark(under, false);
                self.rests = Some((now() + RESTS, depth, row));
            }
        }
    }

    fn mark(&mut self, to: Option<(usize, usize)>, ring: bool) {
        self.ring = ring;
        if self.focus != to {
            self.focus = to;
            // The duck reads along.
            if let Some((depth, row)) = to {
                (self.over)(first(&self.panels[depth].0.items[row]));
            }
        }
    }

    fn take(&mut self, depth: usize, row: usize, keys: bool) -> Then {
        match &self.panels[depth].0.items[row] {
            Item::Do { id, .. } if *id != 0 => return Then::Chosen(*id),
            Item::Sub { .. } => {
                if self.panels[depth].0.open != Some(row) {
                    self.deeper(depth, row);
                }
                if let Some(start) = self.panels.get(depth + 1).filter(|_| keys).and_then(|p| p.0.start()) {
                    self.panels[depth + 1].0.reveal(start);
                    self.mark(Some((depth + 1, start)), true);
                }
            }
            _ => {}
        }
        Then::Stays(true)
    }

    /// Closes all menus behind this one.
    fn cut(&mut self, depth: usize) {
        self.panels.truncate(depth + 1);
        self.panels[depth].0.open = None;
        self.focus = self.focus.filter(|f| f.0 <= depth);
        self.under = self.under.filter(|u| u.0 <= depth);
    }

    /// Opens the menu behind a line.
    fn deeper(&mut self, depth: usize, row: usize) {
        self.rests = None;
        self.cut(depth);
        let Item::Sub { items, .. } = &self.panels[depth].0.items[row] else { return };
        let mut p = Panel::new(items.clone(), self.scale, &self.screen, now());
        let r = self.panels[depth].0.row(row);
        let from: Vec<Rect> = self.panels.iter().map(|p| p.0.at).collect();
        let (x, y, right) = seat(&p.at, &self.screen, self.scale, &r, &from, (self.face)(), self.right);
        self.right = right;
        p.put(x, y, Vec2::new(if right { x } else { x + p.at.w() } as f32, (r.t + r.b) as f32 * 0.5));
        self.panels[depth].0.open = Some(row);
        self.panels.push((p, Layer::new(CLASS, null_mut(), false)));
    }

    fn key(&mut self, key: VIRTUAL_KEY) -> Then {
        let last = self.panels.len() - 1;
        let here = self.focus.filter(|f| f.0 == last).map(|f| f.1);
        let to = match key {
            VK_DOWN => self.panels[last].0.next(here, 1),
            VK_UP => self.panels[last].0.next(here, -1),
            VK_HOME => self.panels[last].0.next(None, 1),
            VK_END => self.panels[last].0.next(None, -1),
            VK_RETURN | VK_SPACE => match self.focus {
                Some((depth, row)) => return self.take(depth, row, true),
                None => None,
            },
            VK_RIGHT => match self.focus {
                Some((depth, row)) if matches!(self.panels[depth].0.items[row], Item::Sub { .. }) => return self.take(depth, row, true),
                _ => None,
            },
            VK_LEFT | VK_ESCAPE => {
                if last > 0 {
                    let from = self.panels[last - 1].0.open.map(|row| (last - 1, row));
                    self.rests = None;
                    self.cut(last - 1);
                    self.mark(from, true);
                } else if key == VK_ESCAPE {
                    return Then::Closes;
                }
                None
            }
            VK_TAB | VK_MENU | VK_F10 => return Then::Closes,
            _ => None,
        };
        if let Some(row) = to {
            self.rests = None;
            self.panels[last].0.reveal(row);
            self.mark(Some((last, row)), true);
        }
        Then::Stays(false)
    }

    /// Time goes on. Returns whether all of it is to be seen.
    fn step(&mut self) -> bool {
        let t = now();
        let dt = (t - self.last).min(0.05) as f32;
        self.last = t;
        if let Some((_, depth, row)) = self.rests.filter(|r| t >= r.0) {
            self.rests = None;
            if self.panels.get(depth).is_some_and(|p| p.0.open != Some(row)) {
                if matches!(self.panels[depth].0.items[row], Item::Sub { .. }) {
                    self.deeper(depth, row);
                } else {
                    self.cut(depth);
                }
            }
        }
        if let Some((depth, _)) = self.at(self.pointer).filter(|_| !self.ring) {
            let p = &mut self.panels[depth].0;
            let way = p.more(self.pointer.x, self.pointer.y);
            if way != 0.0 {
                p.wheel(way * 420.0 * dt);
                self.pointed();
            }
        }
        let (focus, ring) = (self.focus, self.ring);
        self.panels.iter_mut().enumerate().fold(true, |all, (i, (p, w))| {
            let marks = Marks { focus: focus.filter(|f| f.0 == i).map(|f| f.1), open: p.open, ring };
            (!p.draw(t, marks) || show(p, w, t, 1.0)) && all
        })
    }
}

/// Which line of it is marked by now, as WM_MENUSELECT tells: its number; for one that opens others, that of the first of them. 0: none.
pub fn line(what: u32, menu: HMENU) -> u32 {
    let (item, how) = (what & 0xFFFF, what >> 16);
    if menu.is_null() || how == 0xFFFF {
        return 0;
    }
    if how & MF_POPUP == 0 {
        return item;
    }
    match unsafe { GetMenuItemID(GetSubMenu(menu, item as i32), 0) } {
        // Behind that there are only more of the same.
        u32::MAX => 0,
        id => id,
    }
}

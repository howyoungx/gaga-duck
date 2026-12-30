//! The windows of the menu that we draw ourselves, one for each panel that is open: how it looks is told by panel.rs of the Windows
//! shell, how people get about in it by popup.rs. It lies above everything, never takes the program people are in away from them, and
//! the duck goes on meanwhile: the heart beats for both.
use crate::desk;
use crate::layer::Layer;
use crate::popup::{Key, Menu, Then};
use crate::screens::Rect;
use gaga_core::glam::Vec2;
use gaga_core::menu::Item;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSCursor, NSEvent};
use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
use objc2_quartz_core::CATransaction;

/// Seconds a menu needs to go.
const LEAVES: f64 = 0.14;

/// How often each of the buttons has been pressed, anywhere: nobody tells us of a click into another program, but the numbers are there
/// for everybody.
fn clicks() -> [u32; 3] {
    [CGEventType::LeftMouseDown, CGEventType::RightMouseDown, CGEventType::OtherMouseDown]
        .map(|e| CGEventSource::counter_for_event_type(CGEventSourceStateID::CombinedSessionState, e))
}

struct Open {
    menu: Menu,
    at: Vec2,
    since: f64,
    /// The button that opened it is still down: whoever lets go of it over a line has chosen that.
    held: bool,
    clicks: [u32; 3],
    /// When something last happened to it.
    stirred: f64,
    pointer: Vec2,
}

#[derive(Default)]
pub struct Sheets {
    /// They are kept: for the next menu they are used again.
    pub layers: Vec<Layer>,
    open: Option<Open>,
    leaves: Option<f64>,
}

impl Sheets {
    /// `clear`: it stands beside the face, should it come to lie on it.
    pub fn open(&mut self, items: Vec<Item>, at: Vec2, screen: Rect, face: Option<Rect>, clear: bool, t: f64) {
        self.hide();
        let pointer = desk::pointer();
        let menu = Menu::open(items, at, desk::fine() as f32, screen, face, clear, pointer, t);
        self.open = Some(Open { menu, at: pointer, since: t, held: NSEvent::pressedMouseButtons() != 0, clicks: clicks(), stirred: t, pointer });
        NSCursor::arrowCursor().set();
    }
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }
    /// Pictures a second it needs, if any.
    pub fn rate(&self, t: f64) -> Option<f32> {
        match &self.open {
            Some(o) => Some(if t - o.stirred < 1.0 { 60.0 } else { 30.0 }),
            None => self.leaves.map(|_| 60.0),
        }
    }
    pub fn close(&mut self, t: f64) {
        if self.open.take().is_some() {
            self.leaves = Some(t);
        }
    }
    fn hide(&mut self) {
        self.leaves = None;
        for l in &mut self.layers {
            l.forget();
            l.panel.setAlphaValue(1.0);
        }
    }

    pub fn over(&mut self) -> Option<u32> {
        self.open.as_mut()?.menu.over()
    }
    pub fn lead(&mut self, id: u32) -> bool {
        self.open.as_mut().is_some_and(|o| o.menu.lead(id))
    }
    pub fn key(&mut self, key: Key, t: f64) -> Then {
        self.open.as_mut().map_or(Then::Stays, |o| {
            o.stirred = t;
            o.menu.key(key)
        })
    }
    pub fn release(&mut self, p: Vec2) -> Then {
        self.open.as_mut().map_or(Then::Stays, |o| o.menu.release(p))
    }
    pub fn wheel(&mut self, p: Vec2, by: f32, t: f64) {
        if let Some(o) = &mut self.open {
            o.stirred = t;
            o.menu.wheel(p, by);
        }
    }

    /// Time goes on.
    pub fn step(&mut self, t: f64, face: Option<Rect>, mtm: MainThreadMarker) -> Then {
        if let Some(since) = self.leaves {
            let k = 1.0 - (t - since) / LEAVES;
            if k > 0.0 {
                self.layers.iter().filter(|l| l.shown.is_some()).for_each(|l| l.panel.setAlphaValue(k));
            } else {
                self.hide();
            }
        }
        let Some(o) = &mut self.open else { return Then::Stays };
        let p = desk::pointer();
        let on = o.menu.holds(p);
        if p != o.pointer {
            (o.pointer, o.stirred) = (p, t);
            if on {
                // The program behind may have left another one.
                NSCursor::arrowCursor().set();
            }
        }
        if o.held && NSEvent::pressedMouseButtons() == 0 {
            o.held = false;
            if on && t - o.since > 0.25 && p.distance(o.at) > 5.0 * desk::fine() as f32 {
                let then = o.menu.release(p);
                if then != Then::Stays {
                    return then;
                }
            }
        }
        // (The click that has opened it may be counted a moment late.)
        let now = clicks();
        if std::mem::replace(&mut o.clicks, now) != now && !on && t - o.since > 0.06 {
            return Then::Closes;
        }
        let new = o.menu.step(t, p, face);
        if new.contains(&true) {
            o.stirred = t;
        }
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        for (i, p) in o.menu.panels.iter().enumerate() {
            if i == self.layers.len() {
                self.layers.push(Layer::sheet(mtm));
            }
            let l = &mut self.layers[i];
            if new[i] || l.shown.is_none() {
                l.show_whole(&p.out, p.corner());
            }
        }
        for l in &mut self.layers[o.menu.panels.len()..] {
            l.forget();
        }
        CATransaction::commit();
        Then::Stays
    }
}

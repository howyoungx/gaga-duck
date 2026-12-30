//! The duck in the menu bar: whatever becomes of the one on the desktop, there it can be found.
use crate::desk;
use crate::hear::Hub;
use crate::layer::picture_in;
use crate::screens::Rect;
use objc2::rc::Retained;
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::{NSEventMask, NSImage, NSStatusBar, NSStatusItem, NSVariableStatusItemLength};
use objc2_foundation::{ns_string, NSString};

/// Points.
const SIZE: f64 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Duck,
    /// It is away from home.
    Nest,
}

pub struct Tray {
    item: Retained<NSStatusItem>,
    pictures: [Option<Retained<NSImage>>; 2],
    shows: Option<(Icon, String)>,
}

impl Tray {
    /// `hub` is told when it is pressed (`tray:`).
    pub fn new(hub: &Hub, mtm: MainThreadMarker) -> Self {
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        if let Some(b) = item.button(mtm) {
            unsafe {
                b.setTarget(Some(hub.any()));
                b.setAction(Some(sel!(tray:)));
            }
            // At once, as menus do, and with either button.
            b.sendActionOn(NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown);
        }
        // In colour: with their line around them they are seen on a light bar and on a dark one.
        let pictures = [&include_bytes!("../../win/res/gaga.ico")[..], include_bytes!("../../win/res/nest.ico")].map(|f| picture_in(f, SIZE));
        Tray { item, pictures, shows: None }
    }
    /// Asked every now and then.
    pub fn keep(&mut self, icon: Icon, tip: &str, mtm: MainThreadMarker) {
        if self.shows.as_ref().is_some_and(|s| s.0 == icon && s.1 == tip) {
            return;
        }
        let Some(b) = self.item.button(mtm) else { return };
        match &self.pictures[icon as usize] {
            Some(p) => b.setImage(Some(p)),
            None => b.setTitle(ns_string!("鸭")),
        }
        b.setToolTip(Some(&NSString::from_str(tip)));
        self.shows = Some((icon, tip.to_string()));
    }
    /// Where it is on the desktop.
    pub fn place(&self, mtm: MainThreadMarker) -> Option<Rect> {
        self.item.button(mtm)?.window().map(|w| desk::rect(w.frame()))
    }
    /// Its menu is open. (Asked in every beat: when the mouse button comes up, AppKit forgets it.)
    pub fn light(&self, on: bool, mtm: MainThreadMarker) {
        if let Some(b) = self.item.button(mtm).filter(|b| b.isHighlighted() != on) {
            b.highlight(on);
        }
    }
    pub fn remove(&self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
    }
    /// For those who look after it: is it there, and how wide?
    pub fn wide(&self, mtm: MainThreadMarker) -> f64 {
        self.item.button(mtm).map_or(0.0, |b| b.frame().size.width)
    }
}

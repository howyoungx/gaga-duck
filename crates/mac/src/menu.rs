//! What stands in the menu: the same one opens from the menu bar and from the duck. And that menu as macOS makes it, for those who have
//! the screen read out: that one can be read. All others get the one that we draw ourselves (sheets.rs).
use crate::desk;
use crate::hear::Hub;
use crate::screens::Rect;
use gaga_core::glam::Vec2;
use gaga_core::menu::{id, Item};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSControlStateValueOn, NSMenu, NSMenuItem, NSWorkspace};
use objc2_foundation::{ns_string, NSString};

/// 「叫到眼前来」 stands in the menu of the icon only, so the core knows nothing of it. Far above all its numbers.
pub const COME: u32 = 0xE000;
/// By that the whole menu is told from those behind its lines.
pub const WHOLE: &str = "GAGA.menu";

/// What stands in it. `trouble`: a line to begin with; `tray`: it opens from the menu bar; `autostart`: this macOS can start the duck
/// with the computer.
pub fn items(mut all: Vec<Item>, trouble: Option<&str>, tray: bool, autostart: bool) -> Vec<Item> {
    if let Some(w) = trouble {
        all.insert(0, Item::Do { id: 0, text: w.into(), on: false, ticked: false });
    }
    if tray {
        let come = Item::Do { id: COME, text: "叫到眼前来".into(), on: true, ticked: false };
        all.splice(0..0, [come, Item::Line]);
    }
    if !autostart {
        without(&mut all, id::AUTOSTART);
    }
    all
}
fn without(all: &mut Vec<Item>, what: u32) {
    all.retain(|i| !matches!(i, Item::Do { id, .. } if *id == what));
    for i in all {
        if let Item::Sub { items, .. } = i {
            without(items, what);
        }
    }
}
/// The number of the first line behind one that opens others: so the duck can tell which that is.
fn first(items: &[Item]) -> u32 {
    items.iter().find_map(|i| if let Item::Do { id, .. } = i { Some(*id) } else { None }).unwrap_or(0)
}

fn empty(hub: &Hub, name: &str, mtm: MainThreadMarker) -> Retained<NSMenu> {
    let m = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(name));
    m.setAutoenablesItems(false);
    m.setDelegate(Some(ProtocolObject::from_ref(hub)));
    m
}

fn build(hub: &Hub, m: &NSMenu, items: &[Item], mtm: MainThreadMarker) {
    m.removeAllItems();
    let line = |text: &str| {
        let text = NSString::from_str(text);
        unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &text, None, ns_string!("")) }
    };
    for i in items {
        match i {
            Item::Line => m.addItem(&NSMenuItem::separatorItem(mtm)),
            Item::Do { id, text, on, ticked } => {
                let l = line(text);
                l.setTag(*id as isize);
                l.setEnabled(*on);
                if *on {
                    unsafe {
                        l.setAction(Some(sel!(choose:)));
                        l.setTarget(Some(hub.any()));
                    }
                }
                if *ticked {
                    l.setState(NSControlStateValueOn);
                }
                m.addItem(&l);
            }
            Item::Sub { text, items } => {
                let l = line(text);
                l.setTag(first(items) as isize);
                let sub = empty(hub, "", mtm);
                build(hub, &sub, items, mtm);
                l.setSubmenu(Some(&sub));
                m.addItem(&l);
            }
        }
    }
}

/// Somebody has the screen read out.
pub fn read_out() -> bool {
    NSWorkspace::sharedWorkspace().isVoiceOverEnabled()
}

/// Shows it with its corner at a place of the desktop, or beside `clear` if it would cover that, and comes back when it is closed.
/// What was chosen the hub hears.
pub fn native(hub: &Hub, items: &[Item], mtm: MainThreadMarker, at: Vec2, clear: Option<Rect>, screen: Option<Rect>) {
    let m = empty(hub, WHOLE, mtm);
    build(hub, &m, items, mtm);
    let (mut at, k) = (at, desk::fine() as f32);
    let size = m.size();
    let (w, h) = (size.width as f32 * k, size.height as f32 * k);
    if let (Some(c), Some(s)) = (clear, screen) {
        let over = Rect::new(at.x as i32, at.y as i32, (at.x + w) as i32, (at.y + h) as i32);
        if over.meets(&c) {
            at.x = if c.r as f32 + w <= s.r as f32 { c.r as f32 } else { (c.l as f32 - w).max(s.l as f32) };
        }
    }
    m.popUpMenuPositioningItem_atLocation_inView(None, desk::point(at), None);
}

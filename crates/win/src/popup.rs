//! The menu as people know it from other programs: made by Windows.
use crate::wide;
use gaga_core::menu::Item;
use std::ptr::null;
use windows_sys::Win32::Foundation::*;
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

/// Shows the menu with its corner at a place of the desktop, or beside `clear` if it would cover that, and comes back when something was
/// chosen (0: nothing). Meanwhile Windows runs a message loop of its own: whoever wants to go on needs a timer.
///
/// It takes the keyboard, because Windows closes a menu by a click beside it only then. `back` gets it afterwards.
pub fn choose(hub: HWND, items: &[Item], at: POINT, clear: Option<RECT>, back: impl FnOnce(u32) -> HWND) -> u32 {
    unsafe {
        let menu = build(items);
        // On the screen of the menu, so that it gets the right size there.
        SetWindowPos(hub, 0 as HWND, at.x, at.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        SetForegroundWindow(hub);
        // (With TPM_NONOTIFY nobody would tell `hub` where in it people are: see `line`.)
        let clear = clear.map(|r| TPMPARAMS { cbSize: size_of::<TPMPARAMS>() as u32, rcExclude: r });
        let id = TrackPopupMenuEx(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_VERTICAL, at.x, at.y, hub, clear.as_ref().map_or(null(), |c| c)) as u32;
        // Microsoft's own advice: without it the next menu may close by itself.
        PostMessageW(hub, WM_NULL, 0, 0);
        DestroyMenu(menu);
        let back = back(id);
        // If somebody has clicked into another program meanwhile, that one is to keep it.
        if GetForegroundWindow() == hub && IsWindow(back) != 0 {
            SetForegroundWindow(back);
        }
        id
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

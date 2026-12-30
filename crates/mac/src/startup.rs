//! Starting with the computer: macOS has a list for that (System Settings, General, Login Items), since version 13. Everything is
//! looked up while it runs, so that older ones start the program all the same; for them the menu leaves it out.
use crate::layer::dlopen;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::msg_send;
use objc2_foundation::NSError;
use std::ptr::null_mut;
use std::sync::OnceLock;

fn service() -> Option<Retained<AnyObject>> {
    static THERE: OnceLock<bool> = OnceLock::new();
    // 1: only what is needed, when it is needed.
    let there = *THERE.get_or_init(|| !unsafe { dlopen(c"/System/Library/Frameworks/ServiceManagement.framework/ServiceManagement".as_ptr(), 1) }.is_null());
    // It is for programs that lie in a folder of their own, not for a bare file.
    let class = AnyClass::get(c"SMAppService").filter(|_| there && bundled())?;
    unsafe { msg_send![class, mainAppService] }
}
fn exe() -> String {
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}
fn bundled() -> bool {
    exe().contains(".app/Contents/MacOS/")
}

pub fn is_known() -> bool {
    service().is_some()
}
/// Will it start with the computer?
pub fn is_on() -> bool {
    const ENABLED: isize = 1;
    service().is_some_and(|s| {
        let how: isize = unsafe { msg_send![&*s, status] };
        how == ENABLED
    })
}
/// False: it could not be done.
pub fn set(on: bool) -> bool {
    let Some(s) = service() else { return false };
    let why: *mut *mut NSError = null_mut();
    unsafe { if on { msg_send![&*s, registerAndReturnError: why] } else { msg_send![&*s, unregisterAndReturnError: why] } }
}
/// Opened right where it was downloaded, macOS runs a copy of it from a place that is gone the next time.
pub fn is_visiting() -> bool {
    let e = exe();
    e.contains("/AppTranslocation/") || e.starts_with("/Volumes/")
}

//! Its picture for people to send, on the way to site/snap.js.
use crate::with;
use gaga_core::png;
use gaga_core::portrait::Copied;
use std::cell::RefCell;

thread_local! {
    /// The file, and its address and length for the page to read.
    static FILE: RefCell<(Vec<u8>, [u32; 2])> = const { RefCell::new((Vec::new(), [0; 2])) };
}

/// Takes it, as a PNG file: address and length.
#[no_mangle]
pub extern "C" fn portrait() -> *const u32 {
    let file = png::write(&with(|s| s.pet.portrait(1.0)));
    FILE.with_borrow_mut(|f| {
        f.1 = [file.as_ptr() as usize as u32, file.len() as u32];
        f.0 = file;
        f.1.as_ptr()
    })
}

/// Where it went: 0 to the clipboard, 1 into a file, 2 nowhere.
#[no_mangle]
pub extern "C" fn copied(to: u32) {
    let to = [Copied::Clipboard, Copied::File, Copied::Nowhere][to.min(2) as usize];
    with(|s| s.pet.copied(to));
}

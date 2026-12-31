//! Puts a picture on the clipboard, or a line of words (`words`), for people to paste into a chat: as a PNG file, which keeps what is transparent, and as a TIFF
//! for older programs. We only ever write there, and only when somebody has chosen it from the menu; what others have put there is
//! not read.
use gaga_core::canvas::Canvas;
use gaga_core::png;
use objc2::AnyThread;
use objc2_app_kit::{NSImage, NSPasteboard, NSPasteboardTypePNG, NSPasteboardTypeString, NSPasteboardTypeTIFF};
use objc2_foundation::{NSData, NSString};

/// False: the clipboard would not take it. `words`: for places that take no pictures.
pub fn put(picture: &Canvas, words: Option<&str>) -> bool {
    let file = NSData::with_bytes(&png::write(picture));
    let board = NSPasteboard::generalPasteboard();
    board.clearContents();
    let done = unsafe { board.setData_forType(Some(&file), NSPasteboardTypePNG) };
    if let Some(t) = NSImage::initWithData(NSImage::alloc(), &file).and_then(|i| i.TIFFRepresentation()) {
        unsafe { board.setData_forType(Some(&t), NSPasteboardTypeTIFF) };
    }
    if let Some(w) = words {
        unsafe { board.setString_forType(&NSString::from_str(w), NSPasteboardTypeString) };
    }
    done
}

/// A link that it has written, for people to send on.
pub fn words(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let board = NSPasteboard::generalPasteboard();
    board.clearContents();
    unsafe { board.setString_forType(&NSString::from_str(text), NSPasteboardTypeString) }
}

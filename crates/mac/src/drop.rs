//! Words that people drop on the duck: the link of a friend, or its own slip. macOS hands them to us only
//! when they are let go here; the view in hear.rs passes on what it is told. They lie on a pasteboard of their own, that of this one drag:
//! the one that people copy to is not looked at.
//! Whatever they are, they go to `app::mailed` and nowhere else.
use crate::app;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSDragOperation, NSDraggingInfo, NSPasteboardTypeString, NSView};
use objc2_foundation::NSArray;

/// Until this is done we are not told of anything that is dragged about.
pub const READY: bool = true;
/// So many letters of it are looked at.
const MOST: usize = 4096;

/// Its plate has been hung up (`yes`), or taken down: from now on `body` takes words, or it does not any more.
pub fn watch(body: &NSView, yes: bool) {
    if yes {
        body.registerForDraggedTypes(&NSArray::from_slice(&[unsafe { NSPasteboardTypeString }]));
    } else {
        body.unregisterDraggedTypes();
    }
}

/// Something is dragged over the duck: would it take that? (Only words are told of at all; which ones they are nobody asks yet.)
pub fn enters(what: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
    if !what.draggingSourceOperationMask().contains(NSDragOperation::Copy) {
        return NSDragOperation::None;
    }
    app::nears(true);
    NSDragOperation::Copy
}
/// It has gone away again, or nothing came of it.
pub fn leaves() {
    app::nears(false);
}
/// It has been let go there. False: nothing for us.
pub fn lets(what: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
    let words = what.draggingPasteboard().stringForType(unsafe { NSPasteboardTypeString });
    let words: String = words.map_or(String::new(), |w| w.to_string().chars().take(MOST).collect());
    app::mailed(&words)
}

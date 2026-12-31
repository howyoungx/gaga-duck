//! Words that people drop on the duck: the link of a friend, or its own slip. Windows hands them to us only
//! when they are let go here.
//! Whatever they are, they go to `app::mailed` and nowhere else.
//!
//! Windows wants an `IDropTarget` for that: a table of functions. Ours stands in the program, is the same for ever, and keeps no count of
//! who holds it.
use crate::app;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::{E_NOINTERFACE, E_POINTER, HWND, POINTL, S_OK};
use windows_sys::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, STGMEDIUM, TYMED_HGLOBAL};
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows_sys::Win32::System::Ole::{OleInitialize, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop, CF_UNICODETEXT, DROPEFFECT_COPY, DROPEFFECT_NONE};

/// Until this is done we are not told of anything that is dragged about.
pub const READY: bool = true;
/// So many letters of it are looked at.
const MOST: usize = 4096;

/// Its plate has been hung up (`yes`), or taken down: from now on `body` takes words, or it does not any more. On the thread of the windows.
/// (Where Windows does not let us, nothing happens: the slip is still to be read on the page.)
pub fn watch(body: HWND, yes: bool) {
    thread_local!(static OPEN: bool = unsafe { OleInitialize(null()) } >= 0);
    if !yes {
        // (Before the first time there is nothing to take back.)
        unsafe { RevokeDragDrop(body) };
    } else if OPEN.with(|o| *o) {
        unsafe { RegisterDragDrop(body, &raw const TARGET as *mut c_void) };
    }
}

/// The first six of the functions that an `IDataObject` has: more of them are not called.
#[repr(C)]
struct Data {
    table: *const DataTable,
}
#[repr(C)]
struct DataTable {
    unknown: [usize; 3],
    get: unsafe extern "system" fn(*mut Data, *const FORMATETC, *mut STGMEDIUM) -> HRESULT,
    get_here: usize,
    query: unsafe extern "system" fn(*mut Data, *const FORMATETC) -> HRESULT,
}

#[repr(C)]
struct Target {
    table: &'static TargetTable,
}
#[repr(C)]
struct TargetTable {
    query: unsafe extern "system" fn(*mut Target, *const GUID, *mut *mut c_void) -> HRESULT,
    add: unsafe extern "system" fn(*mut Target) -> u32,
    release: unsafe extern "system" fn(*mut Target) -> u32,
    enter: unsafe extern "system" fn(*mut Target, *mut Data, u32, POINTL, *mut u32) -> HRESULT,
    over: unsafe extern "system" fn(*mut Target, u32, POINTL, *mut u32) -> HRESULT,
    leave: unsafe extern "system" fn(*mut Target) -> HRESULT,
    drop: unsafe extern "system" fn(*mut Target, *mut Data, u32, POINTL, *mut u32) -> HRESULT,
}
static TARGET: Target = Target { table: &TargetTable { query, add, release, enter, over, leave, drop } };
/// What is over us now has words in it.
static WORDS: AtomicBool = AtomicBool::new(false);

const UNKNOWN: GUID = GUID::from_u128(0x00000000_0000_0000_c000_000000000046);
const DROP_TARGET: GUID = GUID::from_u128(0x00000122_0000_0000_c000_000000000046);

unsafe extern "system" fn query(me: *mut Target, id: *const GUID, out: *mut *mut c_void) -> HRESULT {
    if id.is_null() || out.is_null() {
        return E_POINTER;
    }
    let same = |g: &GUID| ((*id).data1, (*id).data2, (*id).data3, (*id).data4) == (g.data1, g.data2, g.data3, g.data4);
    let ours = same(&UNKNOWN) || same(&DROP_TARGET);
    *out = if ours { me as *mut c_void } else { null_mut() };
    if ours { S_OK } else { E_NOINTERFACE }
}
unsafe extern "system" fn add(_: *mut Target) -> u32 {
    2
}
unsafe extern "system" fn release(_: *mut Target) -> u32 {
    1
}
/// What we ask for: words, in a piece of memory.
fn plain() -> FORMATETC {
    FORMATETC { cfFormat: CF_UNICODETEXT, ptd: null_mut(), dwAspect: DVASPECT_CONTENT, lindex: -1, tymed: TYMED_HGLOBAL as u32 }
}
/// Only what the other one allows, and only a copy: it must not take the words out of the text they come from.
unsafe fn effect(to: *mut u32, takes: bool) {
    if !to.is_null() {
        *to = if takes { *to & DROPEFFECT_COPY } else { DROPEFFECT_NONE };
    }
}
/// Whether there are words is all that is asked here; which ones, only when they are let go.
unsafe extern "system" fn enter(_: *mut Target, data: *mut Data, _: u32, _: POINTL, to: *mut u32) -> HRESULT {
    let words = !data.is_null() && ((*(*data).table).query)(data, &plain()) == S_OK;
    WORDS.store(words, Relaxed);
    effect(to, words);
    if words {
        app::nears(true);
    }
    S_OK
}
unsafe extern "system" fn over(_: *mut Target, _: u32, _: POINTL, to: *mut u32) -> HRESULT {
    effect(to, WORDS.load(Relaxed));
    S_OK
}
unsafe extern "system" fn leave(_: *mut Target) -> HRESULT {
    if WORDS.swap(false, Relaxed) {
        app::nears(false);
    }
    S_OK
}
unsafe extern "system" fn drop(_: *mut Target, data: *mut Data, _: u32, _: POINTL, to: *mut u32) -> HRESULT {
    let words = if WORDS.swap(false, Relaxed) { words(data) } else { None };
    effect(to, words.is_some());
    match words {
        Some(w) => {
            app::mailed(&w);
        }
        None => app::nears(false),
    }
    S_OK
}
/// The words themselves, as many of them as we look at. The memory they lie in is given back at once.
unsafe fn words(data: *mut Data) -> Option<String> {
    if data.is_null() {
        return None;
    }
    let mut medium: STGMEDIUM = std::mem::zeroed();
    if ((*(*data).table).get)(data, &plain(), &mut medium) != S_OK {
        return None;
    }
    let mut text = None;
    if medium.tymed == TYMED_HGLOBAL as u32 && !medium.u.hGlobal.is_null() {
        let memory = medium.u.hGlobal;
        let from = GlobalLock(memory) as *const u16;
        if !from.is_null() {
            let all = std::slice::from_raw_parts(from, (GlobalSize(memory) / 2).min(MOST));
            text = Some(String::from_utf16_lossy(all.split(|c| *c == 0).next().unwrap_or_default()));
            GlobalUnlock(memory);
        }
    }
    ReleaseStgMedium(&mut medium);
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::DV_E_FORMATETC;
    use windows_sys::Win32::System::Memory::{GlobalAlloc, GMEM_MOVEABLE};

    /// Something that is dragged: its table comes first, as in every one of them.
    #[repr(C)]
    struct Dragged {
        data: Data,
        words: Option<&'static str>,
        /// How often somebody has looked into it.
        read: u32,
    }
    unsafe extern "system" fn get(me: *mut Data, how: *const FORMATETC, to: *mut STGMEDIUM) -> HRESULT {
        let me = &mut *(me as *mut Dragged);
        me.read += 1;
        let Some(words) = me.words.filter(|_| (*how).cfFormat == CF_UNICODETEXT) else { return DV_E_FORMATETC };
        let all: Vec<u16> = words.encode_utf16().chain([0]).collect();
        let memory = GlobalAlloc(GMEM_MOVEABLE, all.len() * 2);
        std::ptr::copy_nonoverlapping(all.as_ptr(), GlobalLock(memory) as *mut u16, all.len());
        GlobalUnlock(memory);
        ((*to).tymed, (*to).u.hGlobal, (*to).pUnkForRelease) = (TYMED_HGLOBAL as u32, memory, null_mut());
        S_OK
    }
    unsafe extern "system" fn has(me: *mut Data, how: *const FORMATETC) -> HRESULT {
        if (*(me as *mut Dragged)).words.is_some() && (*how).cfFormat == CF_UNICODETEXT { S_OK } else { DV_E_FORMATETC }
    }
    static TABLE: DataTable = DataTable { unknown: [0; 3], get, get_here: 0, query: has };

    #[test]
    fn words_are_taken_only_when_they_are_let_go() {
        let me = &raw const TARGET as *mut Target;
        let at = POINTL { x: 0, y: 0 };
        for (words, takes) in [(Some("嘎 https://a.b/#v1.x"), true), (Some(""), true), (None, false)] {
            let mut d = Dragged { data: Data { table: &TABLE }, words, read: 0 };
            let data = &raw mut d as *mut Data;
            unsafe {
                // (Copy or move, says the other one: a move is never what we do.)
                let mut how = 3;
                (TARGET.table.enter)(me, data, 0, at, &mut how);
                assert_eq!((how, d.read), (takes as u32, 0));
                how = 3;
                (TARGET.table.over)(me, 0, at, &mut how);
                assert_eq!((how, d.read), (takes as u32, 0));
                assert_eq!(super::words(data).as_deref(), words);
                how = 3;
                (TARGET.table.drop)(me, data, 0, at, &mut how);
                assert_eq!(how, takes as u32);
                (TARGET.table.over)(me, 0, at, &mut how);
                assert_eq!(how, 0, "it has been let go, and is still taken");
                (TARGET.table.leave)(me);
            }
        }
    }
    #[test]
    fn a_whole_book_is_cut_off() {
        let long: &'static str = Box::leak("嘎".repeat(50_000).into_boxed_str());
        let mut d = Dragged { data: Data { table: &TABLE }, words: Some(long), read: 0 };
        assert_eq!(unsafe { super::words(&raw mut d as *mut Data) }.unwrap().chars().count(), MOST);
    }
    #[test]
    fn it_is_what_windows_asks_for() {
        let me = &raw const TARGET as *mut Target;
        let mut out = null_mut();
        assert_eq!(unsafe { (TARGET.table.query)(me, &DROP_TARGET, &mut out) }, S_OK);
        assert_eq!(out, me as *mut c_void);
        assert_eq!(unsafe { (TARGET.table.query)(me, &GUID::from_u128(7), &mut out) }, E_NOINTERFACE);
        assert!(out.is_null());
    }
}

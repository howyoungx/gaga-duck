//! Puts a picture on the clipboard, or a line of words (`words`), for people to paste into a chat. It lies there in two ways: as a PNG file, which
//! keeps what is transparent (browsers and Office take that), and as a plain picture on white for everybody else.
//! We only ever write there, and only when somebody has chosen it from the menu; what others have put there is not read.
use crate::wide;
use gaga_core::canvas::Canvas;
use gaga_core::png;
use std::ptr::copy_nonoverlapping;
use windows_sys::Win32::Foundation::{GlobalFree, HWND};
use windows_sys::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_RGB};
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Ole::{CF_DIB, CF_UNICODETEXT};
use windows_sys::Win32::System::Threading::Sleep;

/// `owner`: one of our windows. False: the clipboard would not take it.
pub fn put(owner: HWND, picture: &Canvas) -> bool {
    let (file, plain) = (png::write(picture), plain(picture));
    // The better one first: many programs take the first they know.
    write(owner, &[(unsafe { RegisterClipboardFormatW(wide("PNG").as_ptr()) }, &file), (CF_DIB as u32, &plain)])
}
/// A link that it has written, for people to send on.
pub fn words(owner: HWND, text: &str) -> bool {
    let text: Vec<u8> = wide(text).into_iter().flat_map(u16::to_le_bytes).collect();
    text.len() > 2 && write(owner, &[(CF_UNICODETEXT as u32, &text)])
}

/// The same thing in several ways. True: one of them lies there now.
fn write(owner: HWND, ways: &[(u32, &[u8])]) -> bool {
    unsafe {
        // Whoever else has it open is done in a moment.
        if !(0..10).any(|_| OpenClipboard(owner) != 0 || { Sleep(6); false }) {
            return false;
        }
        EmptyClipboard();
        let done = ways.iter().filter(|w| lay(w.0, w.1)).count();
        CloseClipboard();
        done > 0
    }
}

/// The clipboard keeps the memory if it takes it.
unsafe fn lay(format: u32, data: &[u8]) -> bool {
    let memory = GlobalAlloc(GMEM_MOVEABLE, data.len());
    let to = GlobalLock(memory);
    if to.is_null() {
        return false;
    }
    copy_nonoverlapping(data.as_ptr(), to as *mut u8, data.len());
    GlobalUnlock(memory);
    let taken = format != 0 && !SetClipboardData(format, memory).is_null();
    if !taken {
        GlobalFree(memory);
    }
    taken
}

/// A bitmap as Windows has always known it: a head, then blue, green and red of every pixel, the lowest row first. It
/// has no transparency, for programs that would show that black.
fn plain(c: &Canvas) -> Vec<u8> {
    let head = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: c.w as i32,
        biHeight: c.h as i32,
        biPlanes: 1,
        biBitCount: 24,
        biCompression: BI_RGB,
        ..Default::default()
    };
    let mut o = unsafe { std::slice::from_raw_parts(&head as *const _ as *const u8, size_of::<BITMAPINFOHEADER>()) }.to_vec();
    for row in c.px.chunks_exact(c.w).rev() {
        // Our colours are multiplied by how solid they are already: what is missing is the white behind.
        o.extend(row.iter().flat_map(|p| [2, 1, 0].map(|k| p[k].saturating_add(255 - p[3]))));
        // Rows are as long as whole numbers of four bytes.
        o.resize(o.len().next_multiple_of(4), 0);
    }
    o
}

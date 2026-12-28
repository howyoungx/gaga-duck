//! Where its memory comes from.
//!
//! A scene needs pictures and shapes by the megabyte, and is over after some seconds. Windows' own heap would keep their
//! places for the next ones, and they would count as ours for hours. So whatever is large gets pages of its own: they are
//! gone the moment it is let go.
use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr::{copy_nonoverlapping, null};
use windows_sys::Win32::System::Memory::{VirtualAlloc, VirtualFree, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE};

pub struct Heap;

/// From so many bytes on.
const LARGE: usize = 128 << 10;

// SAFETY: who had a piece is told by its size, and Rust says that again when it goes. Pages begin at multiples of 64 KB:
// no piece asks for more. (Not made part of every place that needs memory: there are thousands.)
unsafe impl GlobalAlloc for Heap {
    #[inline(never)]
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.size() < LARGE {
            return System.alloc(l);
        }
        VirtualAlloc(null(), l.size(), MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) as _
    }
    #[inline(never)]
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        // (New pages are empty.)
        if l.size() < LARGE { System.alloc_zeroed(l) } else { self.alloc(l) }
    }
    #[inline(never)]
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if l.size() < LARGE {
            System.dealloc(p, l);
        } else {
            VirtualFree(p as _, 0, MEM_RELEASE);
        }
    }
    #[inline(never)]
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if l.size().max(n) < LARGE {
            return System.realloc(p, l, n);
        }
        let to = self.alloc(Layout::from_size_align_unchecked(n, l.align()));
        if !to.is_null() {
            copy_nonoverlapping(p, to, l.size().min(n));
            self.dealloc(p, l);
        }
        to
    }
}

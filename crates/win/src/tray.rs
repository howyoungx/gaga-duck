//! The icon beside the clock: whatever becomes of the duck, there it can be found.
use std::mem::{size_of, zeroed};
use std::ptr::null;
use std::thread::JoinHandle;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Comes to our window when something is done to the icon: what, in the lower half of `lp`; where, in `wp`.
pub const TRAY: u32 = WM_APP + 1;
const NUMBER: u32 = 1;
/// Seconds after which it is looked whether the icon is still there. Some taskbars lose it without a word.
const LOOK: f64 = 60.0;

/// The icons in res/gaga.rc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Duck = 1,
    /// It is away from home.
    Nest = 2,
}

pub fn load(i: Icon, size: i32) -> HICON {
    unsafe { LoadImageW(GetModuleHandleW(null()), i as usize as *const u16, IMAGE_ICON, size, size, LR_DEFAULTCOLOR) as HICON }
}

fn data(hub: HWND) -> NOTIFYICONDATAW {
    let mut d: NOTIFYICONDATAW = unsafe { zeroed() };
    d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    d.hWnd = hub;
    d.uID = NUMBER;
    d
}

/// What the taskbar is to be told, on its way to the thread that does so.
struct Note(NOTIFYICONDATAW);
unsafe impl Send for Note {}

impl Note {
    /// True: the icon is there now, as it should be.
    fn tell(mut self) -> bool {
        unsafe {
            // A busy taskbar may say no and have done it all the same: then it can be changed.
            let ok = Shell_NotifyIconW(NIM_MODIFY, &self.0) != 0 || Shell_NotifyIconW(NIM_ADD, &self.0) != 0;
            if ok {
                self.0.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                Shell_NotifyIconW(NIM_SETVERSION, &self.0);
            }
            ok
        }
    }
}

pub struct Tray {
    hub: HWND,
    /// What it shows now. None: it is not there.
    shows: Option<(Icon, String, i32)>,
    look_at: f64,
    picture: HICON,
    /// Tells the taskbar just now. While people log in, that is busy itself, and may take seconds to answer: the duck
    /// does not stand still for it.
    telling: Option<JoinHandle<bool>>,
}

impl Tray {
    pub fn new(hub: HWND) -> Self {
        Tray { hub, shows: None, look_at: 0.0, picture: 0 as HICON, telling: None }
    }

    /// Asked every now and then: sees to it that the icon is there, with this picture and these words. Right after the
    /// start of the computer there may be no taskbar yet. `scale` is that of the main screen, where the taskbar is.
    pub fn keep(&mut self, t: f64, icon: Icon, tip: &str, scale: f32) {
        if self.telling.as_ref().is_some_and(|t| !t.is_finished()) {
            return;
        }
        if self.telling.take().is_some_and(|t| !t.join().unwrap_or(false)) {
            self.shows = None;
        }
        let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, (96.0 * scale) as u32) };
        if t < self.look_at && self.shows.as_ref().is_some_and(|s| s.0 == icon && s.1 == tip && s.2 == size) {
            return;
        }
        if self.shows.as_ref().is_none_or(|s| (s.0, s.2) != (icon, size)) {
            let old = std::mem::replace(&mut self.picture, load(icon, size));
            unsafe { DestroyIcon(old) };
        }
        let mut d = data(self.hub);
        d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
        d.uCallbackMessage = TRAY;
        d.hIcon = self.picture;
        let last = d.szTip.len() - 1;
        for (o, c) in d.szTip[..last].iter_mut().zip(tip.encode_utf16()) {
            *o = c;
        }
        let d = Note(d);
        self.telling = std::thread::Builder::new().stack_size(64 * 1024).spawn(move || d.tell()).ok();
        self.shows = self.telling.is_some().then(|| (icon, tip.to_string(), size));
        self.look_at = t + LOOK;
    }
    /// The taskbar has been started anew, and knows nothing of us.
    pub fn lost(&mut self) {
        self.shows = None;
    }
}

/// From any thread.
pub fn remove(hub: HWND) {
    unsafe { Shell_NotifyIconW(NIM_DELETE, &data(hub)) };
}

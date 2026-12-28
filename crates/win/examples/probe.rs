//! Plays the programs GAGA has to live with, and watches what it does. For tools/wine.sh and for a real Windows:
//!
//!   probe watch SECS          says when another window comes to the front, when the duck shows, hides or is moved
//!   probe full SECS [WAIT]    after WAIT seconds covers the whole main screen for SECS, and watches
//!   probe big SECS            a window that is only maximized, on a screen whose taskbar hides: no reason to go
//!   probe chat SECS           a film for SECS; in the middle of it a small window comes and takes the keyboard
//!   probe glass SECS          a layered window without any picture over everything, as graphics cards have: no reason
//!   probe tidy SECS           one that is in no taskbar and covers the desktop: no reason
//!   probe bury SECS           an ordinary window over the duck and all else, while somebody works elsewhere
//!   probe order               all windows that can be seen, from top to bottom
//!   probe shove               puts the duck's window elsewhere, as tools do that arrange windows
//!   probe dim                 gives the duck's window an opacity, as tools do that make windows transparent
//!   probe crash               makes GAGA fall over in a way Rust does not notice: the icon has to go with it
//!   probe lock SECS           keeps the mouse in a rectangle as games do, and says if anybody takes it away
//!   probe taskbar             tells everybody that the taskbar has been started anew
//!   probe freeze SECS         stops GAGA's main thread for a while: as if it had got stuck
//!   probe key CODE            presses a key (27 is Escape): under Wine those of the X server miss windows nobody sees
//!   probe leap [TIMES]        sets the pointer onto the duck from far away, and says how often it is still an arrow there.
//!                             Wine tells the duck of the new place too early to see that go wrong: there, take a
//!                             picture of the last three seconds, and look for a hand
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let a: Vec<String> = std::env::args().skip(1).collect();
    let secs = |i: usize, or: f64| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(or);
    unsafe {
        match a.first().map_or("", |s| s.as_str()) {
            "watch" => win::watch(secs(1, 10.0), &[]),
            "full" => win::full(secs(1, 5.0), secs(2, 0.0)),
            "big" => win::big(secs(1, 5.0)),
            "chat" => win::chat(secs(1, 8.0)),
            "glass" => win::over(secs(1, 5.0), WS_EX_LAYERED | WS_EX_TOPMOST),
            "tidy" => win::over(secs(1, 5.0), WS_EX_TOOLWINDOW),
            "bury" => win::over(secs(1, 5.0), WS_EX_TOPMOST | WS_EX_NOACTIVATE),
            "order" => win::order(),
            "shove" => win::shove(),
            "dim" => win::dim(),
            "crash" => win::crash(),
            "lock" => win::lock(secs(1, 60.0)),
            "taskbar" => win::taskbar(),
            "freeze" => win::freeze(secs(1, 10.0)),
            "key" => win::key(secs(1, 27.0) as u16),
            "leap" => win::leap(secs(1, 10.0) as u32),
            _ => println!("probe watch|full|big|chat|glass|tidy|bury|order|shove|dim|crash|lock|taskbar|freeze|key|leap"),
        }
    }
}

#[cfg(windows)]
mod win {
    use std::mem::zeroed;
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::*;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
    unsafe fn name(h: HWND) -> String {
        let (mut c, mut t) = ([0u16; 64], [0u16; 64]);
        let n = GetClassNameW(h, c.as_mut_ptr(), 64).max(0) as usize;
        let m = GetWindowTextW(h, t.as_mut_ptr(), 64).max(0) as usize;
        format!("{} \"{}\"", String::from_utf16_lossy(&c[..n]), String::from_utf16_lossy(&t[..m]))
    }
    /// The window with the duck itself; the other one with its hearts belongs to it.
    unsafe fn duck() -> HWND {
        let mut h = null_mut();
        loop {
            h = FindWindowExW(null_mut(), h, wide("GAGA.picture").as_ptr(), null());
            if h.is_null() || GetWindow(h, GW_OWNER).is_null() {
                return h;
            }
        }
    }
    unsafe fn pump() {
        let mut m: MSG = zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }

    /// `then`: things to do meanwhile, each at its second.
    pub unsafe fn watch(secs: f64, then: &[(f64, &dyn Fn())]) {
        let t0 = Instant::now();
        let (mut front, mut shows, mut at, mut clip): (HWND, bool, RECT, RECT) = (null_mut(), false, zeroed(), zeroed());
        let mut done = 0;
        let mut moves = 0;
        while t0.elapsed().as_secs_f64() < secs {
            let t = t0.elapsed().as_secs_f64();
            if let Some((_, f)) = then.get(done).filter(|d| t >= d.0) {
                f();
                done += 1;
            }
            pump();
            let f = GetForegroundWindow();
            if f != front {
                front = f;
                println!("{t:7.3}  in front: {}", name(f));
            }
            let d = duck();
            let s = !d.is_null() && IsWindowVisible(d) != 0;
            if s != shows {
                shows = s;
                println!("{t:7.3}  the duck {}", if s { "shows" } else { "is gone" });
            }
            let mut r: RECT = zeroed();
            GetWindowRect(d, &mut r);
            if s && (r.left, r.top, r.right, r.bottom) != (at.left, at.top, at.right, at.bottom) {
                moves += 1;
                at = r;
            }
            GetClipCursor(&mut r);
            if (r.left, r.top, r.right, r.bottom) != (clip.left, clip.top, clip.right, clip.bottom) {
                clip = r;
                println!("{t:7.3}  the mouse may go to {},{} .. {},{}", r.left, r.top, r.right, r.bottom);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        println!("{secs:7.3}  end. Its window was moved or resized {moves} times, now {},{} .. {},{}", at.left, at.top, at.right, at.bottom);
    }

    unsafe extern "system" fn plain(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        DefWindowProcW(h, m, w, l)
    }
    unsafe fn window(ex: u32, style: u32, x: i32, y: i32, w: i32, h: i32) -> HWND {
        let (class, inst) = (wide("probe"), GetModuleHandleW(null()));
        let mut c: WNDCLASSW = zeroed();
        c.lpfnWndProc = Some(plain);
        c.hInstance = inst;
        c.lpszClassName = class.as_ptr();
        c.hbrBackground = CreateSolidBrush(0x0050_3010);
        c.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        RegisterClassW(&c);
        CreateWindowExW(ex, class.as_ptr(), wide("probe").as_ptr(), style, x, y, w, h, null_mut(), null_mut(), inst, null())
    }
    unsafe fn whole(ex: u32) -> HWND {
        window(ex, WS_POPUP, 0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
    }
    pub unsafe fn chat(secs: f64) {
        let (film, chat) = (whole(0), window(WS_EX_TOPMOST, WS_OVERLAPPEDWINDOW, 60, 60, 420, 300));
        let up = || {
            println!("         -- the film begins");
            ShowWindow(film, SW_SHOW);
            SetForegroundWindow(film);
        };
        let ring = || {
            println!("         -- a message comes, and is answered");
            ShowWindow(chat, SW_SHOW);
            SetForegroundWindow(chat);
        };
        let down = || {
            println!("         -- both end");
            ShowWindow(chat, SW_HIDE);
            ShowWindow(film, SW_HIDE);
        };
        watch(secs + 5.0, &[(0.0, &up), (secs * 0.3, &ring), (secs, &down)]);
    }
    /// Never takes the keyboard.
    pub unsafe fn over(secs: f64, ex: u32) {
        let h = whole(ex);
        let up = || {
            println!("         -- it comes up");
            // First in front of the others of its kind: the duck is one of them.
            SetWindowPos(h, if ex & WS_EX_TOPMOST != 0 { HWND_TOPMOST } else { null_mut() }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        };
        let down = || {
            println!("         -- it goes");
            ShowWindow(h, SW_HIDE);
        };
        watch(secs + 4.0, &[(1.0, &up), (1.0 + secs, &down)]);
    }
    pub unsafe fn order() {
        let mut h = GetTopWindow(null_mut());
        while !h.is_null() {
            if IsWindowVisible(h) != 0 {
                let mut r: RECT = zeroed();
                GetWindowRect(h, &mut r);
                println!("{:08x}  {},{} .. {},{}  {}", GetWindowLongW(h, GWL_EXSTYLE), r.left, r.top, r.right, r.bottom, name(h));
            }
            h = GetWindow(h, GW_HWNDNEXT);
        }
    }
    pub unsafe fn shove() {
        let (h, mut r): (HWND, RECT) = (duck(), zeroed());
        GetWindowRect(h, &mut r);
        SetWindowPos(h, null_mut(), 30, 90, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        let t0 = Instant::now();
        loop {
            let mut n: RECT = zeroed();
            GetWindowRect(h, &mut n);
            if (n.left - r.left).abs() < 40 && (n.top - r.top).abs() < 40 {
                return println!("back after {:.2} s", t0.elapsed().as_secs_f64());
            }
            if t0.elapsed().as_secs_f64() > 6.0 {
                return println!("still at {},{} instead of {},{}", n.left, n.top, r.left, r.top);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    pub unsafe fn dim() {
        println!("done: {}", SetLayeredWindowAttributes(duck(), 0, 200, LWA_ALPHA) != 0);
    }
    pub unsafe fn crash() {
        let mut pid = 0;
        GetWindowThreadProcessId(duck(), &mut pid);
        let p = OpenProcess(PROCESS_CREATE_THREAD | PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE, 0, pid);
        // Nothing can run at this address.
        let nowhere: LPTHREAD_START_ROUTINE = std::mem::transmute(0x10usize);
        println!("started: {}", !CreateRemoteThread(p, null(), 0, nowhere, null(), 0, null_mut()).is_null());
    }
    pub unsafe fn full(secs: f64, wait: f64) {
        let h = whole(0);
        let up = || {
            println!("         -- full screen begins");
            ShowWindow(h, SW_SHOW);
            SetForegroundWindow(h);
        };
        let down = || {
            println!("         -- and ends");
            ShowWindow(h, SW_HIDE);
        };
        watch(wait + secs + 6.0, &[(wait, &up), (wait + secs, &down)]);
    }
    pub unsafe fn big(secs: f64) {
        let h = window(0, WS_OVERLAPPEDWINDOW, 100, 100, 500, 400);
        let up = || {
            ShowWindow(h, SW_SHOWMAXIMIZED);
            SetForegroundWindow(h);
        };
        watch(secs, &[(0.0, &up)]);
    }
    pub unsafe fn lock(secs: f64) {
        // One that begins in the corner of the screen and one that does not: some have trouble with one of them only.
        let all = [RECT { left: 0, top: 0, right: 700, bottom: 500 }, RECT { left: 200, top: 150, right: 900, bottom: 700 }];
        let h = window(0, WS_OVERLAPPEDWINDOW | WS_VISIBLE, 0, 0, 900, 500);
        SetForegroundWindow(h);
        for want in all {
            ClipCursor(&want);
            let (t0, mut lost) = (Instant::now(), 0);
            while t0.elapsed().as_secs_f64() < secs / 2.0 {
                pump();
                let mut r: RECT = zeroed();
                GetClipCursor(&mut r);
                if (r.left, r.top, r.right, r.bottom) != (want.left, want.top, want.right, want.bottom) {
                    lost += 1;
                    println!("{:7.3}  taken away: {},{} .. {},{}", t0.elapsed().as_secs_f64(), r.left, r.top, r.right, r.bottom);
                    ClipCursor(&want);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            println!("{},{} .. {},{}: taken away {lost} times", want.left, want.top, want.right, want.bottom);
        }
        ClipCursor(null());
    }
    pub unsafe fn taskbar() {
        let m = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        PostMessageW(HWND_BROADCAST, m, 0, 0);
        println!("said so");
    }
    pub unsafe fn freeze(secs: f64) {
        let h = FindWindowW(wide("GAGA.duck").as_ptr(), null());
        let t = OpenThread(THREAD_SUSPEND_RESUME, 0, GetWindowThreadProcessId(h, null_mut()));
        println!("stopped: {}", SuspendThread(t) as i32 >= 0);
        std::thread::sleep(Duration::from_secs_f64(secs));
        ResumeThread(t);
    }
    pub unsafe fn key(code: u16) {
        for flags in [0, KEYEVENTF_KEYUP] {
            let ki = KEYBDINPUT { wVk: code, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 };
            SendInput(1, &INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }, std::mem::size_of::<INPUT>() as i32);
        }
    }
    pub unsafe fn leap(times: u32) {
        let own = window(0, WS_OVERLAPPEDWINDOW, 40, 40, 300, 200);
        ShowWindow(own, SW_SHOWNOACTIVATE);
        let rest = |secs: f64| {
            let t0 = Instant::now();
            while t0.elapsed().as_secs_f64() < secs {
                pump();
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        let away = || {
            SetCursorPos(120, 140);
            rest(0.3);
        };
        let onto = || {
            let mut r: RECT = zeroed();
            GetWindowRect(duck(), &mut r);
            SetCursorPos((r.left + r.right) / 2, (r.top + r.bottom) / 2);
            rest(0.3);
        };
        let mut arrows = 0;
        for _ in 0..times {
            away();
            onto();
            let mut i: CURSORINFO = zeroed();
            i.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
            GetCursorInfo(&mut i);
            arrows += (i.hCursor == LoadCursorW(null_mut(), IDC_ARROW)) as u32;
        }
        println!("still an arrow {arrows} of {times} times");
        // While we have the mouse, the duck hears nothing of where it goes. The last thing it knows is the old place, when
        // it is asked which pointer to show.
        away();
        PostMessageW(duck(), WM_NULL, 0, 0);
        SetForegroundWindow(own);
        SetCapture(own);
        onto();
        SendMessageTimeoutW(duck(), WM_SETCURSOR, duck() as usize, (HTCLIENT | WM_MOUSEMOVE << 16) as isize, SMTO_NORMAL, 1000, null_mut());
        println!("asked before it knows: there should be a hand now");
        rest(3.0);
    }
}

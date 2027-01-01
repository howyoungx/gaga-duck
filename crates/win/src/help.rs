//! A few words to people, in windows made by Windows.
use crate::screens::{beside, Rect};
use crate::tray::{load, Icon};
use crate::wide;
use std::mem::{size_of, transmute, zeroed};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::core::{w, BOOL, HRESULT};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub struct Page {
    title: &'static str,
    heading: &'static str,
    text: &'static str,
    foot: &'static str,
    open: AtomicBool,
}

/// How to play with it, in the words of docs/使用说明.txt. Whatever is new in the menu gets its line here, too. (A test in main.rs asks for
/// it.)
pub static PLAY: Page = Page {
    title: "GAGA 怎么玩",
    heading: "浑身都软，就嘴硬。",
    text: "捏它：按住身上哪儿都行，拉一拉，松手。\n\
           揉它：按住不放，来回蹭。\n\
           搬家：再拉远一点，整只拎起来，放哪儿它就住哪儿，只有太高的地方它不住。\n\
           拎太高：在屏幕上半截松手，它得自己想办法下来：呆毛直升机、跳伞、滑雪、坐电梯。\n\
           躲猫猫：放到屏幕最左或最右，它会躲起来，点一下就回来。\n\
           瞪眼：鼠标停在它脸上别动，看谁先撑不住。倒挂：拎到屏幕最上边放手，再拉它的呆毛。\n\
           咬钩：鼠标在它嘴边慢慢晃，它一口叼住，挂在箭头上。颠鸭子：拎起来松手，掉下来时点它一下，它就弹上去。\n\
           绕晕它：鼠标绕着它快快画两圈。整点报时：有的整点它嘎几声，总是多一声或少一声。\n\
           喂它、陪它玩：在它身上点右键。\n\
           换装：右键「它的抽屉」的「换装」里挑一样，戴上就一直戴着。\n\
           跳绳：点一下，跳一下。接零食：鼠标到哪，它跑到哪。\n\
           拔河：按住木环往外拉，趁它换气那一下。\n\
           健身：按住杠铃往下压，松手，它举一下。读书：它念，你翻页。\n\
           学骑车：拖车尾的圆球推它走。放不放手，随你。\n\
           一起玩：捉迷藏、洗澡、画肚皮，不想选就点「随便，你挑」。不伸手它自己也演得完，伸手才好玩。\n\
           上班：在右键「学本事」里。它举条子，你盖章，它是来请假的。\n\
           打年糕：它跳在半空时，点一下面团翻面。举个牌：去吃饭、去开会，选一块，它替你站着，还能复制成图片。\n\
           唱歌：鼠标举多高它长多长，手机上下滑。\n\
           打气：点气泵把手，再按它鼓起来的地方。三只碗：点碗猜豆子。猜不着，捏它的脸。\n\
           证件照：点快门拍四张，挑一张能复制。上学：在右键「学本事」里。点桌前的纸片，给它递答案。\n\
           挂门牌：在右键「串门」里。拨两格转轮，点小锤子钉上。\n\
           来客人：右键「串门」里喊邻居来。想清静，点叉就送客。\n\
           串门：点「叫它去串门」，把链接贴给朋友。朋友的回条，拖到它身上就收到。\n\
           它顶嘴：嘴上说不去，脚已经去了。不爱听，「设置」里的「嘴硬」选「从不」。\n\
           它闹别扭：摸头摸久一点再松手，或者连着捏几下忽然停住，看它干什么。\n\
           夜里十点半它自己上床。想早想晚，右键「设置」里的「几点睡」。\n\
           夜里它睡着了挡着你：拽它、拽床板都行，整张床跟着走。\n\
           想先看看：右键「设置」里的「时光机」，上床、离家、跨年，点一下就演。\n\n\
           它要是闷闷的：捏两下，或者陪它坐会儿，会慢慢好。\n\
           每天理它一下，它就不会走。背起包往外走了，碰一下也留得住。\n\
           真走了，也只是去芦苇塘散心，信上写的时间之前一定回来，关着电脑也算。\n\
           它不会死，也不会怪你。\n\n\
           嫌它碍事：右键，点「隐藏」。\n\
           想它了：点右下角的鸭子头（可能收在小箭头里），或者再双击一次 GAGA.exe。\n\
           让它走：右键，点「退出」。\n\
           换新的：双击新的 GAGA.exe，旧的自己让位，它记得的事都在。\n\n\
           你全屏看片、打游戏的时候，它自己会躲开，完了再回来。",
    foot: "它不联网，不看你在按什么，不会偷偷跟着电脑启动。\n\n\
           它的低落是个故事。要是你自己心里也一直下雨，可以打 12356，全国统一的心理援助热线。",
    open: AtomicBool::new(false),
};

pub static ZIP: Page = Page {
    title: "GAGA",
    heading: "先把它从压缩包里抱出来",
    text: "现在的 GAGA.exe 是从压缩包里直接打开的，系统过几天会把这个位置清掉，下次开机就找不到它了。\n\n\
           把 GAGA.exe 解压到一个固定的地方（比如桌面），从那里打开，再勾「开机时叫我」就行。",
    foot: "",
    open: AtomicBool::new(false),
};

/// Shows a page and returns at once: it is on a thread of its own, so that the duck goes on. It leaves the view on
/// the duck free.
pub fn open(page: &'static Page, duck: Rect) {
    if page.open.swap(true, Ordering::AcqRel) {
        // It is there already, perhaps under other windows. (All dialogs of Windows are of this class.)
        unsafe {
            let h = FindWindowW(w!("#32770"), wide(page.title).as_ptr());
            if !h.is_null() {
                SetForegroundWindow(h);
            }
        }
        return;
    }
    let made = std::thread::Builder::new().spawn(move || {
        if !unsafe { dialog(page, duck) } {
            let foot = if page.foot.is_empty() { String::new() } else { format!("\n\n{}", page.foot) };
            let text = wide(&format!("{}\n\n{}{foot}", page.heading, page.text));
            unsafe { MessageBoxW(null_mut(), text.as_ptr(), wide(page.title).as_ptr(), MB_OK | MB_SETFOREGROUND) };
        }
        page.open.store(false, Ordering::Release);
    });
    if made.is_err() {
        page.open.store(false, Ordering::Release);
    }
}

/// The nicer one. It is looked up instead of imported: where it is missing, the program must start all the same.
unsafe fn dialog(page: &Page, duck: Rect) -> bool {
    type Show = unsafe extern "system" fn(*const TASKDIALOGCONFIG, *mut i32, *mut i32, *mut BOOL) -> HRESULT;
    let dll = LoadLibraryW(wide("comctl32.dll").as_ptr());
    if dll.is_null() {
        return false;
    }
    let Some(show) = GetProcAddress(dll, c"TaskDialogIndirect".as_ptr() as _) else { return false };
    let show: Show = transmute(show);
    let (title, heading, text, foot) = (wide(page.title), wide(page.heading), wide(page.text), wide(page.foot));
    let mut c: TASKDIALOGCONFIG = zeroed();
    c.cbSize = size_of::<TASKDIALOGCONFIG>() as u32;
    c.dwFlags = TDF_USE_HICON_MAIN | TDF_ALLOW_DIALOG_CANCELLATION;
    c.pszWindowTitle = title.as_ptr();
    c.Anonymous1.hMainIcon = load(Icon::Duck, GetSystemMetrics(SM_CXICON));
    c.pszMainInstruction = heading.as_ptr();
    c.pszContent = text.as_ptr();
    if !page.foot.is_empty() {
        c.pszFooter = foot.as_ptr();
    }
    // In dialog units, a quarter of a letter each: lines of about 30 Chinese letters. Longer ones are broken by hand
    // above: Wine loses words when a comma would begin the next line.
    c.cxWidth = 260;
    c.pfCallback = Some(aside);
    c.lpCallbackData = &duck as *const Rect as isize;
    show(&c, null_mut(), null_mut(), null_mut()) == S_OK
}

/// Windows puts a page in the middle of the screen. That is also where a duck stands that has just been called.
unsafe extern "system" fn aside(page: HWND, what: u32, _: WPARAM, _: LPARAM, duck: isize) -> HRESULT {
    if what == TDN_CREATED as u32 {
        let duck = &*(duck as *const Rect);
        let (mut r, mut i): (RECT, MONITORINFO) = (zeroed(), zeroed());
        i.cbSize = size_of::<MONITORINFO>() as u32;
        GetWindowRect(page, &mut r);
        GetMonitorInfoW(MonitorFromWindow(page, MONITOR_DEFAULTTONEAREST), &mut i);
        let r = Rect::from(r);
        if r.meets(duck) {
            SetWindowPos(page, null_mut(), beside(r.w(), duck, &i.rcWork.into()), r.t, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
    S_OK
}

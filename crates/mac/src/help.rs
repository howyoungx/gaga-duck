//! A few words to people, in a window of their own.
use crate::hear::Hub;
use crate::look;
use crate::screens::{beside, Rect};
use crate::{app, desk};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{NSPoint, NSRange, NSRect, NSSize, NSString};
use std::cell::RefCell;

pub struct Page {
    title: &'static str,
    heading: &'static str,
    text: &'static str,
    foot: &'static str,
    /// In points.
    size: (f64, f64),
}

/// How to play with it, in the words of the page in crates/win/src/help.rs. Whatever is new in the menu gets its line here, too.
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
           喂它、陪它玩：在它身上点右键。触控板用两根手指点一下，按住 Control 再点也行。\n\
           换装：右键「它的抽屉」的「换装」里挑一样，戴上就一直戴着。\n\
           跳绳：点一下，跳一下。接零食：鼠标到哪，它跑到哪。\n\
           拔河：按住木环往外拉，趁它换气那一下。\n\
           健身：按住杠铃往下压，松手，它举一下。读书：它念，你翻页。\n\
           学骑车：拖车尾的圆球推它走。放不放手，随你。\n\
           一起玩：捉迷藏、洗澡、画肚皮，不想选就点「随便，你挑」。不伸手它自己也演得完，伸手才好玩。\n\
           上班：在右键「学本事」里。它举条子，你盖章，它是来请假的。\n\
           打年糕：它跳在半空时，点一下面团翻面。举个牌：去吃饭、去开会，选一块，它替你站着，还能复制成图片。\n\
           唱歌：鼠标举多高它长多长。\n\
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
           它住在程序坞上面，程序坞里没有它的图标。\n\
           嫌它碍事：右键，点「隐藏」。\n\
           想它了：点屏幕最上面菜单栏里的鸭子头，或者在访达里再双击一次 GAGA。\n\
           让它走：右键，点「退出」。\n\
           换新的：双击新的 GAGA，旧的自己让位，它记得的事都在。\n\
           彻底搬走：先退出，把 GAGA 拖进废纸篓，再把 资源库/Application Support 里的 GAGA 文件夹删掉。\n\n\
           你全屏看片、打游戏的时候，它自己会躲开，完了再回来。",
    foot: "它不联网，不看你在按什么，也不跟你要任何权限，不会偷偷跟着电脑启动。\n\n\
           它的低落是个故事。要是你自己心里也一直下雨，可以打 12356，全国统一的心理援助热线。",
    size: (520.0, 640.0),
};

pub static ZIP: Page = Page {
    title: "GAGA",
    heading: "先把它搬进「应用程序」",
    text: "现在的 GAGA 是在下载的地方直接打开的，系统给它安排的是个临时住处，下次开机就找不到它了。\n\n\
           先右键点它，选「退出」。再在访达里把 GAGA 拖进「应用程序」文件夹，从那里打开，然后勾「开机时叫我」就行。",
    foot: "",
    size: (420.0, 260.0),
};

thread_local! {
    /// The window that is open, whose page it shows, and the program people were in before.
    static OPEN: RefCell<Option<(Retained<NSWindow>, &'static str, Option<Retained<NSRunningApplication>>)>> = const { RefCell::new(None) };
}

/// Shows a page beside the duck.
pub fn open(page: &'static Page, duck: Rect, hub: &Hub, mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    let there = OPEN.with_borrow(|o| o.as_ref().map(|o| (o.0.clone(), o.1)));
    if let Some((w, title)) = there {
        if title == page.title {
            come(&app);
            w.makeKeyAndOrderFront(None);
            return;
        }
        w.close();
    }
    let before = look::front().filter(|a| a.processIdentifier() != std::process::id() as i32);
    let (wide, high) = page.size;
    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(wide, high));
    let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Resizable;
    let w = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), frame, style, NSBackingStoreType::Buffered, false) };
    // It belongs to us, not to itself.
    unsafe { w.setReleasedWhenClosed(false) };
    w.setTitle(&NSString::from_str(page.title));
    w.setDelegate(Some(ProtocolObject::from_ref(hub)));
    let scroll = NSTextView::scrollableTextView(mtm);
    if let Some(text) = scroll.documentView().and_then(|v| v.downcast::<NSTextView>().ok()) {
        let foot = if page.foot.is_empty() { String::new() } else { format!("\n\n{}", page.foot) };
        text.setString(&NSString::from_str(&format!("{}\n\n{}{foot}", page.heading, page.text)));
        text.setEditable(false);
        text.setTextContainerInset(NSSize::new(18.0, 18.0));
        text.setFont(Some(&NSFont::systemFontOfSize(13.5)));
        text.setTextColor(Some(&NSColor::labelColor()));
        let heading = NSRange::new(0, page.heading.encode_utf16().count());
        text.setFont_range(&NSFont::boldSystemFontOfSize(18.0), heading);
        text.scrollRangeToVisible(NSRange::new(0, 0));
    }
    w.setContentView(Some(&scroll));
    w.center();
    // In the middle of the screen the duck may stand that has just been called.
    if let Some(s) = w.screen() {
        let (r, free) = (desk::rect(w.frame()), desk::rect(s.visibleFrame()));
        if r.meets(&duck) && duck.meets(&free) {
            let l = beside(r.w(), &duck, &free);
            w.setFrameOrigin(desk::frame(Rect::new(l, r.t, l + r.w(), r.b)).origin);
        }
    }
    come(&app);
    w.makeKeyAndOrderFront(None);
    OPEN.set(Some((w, page.title, before)));
}

/// A page to read is in front, unlike the duck.
#[allow(deprecated)]
fn come(app: &NSApplication) {
    app.activateIgnoringOtherApps(true);
}

/// It was closed: back to where people were.
pub fn closed() {
    let Some((w, _, before)) = OPEN.take() else { return };
    // Its end comes when AppKit has done with it, not while it is closing.
    app::later(w);
    if let Some(b) = before {
        b.activateWithOptions(NSApplicationActivationOptions::empty());
    }
}

//! GAGA on the Windows desktop. The duck itself is gaga-core; here is what stands between it and Windows.
//!
//! app.rs runs it. window.rs shows the pictures, paw.rs the hand that points, sound.rs and mixer.rs play the sounds.
//! scene.rs knows when to keep out of the way, screens.rs where there is room. tray.rs, popup.rs (with panel.rs, its
//! looks) and help.rs are for people. store.rs keeps what the duck remembers, one.rs and startup.rs are about starting. clip.rs puts its picture on
//! the clipboard. claw.rs is for other programs that call it, drop.rs for words that people drop on it. heap.rs is where its memory comes from, measure.rs tells what all of that costs.
#![windows_subsystem = "windows"]
// Elsewhere only the rules are built, for their tests.
#![cfg_attr(not(windows), allow(dead_code))]

mod claw;
mod measure;
mod mixer;
mod one;
mod panel;
mod paw;
mod scene;
mod screens;
mod startup;
mod store;
mod window;

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod clip;
#[cfg(windows)]
mod drop;
#[cfg(windows)]
mod heap;
#[cfg(windows)]
mod help;
#[cfg(windows)]
mod popup;
#[cfg(windows)]
mod sound;
#[cfg(windows)]
mod tray;

#[cfg(windows)]
#[global_allocator]
static HEAP: heap::Heap = heap::Heap;

/// As Windows wants its texts.
#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn main() {
    #[cfg(windows)]
    if claw::called() {
        // Another program talks to the duck through this one: no window, and it does not take the place of the one that is there.
        claw::serve(&app::folder());
    } else if one::claim() {
        app::run();
    }
    #[cfg(not(windows))]
    println!("GAGA lives on Windows: build with --target x86_64-pc-windows-gnullvm");
}

#[cfg(test)]
mod tests {
    use gaga_core::acts::together::DEEDS;

    /// Whatever they can do together, and the rest of the menu that nobody understands by its name alone, has a line on the page that says
    /// how it goes.
    #[test]
    fn the_page_explains_the_menu() {
        // (The page itself is only built for Windows.)
        let all = include_str!("help.rs");
        let page = &all[all.find("static PLAY").unwrap()..all.find("static ZIP").unwrap()];
        for name in DEEDS.iter().map(|d| d.menu).chain(["跳绳", "接零食", "一起做", "举个牌", "嘴硬", "闹别扭", "几点睡", "时光机", "隐藏", "退出"]) {
            assert!(page.contains(name), "not a word about {name}");
        }
    }
}

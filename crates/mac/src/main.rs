//! GAGA on the desktop of a Mac. The duck itself is gaga-core; here is what stands between it and macOS.
//!
//! app.rs runs it. hear.rs is what macOS talks to. desk.rs turns its places into ours, layer.rs shows the pictures, look.rs
//! knows when to keep out of the way, menu.rs, tray.rs and help.rs are for people (popup.rs and sheets.rs: the menu as we draw it), sound.rs plays the sounds. one.rs and
//! startup.rs are about starting, clip.rs puts its picture on the clipboard, paw.rs is the hand that points. mirror.rs lets it
//! photograph itself, for computers nobody sits at. drop.rs is for words that people drop on it.
//!
//! The rules that have nothing to do with either system stand in crates/win, and are the same files here.
#![cfg_attr(target_os = "macos", allow(clippy::duplicate_mod))]

#[cfg(target_os = "macos")]
mod app;
#[cfg(target_os = "macos")]
mod clip;
#[cfg(target_os = "macos")]
mod desk;
#[cfg(target_os = "macos")]
mod drop;
#[cfg(target_os = "macos")]
mod hear;
#[cfg(target_os = "macos")]
mod help;
#[cfg(target_os = "macos")]
mod layer;
#[cfg(target_os = "macos")]
mod look;
#[cfg(target_os = "macos")]
mod menu;
#[cfg(target_os = "macos")]
mod mirror;
#[cfg(target_os = "macos")]
mod one;
#[cfg(target_os = "macos")]
mod paw;
#[cfg(target_os = "macos")]
mod popup;
#[cfg(target_os = "macos")]
mod sheets;
#[cfg(target_os = "macos")]
mod sound;
#[cfg(target_os = "macos")]
mod startup;
#[cfg(target_os = "macos")]
mod tray;

#[cfg(target_os = "macos")]
#[path = "../../win/src/claw.rs"]
mod claw;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../../win/src/mixer.rs"]
mod mixer;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../../win/src/one.rs"]
mod first;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../../win/src/paw.rs"]
mod hand;
#[cfg(target_os = "macos")]
#[path = "../../win/src/panel.rs"]
mod panel;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../../win/src/scene.rs"]
mod scene;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../../win/src/screens.rs"]
mod screens;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../../win/src/store.rs"]
mod store;
#[cfg(target_os = "macos")]
#[allow(dead_code)]
#[path = "../../win/src/window.rs"]
mod window;

fn main() {
    #[cfg(target_os = "macos")]
    if claw::called() {
        // Another program talks to the duck through this one: no window, and it does not take the place of the one that is there.
        claw::serve(&app::folder());
    } else {
        app::run();
    }
    #[cfg(not(target_os = "macos"))]
    println!("This GAGA lives on a Mac: tools/mac.sh builds it there");
}

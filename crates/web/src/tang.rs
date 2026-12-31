//! The pond that friends share (core/src/town/tang/), on the way to site/tang.js. It has a program of its own there: no `Shell`, no duck of
//! ours. Places are pixels of the page, times are milliseconds as the server counts them.
use crate::{read, NOW};
use gaga_core::canvas::{unpremultiply, Px};
use gaga_core::glam::Vec2;
use gaga_core::synth::Cue;
use gaga_core::town::tang::{Tang, Under, View, ALL};
use std::cell::RefCell;

struct Pond {
    tang: Tang,
    heard: Vec<f64>,
    told: [i32; 11],
    cues: Vec<Cue>,
    cue: [f32; 12],
    seen: [[f32; 9]; ALL],
    line: [f32; 52],
    roped: [f32; 5],
    px: Vec<Px>,
    drawn: [i32; 4],
    under: [i32; 2],
    text: String,
    span: [u32; 2],
}

thread_local!(static POND: RefCell<Option<Pond>> = const { RefCell::new(None) });

fn with<R>(f: impl FnOnce(&mut Pond) -> R) -> Option<R> {
    POND.with_borrow_mut(|p| p.as_mut().map(f))
}
/// Null: there is no pond, or nothing to tell.
fn at<T>(a: Option<*const T>) -> *const T {
    a.unwrap_or(std::ptr::null())
}

/// Comes first, after `clock`. The letter: what the duck on people's own page remembers (empty: they have none). Takes some tens of milliseconds.
#[no_mangle]
pub extern "C" fn tang_open(dice: u32) {
    let tang = Tang::new(&read(), dice as u64, NOW.get());
    POND.set(Some(Pond {
        tang, heard: Vec::new(), told: [0; 11], cues: Vec::new(), cue: [0.0; 12], seen: [[0.0; 9]; ALL], line: [0.0; 52], roped: [0.0; 5], px: Vec::new(), drawn: [0; 4],
        under: [0; 2], text: String::new(), span: [0; 2],
    }));
}
/// Where the pond is on the page: its far left corner, how many pixels a duck unit is across and towards us (the pond has 10 by 8 of them), and
/// how many pixels of a picture make one of the page.
#[no_mangle]
pub extern "C" fn tang_view(left: f32, top: f32, unit: f32, deep: f32, fine: f32) {
    with(|p| p.tang.looks(View { left, top, unit, deep }, fine));
}

/// The line to the server is open: the first thing to be told (`tang_tells`) is who comes.
#[no_mangle]
pub extern "C" fn tang_greets(pass: u32) {
    with(|p| p.tang.greets((pass >> 1) as i32));
}
/// Room for a message of `n` numbers from the server; and it is there.
#[no_mangle]
pub extern "C" fn tang_room(n: usize) -> *mut f64 {
    with(|p| {
        p.heard = vec![0.0; n.min(64)];
        p.heard.as_mut_ptr()
    }).unwrap_or(std::ptr::null_mut())
}
#[no_mangle]
pub extern "C" fn tang_hears() {
    with(|p| p.tang.hear(&p.heard));
}
/// The next message for the server: how many numbers, and those. Null: there is none.
#[no_mangle]
pub extern "C" fn tang_tells() -> *const i32 {
    at(with(|p| {
        let m = p.tang.tells()?;
        p.told[0] = m.len().min(10) as i32;
        p.told[1..].iter_mut().zip(m).for_each(|(t, v)| *t = v);
        Some(p.told.as_ptr())
    }).flatten())
}

/// So late it is at the server; so many seconds have gone by. Returns how many sounds began (`tang_cue`).
#[no_mangle]
pub extern "C" fn tang_tick(now: f64, dt: f32) -> u32 {
    with(|p| {
        p.tang.tick(now, dt);
        p.cues = p.tang.cues();
        p.cues.len() as u32
    }).unwrap_or(0)
}
/// One of them, as `cue` in lib.rs gives it.
#[no_mangle]
pub extern "C" fn tang_cue(i: usize) -> *const f32 {
    at(with(|p| {
        p.cue = crate::sounds_like(p.cues.get(i)?);
        Some(p.cue.as_ptr())
    }).flatten())
}
/// `ALL` times nine numbers: `gaga_core::town::tang::Seen`.
#[no_mangle]
pub extern "C" fn tang_seen() -> *const f32 {
    at(with(|p| {
        p.seen = p.tang.seen();
        p.seen.as_ptr().cast()
    }))
}
/// The rope: is it in front of those who leap (1), 0, and 25 places on the page. Null: there is none.
#[no_mangle]
pub extern "C" fn tang_line() -> *const f32 {
    at(with(|p| {
        let (front, all) = p.tang.line()?;
        p.line[0] = front as u32 as f32;
        p.line[2..].chunks_exact_mut(2).zip(all).for_each(|(to, q)| to.copy_from_slice(&q.to_array()));
        Some(p.line.as_ptr())
    }).flatten())
}
/// How it goes with the rope: `Tang::roped`.
#[no_mangle]
pub extern "C" fn tang_roped() -> *const f32 {
    at(with(|p| {
        p.roped = p.tang.roped();
        p.roped.as_ptr()
    }))
}
/// Draws the picture that is worth it most: whose it is, how wide and how high, and where it lies (red, green, blue, alpha). Null: none is, now.
/// To be called again and again as long as there is time.
#[no_mangle]
pub extern "C" fn tang_draw() -> *const i32 {
    at(with(|p| {
        let (k, c) = p.tang.draw()?;
        p.px.resize(c.w * c.h, [0; 4]);
        unpremultiply(&c.px, &mut p.px);
        p.drawn = [k as i32, c.w as i32, c.h as i32, p.px.as_ptr() as usize as i32];
        Some(p.drawn.as_ptr())
    }).flatten())
}
/// Which of them are drawn here: `Tang::shares`.
#[no_mangle]
pub extern "C" fn tang_shares(part: usize, of: usize) {
    with(|p| p.tang.shares(part, of));
}
/// How large these pictures are for that view, against a duck unit: to each side of its feet, above them, below them.
#[no_mangle]
pub extern "C" fn tang_frame(what: u32) -> f32 {
    use gaga_core::town::tang::one::{LOW, SIDE, UP};
    [SIDE, UP, LOW][what.min(2) as usize]
}

/// 0 moved, 1 pressed, 2 released, 3 lost. Returns the address of what is under it: 0 the ground, 1 somebody (and who), 2 the corn, 3 the rope.
#[no_mangle]
pub extern "C" fn tang_pointer(kind: u32, x: f32, y: f32) -> *const i32 {
    at(with(|p| {
        p.under = match p.tang.pointer(kind, Vec2::new(x, y)) {
            Under::Ground(_) => [0, 0],
            Under::One(k, _) => [1, k as i32],
            Under::Corn => [2, 0],
            Under::Rope => [3, 0],
        };
        p.under.as_ptr()
    }))
}
/// The space bar, or a press anywhere, while the rope turns. 1: it was a leap.
#[no_mangle]
pub extern "C" fn tang_leaps() -> u32 {
    with(|p| p.tang.leaps()).unwrap_or(false) as u32
}
/// A button: 3 an act (0 to 7), 4 something to say (0 to 63), 7 a corn, 9 the rope (1 come, 0 go).
#[no_mangle]
pub extern "C" fn tang_does(what: i32, k: i32) {
    with(|p| p.tang.does(what, k));
}
/// Whom people have hold of; -1: nobody.
#[no_mangle]
pub extern "C" fn tang_held() -> i32 {
    with(|p| p.tang.held().map_or(-1, |k| k as i32)).unwrap_or(-1)
}
/// Which one is ours; -1: nobody yet.
#[no_mangle]
pub extern "C" fn tang_me() -> i32 {
    with(|p| p.tang.me().map_or(-1, |m| m as i32)).unwrap_or(-1)
}
fn write(t: impl FnOnce(&mut Pond) -> String) -> *const u32 {
    at(with(|p| {
        p.text = t(p);
        p.span = [p.text.as_ptr() as usize as u32, p.text.len() as u32];
        p.span.as_ptr()
    }))
}
/// What somebody says now, and what they are called: only ever words of the program.
#[no_mangle]
pub extern "C" fn tang_words(k: usize) -> *const u32 {
    write(|p| p.tang.words(k).into())
}
#[no_mangle]
pub extern "C" fn tang_name(k: usize) -> *const u32 {
    write(|p| p.tang.name(k))
}

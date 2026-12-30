//! Its corner: a wooden box beside it, with what it calls its own. Like the calendar (acts/year.rs) it is
//! no act: it belongs to the pet, and stands there as long as there is room for it.
use super::{owns, shop, Says, POND};
use crate::acts::Room;
use crate::canvas::Canvas;
use crate::memory::Memory;
use crate::pet::{Ask, Pet};
use crate::props::souvenir;
use crate::rig::{Cam, Rig};
use glam::Vec2;

/// Sheet 54 is done: the shop and its corner are in the menu, and it speaks of its peas.
pub const READY: bool = false;

/// The box on the desktop (`Pet::nest`).
pub struct Nest {}

impl Nest {
    /// How much picture it needs.
    pub fn room(&self) -> Room {
        Room { left: 0.0, right: 0.0, up: 0.0, down: 0.0 }
    }
    pub fn draw(&self, _rig: &mut Rig, _cam: &Cam) {}
    /// All that its shade depends on.
    pub fn under(&self) -> [f32; 3] {
        [0.0; 3]
    }
    pub fn shade(&self, _c: &mut Canvas, _body: &Canvas, _cam: &Cam) {}
    /// Something moves in it.
    pub fn lively(&self) -> bool {
        false
    }
}

/// Puts it up, goes on with it, takes it away. `went`: so far the duck has gone in this step (duck units, to the right and down).
/// `Desk::fresh` are peas that have not been seen to drop into the jar.
pub(crate) fn tend(_p: &mut Pet, _dt: f32, _went: Vec2) {}

/// What it has, for the menu: number, name, and whether that stands there. (Certificates hang there by themselves.)
pub fn lines(m: &Memory) -> Vec<(u8, String, bool)> {
    let all = shop::ITEMS.iter().map(|i| i.no).chain((0..souvenir::NAMES.len() as u8).map(|k| POND + k));
    all.filter(|&k| owns(m, k)).filter_map(|k| Some((k, shop::name(k)?.to_string(), m.grow.set.contains(&k)))).collect()
}
/// They have chosen to see it, or not to.
pub(crate) fn shows(p: &mut Pet) {
    p.memory.grow.out = !p.memory.grow.out;
    p.ask(Ask::Save);
}
/// They have chosen one of its things: it is put there, or taken away.
pub(crate) fn puts(p: &mut Pet, no: u8) {
    if owns(&p.memory, no) && shop::name(no).is_some() {
        p.memory.grow.puts(no);
        p.ask(Ask::Save);
    }
}

pub const SAYS: Says = &[
    ("nest.brings", &["放那儿。再左边一点点。", "我没要，是它自己来的。", "收下了。摆哪儿归我说。", "花豆子的是你，心疼的是我。"]),
    ("nest.poke", &["别碰，刚摆好的。歪的。", "那是我的。你也能看。", "小窝不大，够我挤你。", "摆得乱，是故意的。"]),
    ("nest.counts", &["我在数数，没在吃。", "少一颗？我闭着嘴呢。", "豆子多，脑子就够用。", "罐子响，是它自己馋。"]),
];

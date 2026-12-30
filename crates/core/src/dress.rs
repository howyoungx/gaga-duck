//! Dressing up: people put one thing on it, and it keeps that on until they take it off or give it another one, over nights and restarts
//! (`Memory::wear`). It has an opinion on that. Where it needs its head for something else (in bed, in the tub, in anything that puts
//! things on it) it lays it aside and takes it again afterwards. How the things look is in props/dress.rs.
use crate::face::Eye;
use crate::fx::Bit;
use crate::pet::{Ask, Pet};
use crate::pose::Pose;
use crate::props::dress::{self as things, Sits, BEANIE, BOW, FLOWER, GLASSES, HAT, PHONES, SCARF};
use crate::reach::Reach;
use crate::rig::{Cam, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::touch::Press;
use crate::util::{back_out, glide, part, smooth, Wob};
use glam::{vec3, Vec2, Vec3};
use std::f32::consts::TAU;

pub struct Thing {
    pub name: &'static str,
    pub menu: &'static str,
    /// What it says when it has it on, and when that is taken off again.
    on: [&'static str; 5],
    off: [&'static str; 4],
}

/// In the order of the menu; Memory and the file on disk count them from 1.
pub const THINGS: [Thing; 8] = [
    Thing {
        name: "hat", menu: "草帽",
        on: ["挡脸用的，别误会。", "今天我种地，你看着。", "呆毛说它要出来透气。", "太阳先动的手。", "不好看也不还你。"],
        off: ["正好我也戴腻了。", "头顶又凉快了。", "帽子说它想静静。", "太阳，我又回来了。"],
    },
    Thing {
        name: "scarf", menu: "围巾",
        on: ["我不冷。", "是它非要抱着我。", "我没脖子，它自己找的。", "风大，是围巾说的。", "甩一下，不是给你看的。"],
        off: ["早说了我不冷。", "它抱太紧，我放它走。", "脖子又不见了。", "别叠，反正还要戴。"],
    },
    Thing {
        name: "glasses", menu: "圆眼镜",
        on: ["不是给你看的。", "看清了。果然是你。", "戴上了，还是不识字。", "有学问的鸭子不回头。", "它往下滑，我往上推。"],
        off: ["看太清也累。", "世界又圆圆的了。", "学问先放一边。", "刚才那些我没看见。"],
    },
    Thing {
        name: "bow", menu: "领结",
        on: ["别多想，路过而已。", "没有大场面，也戴。", "它没歪，是你歪了。", "今天请叫我先生。", "会转的，别告诉别人。"],
        off: ["散会。", "先生下班了。", "装正经，挺累的。", "终于能大口吃了。"],
    },
    Thing {
        name: "beanie", menu: "毛线帽",
        on: ["我不冷，是头冷。", "呆毛不同意，出来了。", "这不是袜子吧？", "有点紧。不许说。", "我自己会戴。歪的才对。"],
        off: ["热。跟你没关系。", "呆毛都压扁了。", "还你，里面还热着。", "它想回抽屉，我送送。"],
    },
    Thing {
        name: "phones", menu: "耳机",
        on: ["听不见，别说了。", "没放歌，我装的。", "你说什么？说了也没用。", "这首叫：别烦我。", "我在忙着点头。"],
        off: ["听见了，你刚才说我。", "歌放完了。其实没有。", "耳朵在哪儿，我也不知道。", "你说吧，我不一定听。"],
    },
    Thing {
        name: "flower", menu: "小红花",
        on: ["表现好，我自己发的。", "别闻，它会转。", "是花先开始的。", "我不可爱，是花可爱。", "它长在我这儿，归我。"],
        off: ["花也要下班。", "不戴也是好鸭子。", "还你，记得给它水。", "头上少了点春天。"],
    },
    Thing {
        name: "sheep", menu: "羊角帽",
        on: ["咩。……不对，嘎。", "羊年归我管了。", "我是羊，别跟鸭说。", "别数我，会睡着的。", "角是真的，我是假的。"],
        off: ["羊下班，鸭上班。", "角收好，明天再顶你。", "我装得不像吗？", "嘎。这才是我。"],
    },
];

/// Seconds: it comes on, it goes; and between two of its little gestures.
const ON: f32 = 0.42;
const OFF: f32 = 0.20;
const RESTS: (f32, f32) = (16.0, 38.0);
/// So long takes each gesture, in the order of THINGS.
const PLAYS: [f32; 8] = [1.7, 1.9, 1.9, 1.7, 1.8, 4.2, 1.8, 1.5];
/// The knot of its scarf, at rest.
const KNOT: Vec3 = Vec3::new(0.28, 0.75, 0.62);

pub struct Dress {
    /// What is on it now, and how much of that; it may still be the last one.
    what: usize,
    on: f32,
    /// Something is to be said about it as soon as it is seen: about this one, on or off.
    tells: Option<(usize, bool)>,
    /// The gesture it is making, for so long; and when the next one comes.
    play: Option<f32>,
    rests: f32,
    /// Down its beak go the glasses.
    slip: f32,
    spin: f32,
    swing: [Wob; 2],
    knot: Vec3,
    by: Vec3,
    /// What its wings hold of it, and how firmly the last time.
    reach: [Reach; 2],
}

impl Default for Dress {
    fn default() -> Self {
        Dress { what: 0, on: 0.0, tells: None, play: None, rests: 8.0, slip: 0.0, spin: 0.0, swing: Default::default(), knot: Vec3::ZERO, by: Vec3::ZERO, reach: Default::default() }
    }
}

impl Dress {
    /// Wearing this (`Memory::wear`), and it has for a while: for a picture.
    pub(crate) fn on(wear: u8) -> Self {
        let on = (1..=THINGS.len()).contains(&(wear as usize));
        Dress { what: (wear as usize).saturating_sub(1), on: on as u8 as f32, ..Dress::default() }
    }
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.on <= 0.0 {
            return;
        }
        let k = self.on.min(1.0);
        // What goes on its head falls onto it.
        let falls = if things::lifts(self.what) > 0.0 { 0.42 * (1.0 - k) * (1.0 - k) } else { 0.0 };
        let sits = Sits { on: back_out(k), by: self.by + Vec3::Y * falls, spin: self.spin, swing: Vec2::new(self.swing[0].x, self.swing[1].x.max(-0.05)) };
        things::draw(rig, cam, self.what, &sits);
    }
    /// What its wings do, if the act leaves them alone.
    pub(crate) fn reach(&self, own: [Reach; 2]) -> [Reach; 2] {
        [0, 1].map(|i| if own[i].grip > 0.0 { own[i] } else { self.reach[i] })
    }
    pub(crate) fn pace(&self) -> f32 {
        let moves = self.play.is_some() || self.on > 0.0 && self.on < 1.0 || self.what == SCARF && self.on > 0.0 && self.swing.iter().any(|s| s.v.abs() > 0.15);
        if moves { 60.0 } else { 0.0 }
    }
    /// It has something on, for people to see.
    pub fn worn(&self) -> Option<usize> {
        (self.on > 0.0).then_some(self.what)
    }
}

impl Pet {
    /// People have chosen something for it to wear: 0 nothing, or 1 + which of THINGS.
    pub(crate) fn dress(&mut self, k: usize) {
        let was = self.memory.wear as usize;
        if k == was || k > THINGS.len() {
            return;
        }
        self.memory.wear = k as u8;
        self.dress.tells = Some(if k > 0 { (k - 1, true) } else { (was - 1, false) });
        self.ask(Ask::Save);
    }
    /// A press on what it wears, where nothing of the duck is behind that: it plays with it.
    pub(crate) fn plucks(&mut self, p: Vec2) -> bool {
        let on = self.on_dress(p);
        if on && self.dress.play.is_none() {
            self.dress.play = Some(0.0);
        }
        on
    }
    pub(crate) fn on_dress(&self, p: Vec2) -> bool {
        self.dress.on >= 1.0 && matches!(self.act.name(), "idle" | "low") && self.act.shows_duck() && self.solid(p)
    }
}

/// It has no place for that now.
pub(crate) fn aside(p: &Pet, what: usize) -> bool {
    let head = !matches!(what, SCARF | BOW | GLASSES);
    let name = p.act.name();
    p.act.asleep() || p.act.bare() || !p.act.shows_duck() || matches!(name, "sleep" | "egg" | "bath" | "hide" | "work" | "read" | "gym" | "belly" | "leap")
        || name.contains('.') && !name.starts_with("work.along")
        || head && matches!(name, "flower" | "snow" | "butterfly" | "gloom")
        || head && matches!(name, "rope" | "catch") && p.memory.record == p.now.date()
        || what == GLASSES && matches!(name, "book")
}

/// Puts it on and takes it off, and lets it play with it. Before life and springs are added to the pose.
pub(crate) fn tend(p: &mut Pet, pose: &mut Pose, dt: f32) {
    let wants = (p.memory.wear as usize).checked_sub(1).filter(|k| *k < THINGS.len() && !aside(p, *k));
    let was = p.dress.on;
    if p.dress.on <= 0.0 {
        if let Some(k) = wants {
            // (Whoever comes back to it finds it dressed already.)
            let told = p.dress.tells.is_some();
            p.dress = Dress { what: k, on: 1e-3, tells: p.dress.tells, rests: if told { 0.9 } else { 9.0 }, ..Dress::default() };
        }
    }
    let d = &mut p.dress;
    if wants == Some(d.what) && d.on > 0.0 {
        d.on = (d.on + dt / ON).min(1.0);
        if was < 0.6 && d.on >= 0.6 && d.tells.is_some() {
            p.soft.bounce(-1.6);
            p.cues.push(Cue::new(Sound::Pop, 0.9, 0.5));
        }
    } else if d.on > 0.0 {
        d.on -= dt / OFF;
        (d.play, d.reach) = (None, Default::default());
        if d.on <= 0.0 {
            d.on = 0.0;
            things::forget();
            if matches!(d.tells, Some((_, false))) {
                p.soft.kick(Node::Tuft, vec3(1.2, 0.0, 0.0));
            }
        }
    }
    let settled = if p.memory.wear > 0 { d.on >= 1.0 } else { d.on <= 0.0 };
    if settled && !p.act.asleep() && p.act.shows_duck() {
        if let Some((k, on)) = d.tells.take() {
            let t = &THINGS[k];
            // (Its own bag for each: nothing comes twice in a row.)
            let words = if on { t.on[p.bags.draw(t.name, t.on.len(), &mut p.rng)] } else { t.off[p.bags.draw(t.menu, t.off.len(), &mut p.rng)] };
            p.answers(words);
        }
    }
    let unit = p.unit();
    let d = &mut p.dress;
    if d.on <= 0.0 {
        return;
    }
    // Its loose ends stay behind, and swing on.
    let knot = Rig::place(pose, KNOT) + vec3(p.spot.x, -p.spot.y, 0.0) / unit;
    let v = ((knot - d.knot) / dt.max(1e-3)).clamp_length_max(6.0);
    d.knot = knot;
    let new = was <= 0.0;
    d.swing[0].step(if new { 0.0 } else { (-0.20 * v.x).clamp(-0.8, 0.8) }, 1.7, 0.22, dt);
    d.swing[1].step(if new { 0.0 } else { (-0.26 * v.y + 0.10 * v.x.abs()).clamp(0.0, 1.1) }, 1.9, 0.30, dt);
    // Glasses on a beak: down they go, slowly, all day.
    let free = p.act.name() == "idle" && p.press == Press::None && p.sign.is_none() && !p.hand.busy();
    if d.play.is_none() {
        d.slip = (d.slip + dt / 26.0).min(1.0);
        d.spin = 0.0;
        glide(&mut d.by.x, 0.0, 0.1, dt);
        if free && d.on >= 1.0 {
            d.rests -= dt;
        }
        if d.rests <= 0.0 && free && p.act_t > 0.6 {
            d.play = Some(0.0);
        }
    }
    let Some(t) = d.play else {
        d.by = if d.what == GLASSES { slipped(d.slip) } else { Vec3::ZERO };
        let_go(d, dt);
        return;
    };
    let len = PLAYS[d.what];
    let next = t + dt;
    let at = |s: f32| t < s && next >= s;
    if next >= len || !free && t > 0.0 {
        d.play = None;
        d.rests = p.rng.range(RESTS.0, RESTS.1);
        d.spin = 0.0;
        return;
    }
    d.play = Some(next);
    let k = smooth(0.0, 0.30, next) * smooth(len, len - 0.35, next);
    let mut to = *pose;
    let mut holds = [None, None::<(Vec3, Vec3)>];
    let mut cue = |sound, pitch, gain| p.cues.push(Cue::new(sound, pitch, gain));
    d.by = Vec3::ZERO;
    match d.what {
        HAT => {
            // Tips it, like somebody who has not seen anybody.
            let lifts = bump(0.55, 0.85, 1.25, next);
            d.by = vec3(-0.02, 0.10, 0.0) * lifts;
            to.head += vec3(-0.16, -0.10, -0.22);
            to.face.eye = [Eye::HAPPY; 2];
            holds[0] = Some((vec3(0.92, 1.46 + 0.10 * lifts, 0.16), vec3(0.15, 1.0, 0.1)));
            if at(0.55) {
                cue(Sound::Rustle, 1.3, 0.35);
            }
        }
        SCARF => {
            // Throws it over its shoulder. It comes back.
            to.head.y += 0.55 * bump(0.1, 0.45, 0.75, next) - 0.75 * bump(0.55, 0.95, 1.7, next);
            to.head.x += 0.20 * smooth(0.5, 0.9, next);
            to.face.eye = [Eye::ASLEEP; 2];
            to.lean.z -= 0.10 * bump(0.5, 0.9, 1.6, next);
            if at(0.50) {
                (d.swing[0].v, d.swing[1].v) = (17.0, 16.0);
                cue(Sound::Whoosh, 1.5, 0.35);
            }
        }
        GLASSES => {
            // Down to the tip of its beak, a look over them, and up again with one wing.
            d.slip += (1.0 - d.slip) * smooth(0.0, 0.5, next) * smooth(0.95, 0.9, next);
            let up = smooth(0.98, 1.22, next);
            d.slip = if next > 0.98 { 1.0 - up } else { d.slip };
            to.head += vec3(0.12 * up - 0.14 * (1.0 - up), 0.0, 0.10);
            to.face.eye = [if next < 1.0 { Eye::OPEN } else { Eye::HAPPY }; 2];
            holds[0] = Some((vec3(0.62, 1.12, 0.46) + slipped(d.slip) * 0.8, vec3(-0.3, 1.0, 0.2)));
            if at(1.2) {
                cue(Sound::Tick, 1.8, 0.4);
            }
        }
        BOW => {
            // Once round. It has not been that.
            d.spin = -TAU * back_out(part(0.40, 1.15, next));
            to.head += vec3(0.24, 0.0, 0.0);
            to.crane.y += 0.02;
            to.face.eye = [Eye::ASLEEP; 2];
            to.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (0.55, -0.2));
            if at(0.42) {
                cue(Sound::Whoosh, 1.9, 0.25);
            }
        }
        BEANIE => {
            // Pulls it down with both wings, as far as it goes, and it slides back up.
            let down = bump(0.25, 0.75, 1.15, next);
            d.by = vec3(0.0, -0.075, 0.02) * down;
            to.head.x -= 0.18 * down;
            to.squash -= 0.07 * down;
            to.face.eye = [if next < 1.0 { Eye::SQUEEZE } else { Eye::OPEN }; 2];
            for (i, s) in [(0, 1.0), (1, -1.0)] {
                holds[i] = Some((vec3(0.72 * s, 1.38 - 0.06 * down, 0.22), vec3(-0.1 * s, 1.0, 0.0)));
            }
            if at(1.0) {
                p.soft.kick(Node::Tuft, vec3(2.0, 1.0, 0.0));
                cue(Sound::Pop, 1.4, 0.4);
            }
        }
        PHONES => {
            // Nobody else hears that.
            let beat = next * TAU * 1.9;
            to.head.x -= 0.13 * (0.5 - 0.5 * beat.cos());
            to.head.z += 0.13 * (beat * 0.5).sin();
            to.squash -= 0.035 * (0.5 - 0.5 * beat.cos());
            to.wing.iter_mut().zip([0.0, 0.5]).for_each(|(w, o)| w.raise += 0.45 * (0.5 + 0.5 * (beat * 0.5 + o * TAU).sin()));
            to.foot[0].pitch += 0.45 * (0.5 - 0.5 * beat.cos());
            to.face.eye = [Eye::HAPPY; 2];
            for (s, x) in [(0.6, 0.95), (1.9, -0.95), (3.1, 0.95)] {
                if at(s) {
                    p.fx.pop(Bit::Note, Vec2::new(x, 1.45), &mut p.rng);
                }
            }
        }
        FLOWER => {
            // It goes round like a windmill, and its eyes with it.
            let r = part(0.2, 1.6, next);
            d.spin = -2.0 * TAU * (1.0 - (1.0 - r) * (1.0 - r));
            to.head += vec3(0.10, 0.10, 0.16 * (next * 5.0).sin());
            to.face.eye = [Eye::HAPPY; 2];
        }
        _ => {
            // Horns are there for something.
            let butt = bump(0.35, 0.62, 0.95, next);
            to.head.x += 0.16 * bump(0.0, 0.3, 0.55, next) - 0.42 * butt;
            to.crane.z += 0.10 * butt;
            to.lean.x -= 0.10 * butt;
            to.face.eye = [if next < 0.95 { Eye::SQUEEZE } else { Eye::HAPPY }; 2];
            if at(0.5) {
                cue(Sound::Puff, 1.2, 0.4);
            }
        }
    }
    if d.what == GLASSES {
        d.by = slipped(d.slip);
    }
    *pose = pose.mix(&to, k);
    pose.life = pose.life.min(1.0);
    for (i, h) in holds.into_iter().enumerate() {
        if let Some((at, along)) = h {
            let out = if i == 0 { 1.0 } else { -1.0 };
            d.reach[i] = Reach { to: Rig::place(pose, at), along: along.normalize(), out: vec3(out, 0.0, 0.6).normalize(), round: 0.10, grip: k };
        }
    }
}
fn let_go(d: &mut Dress, dt: f32) {
    d.reach.iter_mut().for_each(|r| r.grip = (r.grip - dt / 0.2).max(0.0));
}
/// Comes from `a` on, is all there at `b`, and gone at `c`.
fn bump(a: f32, b: f32, c: f32, t: f32) -> f32 {
    smooth(a, b, t) * smooth(c, b, t)
}
/// How far down its beak they are: 0 up, 1 as far as they go.
fn slipped(k: f32) -> Vec3 {
    vec3(0.0, -0.085, 0.055) * smooth(0.0, 1.0, k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Now;

    #[test]
    fn it_keeps_what_they_put_on_it() {
        let now = Now { unix: 1.8e9, hour: 15, ..Now::default() };
        let mut p = Pet::new(3, now);
        p.memory.born = 1.7e9;
        p.mood.set(80.0);
        p.begin();
        let run = |p: &mut Pet, secs: usize| (0..secs * 30).for_each(|_| {
            p.tick(1.0 / 30.0, now);
            p.frame();
        });
        run(&mut p, 12);
        for k in 1..=THINGS.len() {
            p.command(crate::menu::id::WEAR + k as u32);
            run(&mut p, 5);
            assert_eq!(p.dress.worn(), Some(k - 1));
            assert!(p.dress.tells.is_none());
        }
        let text = p.save();
        let mut q = Pet::new(4, now);
        q.load(&text);
        assert_eq!(q.memory.wear as usize, THINGS.len());
        p.command(crate::menu::id::WEAR);
        run(&mut p, 2);
        assert_eq!(p.dress.worn(), None);
        assert!(!p.save().contains("wear"));
        for t in &THINGS {
            assert!(t.on.iter().chain(&t.off).all(|w| w.chars().count() <= 16 && w.ends_with(['。', '？', '！', '…'])), "{}", t.name);
        }
    }
}

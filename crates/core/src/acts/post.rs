//! A link for a friend, and the slip that comes back. The papers themselves: town/card.rs.
//!
//! | what happens | what it does |
//! |---|---|
//! | its link is on their clipboard (`sent`) | stamps it, lets go of it, turns its back on us; its tail gives it away |
//! | words are dragged up to it (`nears`) | opens its beak, and looks the other way |
//! | its own slip, on the desktop | reads it upside down, eats it, and out comes the present |
//! | the same on the page | comes home through the reeds, and puts the present down |
//! | a slip for somebody else, or one that it has had | wipes its beak with it |
//! | any other words (`refuses`) | keeps its beak shut |
use super::big::{fetch, grasp, held, shifted, sized, Things};
use super::gloom::pass;
use super::keys::{gaze, k, osc, wig};
use super::trip::{bows, deeper, paddle, sink, sways, Reeds};
use super::{visit, Act, Ctx, Flow, Room};
use crate::canvas::{capsule, ink, round_box, Canvas};
use crate::fx::Bit;
use crate::grow::{self, Says};
use crate::mien;
use crate::pet::{Ask, Pet};
use crate::pose::Pose;
use crate::props::board::{Board, Side, Stuff};
use crate::props::gifts;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::text;
use crate::town::card::{Paper, Slip};
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Sheet 87 is done: it can be sent on a visit, and gets its slips.
pub const READY: bool = true;

/// Its beak is open for something that is dragged about over it.
const GAPES: &str = "gapes";

/// Has it a beak for paper now? Not in bed, not in the reeds, not in the middle of something, and not in anybody's hand. (Saying hello
/// it has: they have come here with that slip.)
fn free(p: &Pet) -> bool {
    let busy = p.busy() && !matches!(p.doing(), "hello" | GAPES);
    !(busy || p.asleep() || p.hidden || p.gone().is_some() || p.brooding().is_some() || p.cursor() == crate::pet::Cursor::Closed)
}

/// Somebody has given it this slip (`Pet::mail`). True: it takes it, and has begun to do so (`Pet::play`). Whether that is one of ours it
/// finds out by itself: `Town::door`, `Town::sent`.
pub(crate) fn comes(p: &mut Pet, s: Slip) -> bool {
    if !free(p) {
        return false;
    }
    let t = &p.memory.town;
    let ours = t.door > 0 && s.to == t.door && t.sent.contains(&s.visit);
    // (On a page people have opened that link to see how it was, whichever of their ducks has been there. There is no other one to ask.)
    let what = if !p.raises { What::Home } else if ours { What::Eats } else { What::Wipes };
    p.play(Box::new(Post::new(what, s.gift, if ours { s.visit } else { 0 })), 0.12);
    true
}
/// This is on their clipboard now, or could not be put there. (Its number is in `Town::sent` already.)
pub(crate) fn sent(p: &mut Pet, paper: Paper, done: bool) {
    if !done {
        return;
    }
    let reply = matches!(paper, Paper::Slip(_));
    if free(p) {
        p.play(Box::new(Post::new(if reply { What::Reply } else { What::Sends }, 0, 0)), 0.2);
    } else {
        let words = grow::line(if reply { "post.reply" } else { "post.sends" }, &mut p.bags, &mut p.rng);
        p.answers(words);
    }
}

/// Words are dragged over it (`yes`), or away again (the desktop shells: `app::nears`).
pub fn nears(p: &mut Pet, yes: bool) {
    if yes && p.doing() != GAPES && free(p) {
        p.play(Box::new(Gapes::default()), 0.15);
    } else if !yes && p.doing() == GAPES {
        p.play(Box::new(super::idle::Idle::new(1.0)), 0.25);
    }
}
/// People have dropped something on it that is nothing for it (the desktop shells: `app::mailed`). Or it is, but not now.
pub fn refuses(p: &mut Pet) {
    if free(p) {
        return p.play(Box::new(Post::new(What::Refuses, 0, 0)), 0.12);
    }
    if p.hidden || p.gone().is_some() {
        return;
    }
    let words = grow::line(if p.doing() == visit::NAME { "post.full" } else { "post.busy" }, &mut p.bags, &mut p.rng);
    p.answers(words);
}

pub const SAYS: Says = &[
    ("post.sends", &["不去。……抄完了没？", "你贴你的，跟我没关系。", "谁去了？我一直在这儿。", "它自己长腿跑的。", "我没盖章。是印泥先动的。"]),
    ("post.reply", &["回条给他。我没夸他。", "写得很客气，不是我写的。", "拿走。别说我等他回。", "字歪是笔的事。"]),
    ("post.home", &["没交朋友。", "没去哪儿。鞋自己湿的。", "回来了。不是想家。", "腿走的，跟我没关系。"]),
    ("post.back", &["他家玉米还行。", "他家没我家圆。", "就坐了一下。坐了半天。", "下回不去了。下回几点？"]),
    ("post.eats", &["看完了。味道一般。", "字太甜。", "证据我吃了。", "写了什么？我没看见。"]),
    ("post.not", &["不是我的字。", "寄错了，收着擦嘴。", "这张不认识。纸还行。", "我没去过。去过也没去过。"]),
    ("post.no", &["这个不吃。", "看不懂，也不想懂。", "闻着就不像给我的。", "嘴今天不收这个。"]),
    ("post.busy", &["嘴忙着呢，等会儿喂。", "先排队。队里就你。", "这会儿不收信。", "放着，再放久一点。"]),
    ("post.full", &["客人还没走。排着。", "坐不下了，是我太圆。", "里面满了。就俩。", "改天。改天也说改天。"]),
];

// ---- its papers ----

/// How large such a paper is.
const SHEET: Vec2 = vec2(0.70, 0.50);

/// What stands on it: a word, some lines that nobody has to read, and, once it has been put there, the stamp of its foot.
fn writes(c: &mut Canvas, s: f32, word: &str, stamped: bool) {
    let at = |x: f32, y: f32| vec2(x, y) * s;
    text::write_heavy(c, at(0.08, 0.135), (0.135 * s).round(), ink(0xB0642C, 1.0), word);
    for (i, long) in [0.40, 0.33, 0.24].into_iter().enumerate() {
        let y = 0.265 + 0.072 * i as f32;
        // (It writes with its foot, and that shows.)
        c.wash(at(0.08 + 0.5 * long, y), 0.5 * long * s + 4.0, |p| {
            let x = (p.x + 0.5 * long * s) / s;
            let d = (p.y - 0.010 * s * (x * 62.0 + i as f32).sin() * (1.0 + (x * 17.0).sin())).abs() - 0.0075 * s;
            (0x8A6A50, if (0.0..long).contains(&x) { (0.5 - d).clamp(0.0, 1.0) } else { 0.0 })
        });
    }
    if stamped {
        let mid = at(0.555, 0.335);
        c.shape(mid, 0.14 * s, ink(0xD9482F, 0.92), |p| (round_box(p, Vec2::splat(0.098 * s), 0.045 * s) + 0.010 * s).abs() - 0.011 * s);
        // Its foot: a heel and three toes.
        for a in [-0.62f32, 0.0, 0.62] {
            let to = vec2(a.sin(), -a.cos()) * 0.115 * s;
            c.shape(mid, 0.13 * s, ink(0xD9482F, 0.92), move |p| capsule(p - vec2(0.0, 0.055 * s), Vec2::ZERO, to, 0.017 * s));
        }
    }
}

thread_local! {
    static PAPER: Board = Board::new(SHEET, -0.5 * SHEET.y, Stuff::Paper);
    /// What it stamps with: a little block of wood.
    static BLOCK: Board = Board::new(vec2(0.30, 0.22), -0.11, Stuff::Wood);
}
fn sheet(rig: &mut Rig, place: &Affine3A, slip: bool, stamped: bool, cam: &Cam) {
    let word = if slip { "回条" } else { "串门" };
    let paint = |c: &mut Canvas, s: f32| writes(c, s, word, stamped);
    let name = format!("{word}{}", stamped as u8);
    // (Of paper it is, and no board.)
    let place = *place * Affine3A::from_scale(vec3(1.0, 1.0, 0.35));
    PAPER.with(|b| b.draw(rig, &place, Side::Drawn(&name, &paint), Side::Drawn(&name, &paint), cam));
}

// ---- it opens its beak ----

#[derive(Default)]
struct Gapes {
    side: f32,
}
impl Act for Gapes {
    fn name(&self) -> &'static str {
        GAPES
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.rng.sign();
            c.sound(Ga, 1.25, 0.45);
        }
        let (t, s) = (c.t, self.side);
        let p = &mut *c.pose;
        let wide = back_out(part(0.0, 0.28, t));
        // Not that it wants any of that: it looks elsewhere. Only its beak and its tail have heard.
        mien::SMILE.on(p, wide);
        p.beak = 0.95 * wide + 0.05 * osc(t, 1.6) * wide;
        p.head.x += 0.24 * wide;
        p.crane.z += 0.08 * wide;
        p.lean.x -= 0.07 * wide;
        p.curious = 0.0;
        let peeks = hold((t - 1.2).max(0.0) % 2.4 - 0.2, 0.6, 0.08, 0.1);
        p.face.look = [0.95 * s * (1.0 - peeks), 0.55 - 0.9 * peeks];
        p.tail.x += 0.8 * wide * osc(t, 5.0);
        for w in &mut p.wing {
            w.raise += 0.20 * wide;
            w.swing -= 0.4 * wide;
        }
        // (Whoever has forgotten to let go of it: its beak gets tired.)
        if t > 25.0 { Flow::Done } else { Flow::Stay }
    }
}

// ---- what it does with a paper ----

#[derive(Clone, Copy, PartialEq)]
enum What {
    Sends,
    Reply,
    Eats,
    Home,
    Wipes,
    Refuses,
}

struct Post {
    what: What,
    /// 1 + which of words::GIFTS; 0: it has brought nothing.
    gift: u8,
    /// The visit that this is the answer to: one of ours, still to be crossed out. 0: none.
    visit: u32,
    t: f32,
    /// 1: the right of the picture, -1: the left.
    side: f32,
    holds: [Reach; 2],
    reeds: Reeds,
    /// How much further down is the ground than its feet: it may be hopping just then.
    up: f32,
    things: Things,
}

impl Post {
    fn new(what: What, gift: u8, visit: u32) -> Self {
        Post { what, gift: gift.min(gifts::NAMES.len() as u8), visit, t: 0.0, side: 0.0, holds: Default::default(), reeds: Reeds::default(), up: 0.0, things: Things::default() }
    }
    /// Now it is theirs, and that visit is over. Whatever has cut this short before: they can give it that slip once more.
    fn keeps(&mut self, c: &mut Ctx) {
        let v = std::mem::take(&mut self.visit);
        if v == 0 {
            return;
        }
        c.memory.town.sent.retain(|s| *s != v);
        if self.gift > 0 {
            c.memory.grow.gain(23 + self.gift);
        }
        c.asks.push(Ask::Save);
    }
    fn grip(&mut self, c: &Ctx, high: f32, k: f32) {
        self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.40, high, k));
    }
}

// Sends.
const HITS: f32 = 1.78;
const HANDS: f32 = 2.55;
const TURNS: f32 = 3.05;
const PEEKS: f32 = 4.75;
const SENT: f32 = 7.0;
// Eats.
const READS: f32 = 0.95;
const EATS: f32 = 3.45;
const SWALLOWS: f32 = 4.75;
const SPITS: f32 = 6.15;
const LANDS: f32 = SPITS + 0.42;
const EATEN: f32 = 9.4;
// Home.
const OUT: f32 = 1.75;
const DOWN: f32 = 3.15;
const BACK: f32 = 7.6;
// Wipes.
const WIPES: f32 = 1.75;
const FLIES: f32 = 3.10;
const WIPED: f32 = 4.7;
const REFUSED: f32 = 2.6;

impl Act for Post {
    fn name(&self) -> &'static str {
        "post"
    }
    fn busy(&self) -> bool {
        true
    }
    fn pace(&self) -> f32 {
        crate::pace::QUICK
    }
    fn mute(&self) -> bool {
        self.what == What::Eats && (EATS..SWALLOWS).contains(&self.t)
    }
    fn room(&self) -> Room {
        match self.what {
            What::Home => Room { left: 2.42, right: 2.42, ..Room::default() },
            What::Refuses => Room::default(),
            _ => Room { left: 1.95, right: 1.95, ..Room::default() },
        }
    }
    fn reach(&self) -> [Reach; 2] {
        self.holds
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.reeds.up = (self.reeds.up - dt / 0.3).max(0.0);
        self.things.pack(dt) | (self.reeds.up > 0.0)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            // (The place for the stamp is on the right of the paper.)
            self.side = if matches!(self.what, What::Sends | What::Reply) { 1.0 } else { c.side(1.3, 1.0) };
        }
        self.t = c.t;
        c.pose.curious = 0.0;
        self.holds = Default::default();
        let end = match self.what {
            What::Sends | What::Reply => self.sends(c),
            What::Eats => self.eats(c),
            What::Home => self.home(c),
            What::Wipes => self.wipes(c),
            What::Refuses => self.refuses(c),
        };
        self.up = c.pose.at.y;
        if c.t > end { Flow::Done } else { Flow::Stay }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.reeds.draw(rig, 0.0, cam);
        self.things.clear();
        match self.what {
            What::Sends | What::Reply => self.sends_with(rig, cam),
            What::Eats | What::Wipes => self.eats_with(rig, cam),
            What::Home if self.t > OUT => self.present(rig, cam, OUT, DOWN),
            _ => {}
        }
        if matches!(self.what, What::Eats) && self.t > SPITS {
            self.present(rig, cam, SPITS, LANDS);
        }
    }
}

impl Post {
    /// "啪", and it has nothing to do with that.
    #[optimize(size)]
    fn sends(&mut self, c: &mut Ctx) -> f32 {
        const SCORE: &[(f32, Sound, f32, f32)] = &[
            (0.45, Pop, 1.3, 0.35), (1.15, Rustle, 1.6, 0.5), (HITS, Bonk, 1.25, 0.7), (HITS, Thud, 1.5, 0.6), (HANDS, Whoosh, 1.5, 0.5), (TURNS, Slide, 1.4, 0.35),
            (PEEKS + 0.55, Surprise, 1.25, 0.5), (PEEKS + 0.62, Slide, 1.8, 0.4),
        ];
        let (t, s) = (c.t, self.side);
        c.score(t - c.dt, t, SCORE);
        if c.at(HITS) {
            c.soft.bounce(-1.6);
            c.fx.pop(Bit::Star, vec2(0.45 * s, 1.0), c.rng);
        }
        if c.at(TURNS + 0.55) {
            grow::tell(c, if self.what == What::Reply { "post.reply" } else { "post.sends" });
        }
        for (at, pitch) in [(3.75, 1.5), (4.15, 1.7), (5.85, 1.9), (6.15, 1.6)] {
            if c.at(at) {
                c.fx.pop(Bit::Note, vec2(0.55 * s, 1.55), c.rng);
                c.sound(Peep, pitch, 0.25);
            }
        }
        let p = &mut *c.pose;
        let near = (s < 0.0) as usize;
        fetch(p, t, 1.0);
        // It lifts the stamp, squints along it, and hits.
        let lifts = k!(t; 1.10 0, 1.48 1, 1.66 1.12, 1.78 -0.15, 2.05 0.1, 2.40 0);
        let holds = smooth(0.45, 0.62, t) * smooth(HANDS + 0.12, HANDS, t);
        p.wing[near].raise += 1.35 * lifts;
        p.wing[near].swing += 0.75 * smooth(1.2, 1.7, t) * smooth(2.45, 2.2, t);
        p.lean.x -= 0.10 * k!(t; 1.5 0, 1.66 -0.7, 1.78 1.3, 2.1 0.3, 2.4 0);
        p.lean.z -= 0.09 * s * lifts;
        p.squash += k!(t; 1.5 0, 1.66 0.05, 1.79 -0.09, 1.95 0.03, 2.1 0);
        mien::KEEN.on(p, hold(t - 1.15, 0.5, 0.15, 0.1));
        // It looks at what it has done. That can stay.
        mien::SMUG.on(p, hold(t - 1.98, 0.6, 0.12, 0.25));
        let looks = hold(t - 1.05, 1.35, 0.15, 0.2);
        p.face.look = [lerp(p.face.look[0], 0.12 * s, looks), lerp(p.face.look[1], -0.75, looks)];
        p.head.x -= 0.15 * looks;
        // There, take it.
        let gives = k!(t; 2.30 0, 2.45 -0.5, 2.62 1, 2.95 0.3, 3.15 0);
        p.lean.x -= 0.16 * gives;
        for w in &mut p.wing {
            w.swing += 0.9 * gives.max(0.0);
            w.raise += 0.5 * gives.max(0.0);
        }
        // Its back; and its tail, which has not been told.
        let away = k!(t; 3.05 0, 3.45 1.06, 3.60 1, 4.85 1, 5.10 0.62, 5.38 0.62, 5.52 1.04, 5.66 1, 6.35 1, 6.75 0);
        p.yaw += PI * 0.98 * s * away;
        p.at.y += 0.06 * (bump(part(3.08, 3.36, t)) + bump(part(6.38, 6.66, t)) + 0.8 * bump(part(5.36, 5.54, t)));
        let nobody = hold(t - 3.5, 2.75, 0.2, 0.2);
        p.tail.x += (0.35 + 0.65 * smooth(5.4, 5.6, t)) * nobody * osc(t, 3.0 + 1.0 * smooth(5.4, 5.5, t));
        p.head.x += 0.16 * nobody;
        p.head.z += 0.08 * nobody * osc(t, 0.9);
        // (It hums. All of its behind hums along.)
        p.hips.x += 0.045 * nobody * osc(t, 1.5);
        p.lean.z += 0.07 * nobody * osc(t - 0.08, 1.5);
        // Over its shoulder: has he taken it?
        let peeks = hold(t - 4.82, 0.50, 0.16, 0.10);
        p.head.y -= 0.55 * s * peeks;
        mien::CURIOUS.on(p, peeks);
        p.face.look = [lerp(p.face.look[0], -0.9 * s, peeks), lerp(p.face.look[1], 0.0, peeks)];
        mien::STARTLED.on(p, 0.8 * hold(t - 5.22, 0.12, 0.06, 0.1));
        mien::SMUG.on(p, smooth(6.45, 6.7, t));
        self.grip(c, 0.60, holds);
        // The other one comes down on it.
        let on = Rig::drawn(c.pose, c.soft, vec3(0.20 * s, 0.50, 0.95));
        self.holds[near] = Reach { to: on, along: vec3(-0.75 * s, 0.0, 0.65), out: vec3(0.3 * s, 0.75, 0.6), round: 0.12, grip: hold(t - HITS + 0.10, 0.22, 0.08, 0.14) };
        SENT
    }
    fn sends_with(&self, rig: &mut Rig, cam: &Cam) {
        let (t, s) = (self.t, self.side);
        if t > 0.5 && t < HANDS + 0.5 {
            let c = rig.hook(Hook::Chest);
            let far = self.holds[(s > 0.0) as usize].to;
            // Held by the wing on the other side; the one with the stamp comes from above.
            let mid = Vec3::from(c.transform_point3(vec3(-0.06 * s, 0.0, 0.0))).with_y(far.y + 0.04) + c.transform_vector3(Vec3::Z * 0.30);
            let mut place = Affine3A::from_mat3_translation(c.matrix3.into(), mid);
            place = shifted(place, Vec3::ZERO, Quat::from_rotation_x(-0.20) * Quat::from_rotation_z(0.10 * s + 0.09 * wig(t, 7.0, HITS, HITS + 0.5)));
            place.translation.y -= 0.05 * bump(part(HITS - 0.03, HITS + 0.22, t));
            // Straight at us, and past the glass.
            let u = part(HANDS, HANDS + 0.42, t);
            place = shifted(place, vec3(0.0, 0.75 * u - 1.2 * u * u, 1.2 * u), Quat::from_rotation_z(0.7 * u * s) * Quat::from_rotation_x(-0.5 * u));
            let size = smooth(0.50, 0.62, t) * (1.0 + 1.1 * u) * (1.0 - smooth(0.80, 1.0, u));
            sheet(rig, &self.things.put(0, sized(place, size)), self.what == What::Reply, t > HITS, cam);
        }
        let there = smooth(1.02, 1.16, t) * smooth(2.55, 2.38, t);
        if there > 0.0 {
            let tip = rig.hook(if s > 0.0 { Hook::WingL } else { Hook::WingR });
            let hit = bump(part(HITS - 0.12, HITS + 0.16, t));
            let at = Vec3::from(tip.translation) + vec3(0.02 * s, 0.05, 0.10).lerp(vec3(-0.06 * s, 0.02, 0.10), hit);
            let place = Affine3A::from_rotation_translation(Quat::from_rotation_z(-0.45 * s * (1.0 - hit)) * Quat::from_rotation_x(-0.25), at);
            BLOCK.with(|b| b.draw(rig, &self.things.put(1, sized(place, there)), Side::Words("GAGA", 0.085), Side::Bare, cam));
        }
    }

    /// It cannot read it, whichever way it leans: that is upside down. So it eats it; and there was something in it.
    #[optimize(size)]
    fn eats(&mut self, c: &mut Ctx) -> f32 {
        const SCORE: &[(f32, Sound, f32, f32)] = &[
            (0.02, Tick, 0.8, 0.6), (0.05, Muffled, 1.2, 0.5), (0.45, Rustle, 1.5, 0.6), (1.75, Hum, 1.2, 0.4), (2.55, Squeak, 0.9, 0.4), (2.82, Step, 1.2, 0.5), (EATS, Rustle, 1.8, 0.7),
            (EATS + 0.38, Rustle, 2.0, 0.7), (EATS + 0.76, Rustle, 2.2, 0.7), (EATS + 0.85, Chew, 1.1, 0.7), (SWALLOWS, Gulp, 1.0, 0.8), (SPITS - 0.62, Puff, 1.4, 0.4), (SPITS - 0.30, Ga, 1.5, 0.5),
            (SPITS, Pop, 0.85, 0.9), (LANDS, Tick, 1.0, 0.7), (LANDS + 0.18, Tick, 1.2, 0.4), (8.05, Slide, 1.6, 0.4), (8.45, Chuckle, 1.1, 0.4),
        ];
        let (t, s) = (c.t, self.side);
        c.score(t - c.dt, t, SCORE);
        if c.at(0.02) {
            c.soft.bounce(-1.3);
        }
        if c.at(SWALLOWS + 0.25) {
            grow::tell(c, "post.eats");
        }
        if c.at(SPITS) {
            c.soft.bounce(1.6);
        }
        if c.at(LANDS) {
            self.keeps(c);
            c.fx.pop(Bit::Puff, vec2(0.95 * s, 0.05), c.rng);
        }
        if c.at(LANDS + 0.75) {
            grow::tell(c, "post.home");
        }
        let gift = (self.gift > 0) as u8 as f32;
        let p = &mut *c.pose;
        // Snapped out of their fingers.
        let snaps = k!(t; 0 0, 0.08 1, 0.40 0.7, 0.62 0);
        p.head.x += 0.20 * snaps;
        p.crane.z += 0.10 * snaps;
        mien::SQUINT.on(p, hold(t, 0.45, 0.05, 0.15));
        p.beak = k!(t; 0 0.8, 0.05 0.06, 0.45 0.10, 0.60 0);
        // It reads. It leans to where it might be the right way up; and further; and nearly goes over.
        let reads = hold(t - READS + 0.2, 2.55, 0.25, 0.2);
        mien::CURIOUS.on(p, reads);
        p.face.look = [0.0, -0.55 * reads];
        p.face.look[0] = 0.35 * reads * osc(t, 1.3);
        let tips = k!(t; 1.25 0, 1.70 0.42, 1.95 0.42, 2.45 1, 2.62 1.08, 2.82 0, 2.95 -0.12, 3.10 0);
        p.head.z += 0.52 * s * tips.max(-0.2);
        p.roll += 0.25 * s * tips * smooth(0.35, 0.9, tips.abs());
        p.lean.z += 0.13 * s * tips;
        let foot = (s > 0.0) as usize;
        p.foot[1 - foot].at.y += 0.16 * smooth(0.6, 1.0, tips);
        p.wing[foot].raise += 0.2 * tips.max(0.0);
        if (2.45..2.85).contains(&t) {
            mien::STARTLED.on(p, hold(t - 2.48, 0.25, 0.06, 0.1));
        }
        p.at.y += 0.07 * bump(part(2.66, 2.84, t));
        p.squash += k!(t; 2.62 0, 2.83 -0.09, 2.98 0.04, 3.12 0);
        // Yes, yes. All read.
        let nods = hold(t - 3.02, 0.36, 0.08, 0.1);
        mien::SMUG.on(p, nods);
        p.head.x -= 0.14 * nods * (0.5 - 0.5 * osc(t - 3.0, 2.6));
        // Has anybody seen that? In it goes, in three bites, and it looks at us all the while.
        let eats = hold(t - EATS + 0.1, 1.35, 0.12, 0.2);
        mien::SPEECHLESS.under(p, 0.5 * eats);
        let bites = eats * (0.5 - 0.5 * ((t - EATS) * TAU / 0.38).cos());
        p.beak += 0.50 * bites * smooth(4.65, 4.55, t);
        p.head.x += 0.10 * eats - 0.07 * bites;
        let full = smooth(EATS + 0.2, EATS + 1.05, t) * smooth(SWALLOWS + 0.12, SWALLOWS - 0.05, t);
        p.cheek = p.cheek.map(|q| q.max(full * (0.85 + 0.15 * osc(t, 2.6))));
        p.gulp = if t > SWALLOWS { part(SWALLOWS, SWALLOWS + 0.65, t) } else { 1.0 };
        p.head.x += 0.18 * hold(t - SWALLOWS, 0.18, 0.08, 0.25);
        mien::BLISS.on(p, hold(t - SWALLOWS - 0.15, 0.55, 0.15, 0.2));
        // There was something hard in it.
        let odd = gift * hold(t - 5.45, 0.60, 0.15, 0.06);
        mien::STARTLED.on(p, 0.75 * odd);
        p.beak *= 1.0 - odd;
        p.cheek = p.cheek.map(|q| q.max(odd * smooth(5.55, 5.95, t)));
        p.squash += gift * k!(t; 5.45 0, 5.62 0.05, 5.72 -0.04, 5.92 0.07, 6.10 -0.12, 6.20 0.10, 6.45 0);
        p.flush = 0.35 * odd;
        p.head.x += gift * k!(t; 5.8 0, 6.10 0.24, 6.18 -0.22, 6.5 0);
        let spits = gift * hold(t - SPITS, 0.14, 0.03, 0.16);
        p.beak = p.beak.max(spits);
        p.yaw += gift * s * k!(t; 5.95 0, 6.15 0.55, 7.2 0.45, 7.5 0.45, 7.85 0.2, 8.6 0);
        if gift > 0.0 {
            self.tucks(p, 6.5);
        } else {
            mien::SMUG.on(p, hold(t - 5.6, 2.6, 0.2, 0.3));
        }
        let high = 0.62 + 0.30 * smooth(EATS - 0.25, EATS, t);
        self.grip(c, high, smooth(0.42, 0.62, t) * smooth(EATS + 0.95, EATS + 0.75, t));
        EATEN
    }
    /// The present lies there since `from`. It looks at it, puts a foot out, and pushes it behind its back: which present?
    fn tucks(&self, p: &mut Pose, from: f32) {
        let (u, s) = (self.t - from, self.side);
        let near = (s < 0.0) as usize;
        let sees = hold(u, 0.8, 0.12, 0.2);
        mien::CURIOUS.on(p, sees);
        gaze(p, vec2(0.85 * s, -0.8) * sees, vec2(0.45 * s, -0.5) * sees);
        // At us, at the sky: and its foot goes about it alone.
        let sly = hold(u - 1.05, 1.5, 0.15, 0.3);
        mien::SMUG.on(p, sly);
        p.face.look = [lerp(p.face.look[0], -0.8 * s, sly), lerp(p.face.look[1], 0.75, sly)];
        p.head.x += 0.10 * sly;
        let foot = k!(u; 1.0 0, 1.28 1, 1.42 1, 1.75 0.1, 1.95 0);
        p.foot[near].at += vec3(0.30 * s, 0.07 * bump(part(1.0, 1.28, u)), 0.06) * foot;
        p.foot[near].yaw += 0.5 * s * foot;
        p.lean.z += 0.08 * s * foot;
        p.tail.x += wig(u, 5.0, 1.6, 2.6);
    }
    /// Its slip: from its beak into its wings, upside down, and back into its beak; or over its face, and off with it.
    fn eats_with(&self, rig: &mut Rig, cam: &Cam) {
        let (t, eats, s) = (self.t, self.what == What::Eats, self.side);
        let beak = rig.hook(Hook::Beak);
        let mouth = Vec3::from(beak.translation);
        let axes = Affine3A::from_mat3_translation(rig.hook(Hook::Chest).matrix3.into(), mouth);
        // Hanging from its beak, so far in already.
        let hangs = |inside: f32, swing: f32| {
            let turned = shifted(axes, vec3(0.0, 0.02, 0.05), Quat::from_rotation_z(swing) * Quat::from_rotation_x(-0.12));
            turned * Affine3A::from_scale(vec3(1.0 - 0.35 * inside, 1.0 - inside, 1.0)) * Affine3A::from_translation(Vec3::Y * -0.5 * SHEET.y) * Affine3A::from_rotation_z(PI)
        };
        let reads = |up: f32| {
            let p = held(rig, vec3(0.0, 0.10 + up, 0.16));
            // Whichever way it leans, that leans with it.
            shifted(p, Vec3::ZERO, Quat::from_rotation_x(-0.22) * Quat::from_rotation_z(PI))
        };
        let mix = super::big::between;
        if eats {
            let inside = 0.36 * (smooth(3.55, 3.75, t) + smooth(3.93, 4.13, t)) + 0.28 * smooth(4.31, 4.50, t);
            if inside > 0.985 {
                return;
            }
            let hands = smooth(0.38, 0.66, t) * smooth(EATS + 0.02, EATS - 0.28, t);
            let place = mix(&hangs(inside, 0.05 * osc(t, 1.7)), &reads(0.0), hands);
            return sheet(rig, &self.things.put(0, sized(place, lerp(0.75, 1.0, smooth(0.0, 0.2, t)))), true, true, cam);
        }
        let hands = smooth(0.38, 0.66, t);
        let mut place = mix(&hangs(0.0, 0.0), &reads(0.0), hands);
        // Over its beak with it: to and fro.
        let rubs = smooth(WIPES - 0.22, WIPES, t);
        let swing = osc(t - WIPES, 2.4) * smooth(FLIES - 0.10, FLIES - 0.35, t);
        let face = shifted(axes, vec3(0.20 * swing, -0.02 - 0.16 * smooth(FLIES - 0.30, FLIES, t), 0.14), Quat::from_rotation_z(0.18 * swing) * Quat::from_rotation_z(PI));
        place = mix(&place, &(face * Affine3A::from_scale(vec3(0.9, 0.72, 1.0))), rubs);
        let u = part(FLIES, FLIES + 1.35, t);
        if u >= 1.0 {
            return;
        }
        if u > 0.0 {
            // It sails to the ground like any paper.
            let from = place.translation;
            let at = vec3(lerp(from.x, 1.38 * s, 1.0 - (1.0 - u).powi(3)), lerp(from.y, 0.14 - self.up, u.powf(1.3)), lerp(from.z, 0.45, u))
                + vec3(0.16 * (u * 11.0).sin() * u * (1.0 - u) * 4.0 * s, 0.26 * bump(part(0.0, 0.5, u)), 0.0);
            let turn = Quat::from_rotation_z(PI + 0.55 * (u * 11.0).cos() * (1.0 - 0.6 * u)) * Quat::from_rotation_x(-1.15 * smooth(0.0, 0.8, u));
            place = Affine3A::from_rotation_translation(turn, at);
        }
        sheet(rig, &self.things.put(0, sized(place, 1.0 - smooth(0.80, 1.0, u))), true, true, cam);
    }
    /// The present: from its beak to the ground beside it, two hops there, and away behind its back.
    fn present(&self, rig: &mut Rig, cam: &Cam, from: f32, lands: f32) {
        if self.gift == 0 {
            return;
        }
        let (t, s) = (self.t, self.side);
        let home = self.what == What::Home;
        let there = vec3(if home { 0.90 } else { 0.95 } * s, -self.up, 0.42);
        let beak = Vec3::from(rig.hook(Hook::Beak).translation) + vec3(0.0, if home { -0.24 } else { -0.10 }, 0.10);
        let mut size = 1.0;
        let (mut at, mut turn) = if home {
            // It carries it, and bows with it.
            size = smooth(from, from + 0.15, t);
            (beak.lerp(there, smooth(lands - 0.10, lands, t)), 0.12 * osc(t, 1.4) * smooth(lands, lands - 0.2, t))
        } else {
            let u = part(from, lands, t);
            size *= smooth(-0.1, 0.4, u);
            (beak.lerp(there, u) + Vec3::Y * 0.42 * bump(u), TAU * u * -s)
        };
        at.y += 0.13 * bump(part(lands, lands + 0.22, t)) + 0.05 * bump(part(lands + 0.22, lands + 0.36, t));
        turn += 0.25 * wig(t, 4.0, lands, lands + 0.6);
        let u = t - if home { 4.35 } else { 6.5 };
        // Pushed: past its side, and nobody sees where to.
        let goes = smooth(1.36, 1.90, u);
        at = at.lerp(vec3(0.10 * s, -self.up, -0.75), goes);
        at.x += 0.35 * s * bump(goes);
        size *= 1.0 - smooth(1.85, 2.0, u);
        if size <= 0.0 {
            return;
        }
        let place = Affine3A::from_rotation_translation(Quat::from_rotation_z(turn), at);
        gifts::draw(self.gift as usize - 1, rig, &self.things.put(2, sized(place, 1.15 * size)), cam);
    }

    /// Into the reeds behind it, and out of them again: it has been there and back.
    #[optimize(size)]
    fn home(&mut self, c: &mut Ctx) -> f32 {
        const SCORE: &[(f32, Sound, f32, f32)] = &[
            (0.05, Rustle, 0.75, 0.5), (1.05, Rustle, 1.3, 0.35), (OUT, Rustle, 0.90, 0.55), (OUT + 0.05, Return, 1.0, 0.6), (2.0, Step, 1.0, 0.4), (2.25, Step, 1.1, 0.4), (2.5, Step, 1.0, 0.4),
            (DOWN, Tick, 0.9, 0.5), (DOWN + 0.2, Tick, 1.1, 0.3), (5.8, Slide, 1.6, 0.4), (6.3, Chuckle, 1.1, 0.4),
        ];
        let (t, s) = (c.t, self.side);
        c.score(t - c.dt, t, SCORE);
        if c.at(DOWN) {
            self.keeps(c);
            c.soft.bounce(0.6);
        }
        if c.at(3.65) {
            grow::tell(c, "post.home");
        }
        // (And then nobody has asked.)
        if c.at(6.0) {
            grow::tell(c, "post.back");
        }
        self.reeds.up = back_out(part(0.0, 0.55, t)) * smooth(3.6, 3.0, t);
        self.reeds.sway = 0.22 * s * sways(t - 0.4, 2.0, 0.6) - 0.14 * s * sways(t - 2.2, 1.0, 0.8);
        self.reeds.open = 0.20 * smooth(1.0, 1.4, t) + 0.80 * smooth(OUT, OUT + 0.35, t) * smooth(3.1, 2.5, t);
        // How far behind them.
        let deep = 2.2 * smooth(0.0, 0.40, t) - 1.5 * smooth(0.85, 1.35, t) - 0.7 * smooth(OUT + 0.05, OUT + 0.75, t);
        let peep = Pose { squash: 0.88, lean: vec3(-0.34, 0.0, 0.0), head: vec3(0.30, 0.0, 0.12 * s), crane: vec3(0.0, 0.02, 0.16), curious: 0.0, ..Pose::default() };
        let mut p = pass(&Pose { curious: 0.0, ..Pose::default() }, &peep, smooth(0.0, 0.3, t) * smooth(OUT + 0.6, OUT, t), smooth(0.0, 0.3, t) * smooth(OUT + 0.6, OUT, t));
        deeper(&mut p, -deep);
        p.size = 1.0 - 0.24 * smooth(0.05, 0.35, t) * smooth(1.45, 0.95, t);
        // (Its toes would be seen below the stalks.)
        p.at.y += 0.16 * smooth(0.05, 0.35, t) * smooth(1.45, 0.95, t);
        sink(&mut p, smooth(0.0, 0.25, t) * smooth(1.35, 0.95, t));
        paddle(&mut p, t, smooth(OUT, OUT + 0.2, t) * smooth(OUT + 1.0, OUT + 0.75, t));
        // Nobody there? Good.
        p.face.look[0] = 0.9 * hold(t - 1.2, 0.45, 0.1, 0.15) * osc(t - 1.2, 1.6);
        let carries = (self.gift > 0) as u8 as f32 * smooth(OUT, OUT + 0.1, t) * smooth(DOWN, DOWN - 0.05, t);
        let bow = k!(t; 2.70 0, 3.05 1, 3.20 1, 3.55 0);
        p.yaw += s * 0.45 * bow;
        bows(&mut p, bow);
        p.beak = p.beak.max(0.13 * carries).max(0.22 * bump(part(DOWN - 0.03, DOWN + 0.18, t)));
        p.tail.x += 0.6 * osc(t, 5.0) * hold(t - 3.4, 0.6, 0.15, 0.3);
        if self.gift > 0 {
            self.tucks(&mut p, 4.35);
        } else {
            mien::SMUG.on(&mut p, hold(t - 3.6, 3.4, 0.2, 0.3));
        }
        *c.pose = p;
        BACK
    }

    /// Somebody else's: paper is paper.
    #[optimize(size)]
    fn wipes(&mut self, c: &mut Ctx) -> f32 {
        const SCORE: &[(f32, Sound, f32, f32)] = &[
            (0.02, Tick, 0.8, 0.6), (0.05, Muffled, 1.2, 0.5), (0.45, Rustle, 1.5, 0.6), (WIPES, Squeak, 1.2, 0.5), (WIPES + 0.21, Squeak, 1.0, 0.5), (WIPES + 0.42, Squeak, 1.25, 0.5),
            (WIPES + 0.63, Squeak, 1.0, 0.5), (WIPES + 0.84, Squeak, 1.3, 0.5), (FLIES, Whoosh, 1.4, 0.5), (FLIES + 0.45, Chuckle, 1.0, 0.4),
        ];
        let (t, s) = (c.t, self.side);
        c.score(t - c.dt, t, SCORE);
        if c.at(0.02) {
            c.soft.bounce(-1.3);
        }
        if c.at(FLIES + 0.15) {
            grow::tell(c, "post.not");
        }
        if t > WIPES && t < FLIES - 0.3 {
            c.soft.kick(Node::CheekL, vec3(0.7 * osc(t - WIPES, 2.4), 0.0, 0.0) * c.dt * 30.0);
            c.soft.kick(Node::CheekR, vec3(0.7 * osc(t - WIPES, 2.4), 0.0, 0.0) * c.dt * 30.0);
        }
        let p = &mut *c.pose;
        let snaps = k!(t; 0 0, 0.08 1, 0.40 0.7, 0.62 0);
        p.head.x += 0.20 * snaps;
        mien::SQUINT.on(p, hold(t, 0.45, 0.05, 0.15));
        p.beak = k!(t; 0 0.8, 0.05 0.06, 0.45 0.10, 0.60 0);
        // It reads a word of it. And looks at us.
        let reads = hold(t - 0.65, 0.45, 0.12, 0.1);
        mien::CURIOUS.on(p, reads);
        p.face.look = [0.0, -0.7 * reads];
        p.head.x -= 0.12 * reads;
        mien::SPEECHLESS.on(p, hold(t - 1.18, 0.35, 0.1, 0.1));
        let rubs = hold(t - WIPES + 0.15, 1.15, 0.15, 0.15);
        mien::BLISS.on(p, rubs);
        p.head.y -= 0.22 * rubs * osc(t - WIPES, 2.4);
        p.head.x += 0.06 * rubs;
        // Off with it; and the wings are dusted.
        let throws = k!(t; 2.95 0, 3.06 -0.5, 3.18 1, 3.5 0.2, 3.7 0);
        p.yaw += 0.30 * s * throws;
        let near = (s < 0.0) as usize;
        p.wing[near].raise += 1.2 * throws.max(0.0);
        p.wing[near].swing += 0.5 * throws.max(0.0);
        let after = hold(t - FLIES - 0.1, 1.1, 0.15, 0.3);
        mien::SMUG.on(p, after);
        p.face.look = [lerp(p.face.look[0], -0.8 * s, after), lerp(p.face.look[1], 0.1, after)];
        p.head.x += 0.10 * after;
        let high = 0.62 + 0.36 * smooth(WIPES - 0.22, WIPES, t);
        self.grip(c, high, smooth(0.42, 0.62, t) * smooth(FLIES + 0.05, FLIES - 0.05, t));
        WIPED
    }

    /// Its beak stays shut.
    fn refuses(&mut self, c: &mut Ctx) -> f32 {
        const SCORE: &[(f32, Sound, f32, f32)] = &[(0.08, Muffled, 0.9, 0.6), (0.62, Shake, 1.4, 0.3)];
        let (t, s) = (c.t, self.side);
        c.score(t - c.dt, t, SCORE);
        if c.at(0.5) {
            grow::tell(c, "post.no");
        }
        let p = &mut *c.pose;
        let shut = hold(t, 2.1, 0.12, 0.35);
        mien::HUFFY.on(p, shut);
        p.beak = 0.0;
        // Its face goes, its eyes stay on it.
        p.head.y += s * shut * (0.42 + 0.10 * hold(t - 0.55, 0.5, 0.05, 0.15) * osc(t, 5.0));
        p.head.x += 0.14 * shut;
        p.face.look = [-0.95 * s * shut, -0.25 * shut];
        p.lean.x += 0.05 * shut;
        p.squash += 0.04 * hold(t, 0.15, 0.06, 0.2);
        REFUSED
    }
}

/// For the studio: "sends", "reply", "gapes", "eats", "home", "not", "no"; "eats:3" brings the third present.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let (with, gift) = with.split_once(':').unwrap_or((with, "2"));
    let what = match with {
        "" | "sends" => What::Sends,
        "reply" => What::Reply,
        "eats" => What::Eats,
        "home" => What::Home,
        "not" => What::Wipes,
        "no" => What::Refuses,
        "gapes" => return Some(Box::new(Gapes::default())),
        _ => return None,
    };
    Some(Box::new(Post::new(what, gift.parse().ok()?, 0)))
}

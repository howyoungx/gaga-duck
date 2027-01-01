//! At work. It comes to work only to ask for leave: one strip of paper after the other it puts up on its little table, people stamp them,
//! and what stood on a strip comes true at once. So it gets lazier and lazier, with a stamp under it each time; and in the end it holds out
//! its own forehead to be approved.
//!
//! Here is what goes on between the two of them. What comes true, and how, is in truths.rs; how it ends in ends.rs; what it does before and
//! afterwards, and beside people who are at work themselves, in aside.rs. All of it goes by its own clock (`Work::u`), which stands still
//! while it looks at somebody who has poked it, unless something is in the air just then (`Work::flies`). Only the stamp goes by theirs: it
//! is in their hand.
use super::ink::{self, Ink, Pen, Spot};
use super::nudge::{Nudge, Wait};
use super::pad::Pad;
use super::{makes_room, Both, Deed, NONE};
use crate::acts::keys::osc;
use crate::acts::{Act, Ctx, Flow, Reach, Room, Touch};
use crate::bubble::Rect;
use crate::canvas::Canvas;
use crate::fx::{shade, Bit};
use crate::mesh::Mesh;
use crate::mien::{self, Mien};
use crate::pet::Means;
use crate::pose::Pose;
use crate::props::board::{Board, Side, Stuff};
use crate::props::chick::Chick;
use crate::props::desk::{self, HALF, TOP};
use crate::props::food::Food;
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Region, Rig, TILT};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{self, back_out, bump, glide, hold, lerp, Wob};
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

mod aside;
mod ends;
mod truths;

use truths::Does;

pub const DEED: Deed = Deed {
    name: "work",
    menu: "上班",
    lesson: true,
    far: |p| if p.times > 0 { format!("（批了 {} 张）", p.far) } else { "（它说请过假了）".into() },
    feels: ["在上班，主要是坐着", "在批假，批自己的"],
    says: &[
        ("work.ready", &["今天事很多，主要是坐。", "你盖章，我点头。", "这些都要批，不急。", "坐好了，上班。"]),
        ("work.nudge", &["盖这儿。", "差一个章。", "盖一下就行。", "章在你手边。"]),
        ("work.approved", &["我被批准了。", "这个章，有点凉。", "额头这个，生来就有。", "准了。准什么再说。"]),
        ("work.rest", &["歇好了。……就这么一下。", "没偷懒，在审批自己。", "两只脚都在休假。", "躺着想，想得远。"]),
        ("work.flip", &["躺着也算在岗。", "桌子先躺的。", "脚也批准了。", "我在下面办公。"]),
        ("work.forgot", &["下班。……玉米忘拿了。", "鸭走了，玉米没走。", "差点白上一天班。", "刚才不算，重新下班。"]),
        ("work.covers", &["这张别看，直接盖。", "盖就好，字不重要。", "内容我替你看过了。", "小事，小事。"]),
        ("work.belly", &["盖歪了，歪得好。", "肚皮也批了。", "盖我了。……准。", "这张会动，正常。"]),
        ("work.jam", &["路上堵，堵在我这儿。", "桌子不想来。", "前面有只脚。", "堵着呢，不急。"]),
        ("work.meets", &["先开个会。我，和我。", "会上没人反对。", "刚开完，再开一个。", "会开完了，很圆满。"]),
        ("work.solo", &["都同意歇着。", "点头就是盖章。", "桌子也准了。", "今天批的，全是我的。"]),
        ("work.no", &["今天请假。……先坐会儿。", "我没上班。", "不去。桌子替我去。", "脚来了，我没来。"]),
        ("work.paper", &["有条子，盖过章的。", "这事批过了，看章。", "我有假条，很正式。", "假还没休完。"]),
        ("work.next", &["昨天的假，还剩一半。", "昨天那些，都办完了。", "章还在，我就还在。", "今天先不坐班，站着。"]),
    ],
    ends: &["face", "flip", "ding"],
    rare: &["chick"],
    low: 0.31,
    balks: &[
        ("work.closed", || Box::new(aside::Balks::new(aside::Way::Closed))),
        ("work.jam", || Box::new(aside::Balks::new(aside::Way::Jam))),
        ("work.meets", || Box::new(aside::Balks::new(aside::Way::Meets))),
    ],
    seen: |p, t, k, side| {
        // Who, it? It knows nobody of that name.
        let hears = hold(t, 0.48, 0.05, 0.18) * k;
        p.squash += 0.07 * hears;
        p.head.x += 0.10 * hears;
        let turns = util::smooth(0.26, 1.10, t) * k;
        p.yaw -= 0.75 * side * turns;
        p.head.y -= 0.30 * side * turns;
        face(p, &mien::CURIOUS, -0.9 * side, 0.5, turns);
        p.face.purse = p.face.purse.max(0.9 * turns);
    },
    mark: Some((1200.0, || Box::new(aside::Approved::default()))),
    next: Some(|| Box::new(aside::Yesterday::default())),
    along: Some(|| Box::new(aside::Busy::default())),
    new: |with| Box::new(Work::new(with)),
    ..NONE
};

/// What it need not do for a while once people have stamped that: the names of those deeds (`Does::Leave`, `Memory::leave`); and how it
/// shows them the paper when they want it all the same.
pub(super) const LEAVES: [&str; 2] = ["bath", "gym"];
#[optimize(size)]
pub(super) fn excuse(k: usize) -> Box<dyn Act> {
    Box::new(aside::Excuse::new(k))
}

// ---- the strips ----

/// How large a strip is, and the letters on it (duck units). Forty things it asks for; each is said about itself only.
pub const STRIP: Vec2 = vec2(1.16, 0.46);
const SIZE: f32 = 0.22;
/// And where a stamp stands on it already, or will: behind the words, and not on them. (They end in blanks, for that.)
const SIGNED: f32 = 0.152;
const SIGNS: Vec2 = vec2(0.42, -0.01);

struct Slip(&'static str, Does);
const DECK: [Slip; 41] = [
    Slip("玉米一根", Does::Corn), Slip("给左脚放假", Does::Left), Slip("右脚也放假", Does::Right), Slip("上班时躺着", Does::Lies),
    Slip("玉米两根", Does::Two), Slip("早饭吃两回", Does::Corn),
    Slip("打盹带工资", Does::Naps), Slip("开会改睡觉", Does::Naps), Slip("午觉睡到晚", Does::Lies), Slip("桌子换成床", Does::Naps),
    Slip("下雨算下班", Does::Rain), Slip("本鸭是领导", Does::Chief), Slip("呆毛升一级", Does::Tuft(false)), Slip("发呆有奖金", Does::Bonus),
    Slip("先盖后看", Does::Later), Slip("云朵归我管", Does::Cloud), Slip("呆毛当经理", Does::Tuft(true)), Slip("倒着也算准", Does::Upside),
    Slip("今天不洗澡", Does::Leave(0)), Slip("今天不健身", Does::Leave(1)),
    Slip("周一改周六", Does::Keeps), Slip("周一不算数", Does::Keeps), Slip("捏脸要排队", Does::Keeps), Slip("枕头算同事", Does::Keeps),
    Slip("影子也下班", Does::Keeps), Slip("风来就停工", Does::Keeps), Slip("月亮值夜班", Does::Keeps), Slip("多晒一会儿", Does::Keeps),
    Slip("水塘归我踩", Does::Keeps), Slip("尾巴当助理", Does::Keeps), Slip("豆子加工资", Does::Keeps), Slip("天黑前收工", Does::Keeps),
    Slip("走路算出差", Does::Keeps), Slip("西瓜分一半", Does::Keeps), Slip("晚点再说", Does::Keeps), Slip("同意上一张", Does::Keeps),
    Slip("这张没有字", Does::Keeps), Slip("椅子也歇歇", Does::Keeps), Slip("明天也这样", Does::Keeps), Slip("章归我保管", Does::Keeps),
    // (Not one of the forty: it does not want this one to be read.)
    Slip("玉米一车", Does::Cart),
];
/// Where they are in there: what is asked for in the first round, one after the other; the same feet; what comes first and last in all
/// other rounds; what makes a show; what gets it off for a day; and those that are only put away.
const FIRST: [usize; 4] = [0, 1, 2, 3];
const FEET: [usize; 2] = [1, 2];
const CORN: [usize; 3] = [4, 0, 5];
const NAPS: [usize; 5] = [6, 8, 7, 3, 9];
const SHOWS: [usize; 9] = [10, 11, 13, 14, 12, 1, 15, 17, 16];
const LEAVE: [usize; 2] = [18, 19];
const KEEPS: std::ops::Range<usize> = 20..40;
const CART: usize = 40;
/// What it wants in the end; and what is left of all that.
const ME: &str = "批准我";
const NOTE: &str = "请假条";

/// What is on the little plate at its table, from day to day; and on the back of it.
const RANKS: [&str; 5] = ["实习", "组长", "主任", "经理", "领导"];
#[optimize(size)]
fn rank(step: u32) -> usize {
    (step as usize).min(RANKS.len() - 1)
}
const CHIEF: &str = "领导";

/// What may come in between, once in a round (`Both::pick`).
const SLIPS: [&str; 4] = ["feet", "covers", "naps", "snatch"];

// ---- where everything is ----

const CROSS: Vec2 = Vec2::new(1.30, 1.95);
/// So much picture it takes, to the left, to the right and upwards, while it only sits there (`Work::measures`).
const SEAT: Vec3 = vec3(1.45, 1.55, 2.30);
/// So far all of it reaches to either side, its cross too.
const REACHES: f32 = 1.50;
/// The table; a strip on it, and how far that leans back; the stamp, when nobody has it.
const TABLE: Vec3 = vec3(0.0, 0.0, 0.80);
const HOLD: Vec3 = vec3(0.0, 0.624, 1.008);
const LEANS: f32 = -0.227;
const RESTS: Vec3 = vec3(1.14, 0.0, 0.98);
/// Whoever presses so near to it there (from its middle, on the stage) takes it from there. So far a cushion reaches under it, for that
/// (`front`): a little less, for if it touched the edge of the picture a larger one would be drawn.
const TAKES: f32 = 0.32;
const CUSHION: f32 = 0.26;
/// In their hand it is so far to the right of their pointer, and above it: what they point at can be seen. And while they point at its
/// strip or at its face it hangs to the right of those, at the height of their hand: from there it comes down where they press.
const BESIDE: Vec2 = vec2(0.34, 0.06);
const CLEAR: f32 = 0.82;
/// They have not moved for so many seconds, and there is nothing to be stamped: then it goes back to its place.
const IDLE: f32 = 0.35;
/// So many seconds of a round they may stamp the table, or only hold the stamp, and it waits for them. Then nothing but its strips count, or
/// it would never come to its end.
const PLAYS: f32 = 25.0;
/// From the middle of a strip to its front.
const FRONT: f32 = 0.060;

/// One of its things, wherever it is. Its size is 1 as it is; 0: there is none.
#[derive(Clone, Copy, Debug)]
struct Thing {
    at: Vec3,
    turn: Quat,
    size: f32,
}
/// Turned to the right, its top towards us, and leaning to the left (radians).
#[optimize(size)]
fn turned(right: f32, fore: f32, left: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, right, fore, left)
}
impl Thing {
    const NONE: Thing = Thing { at: Vec3::ZERO, turn: Quat::IDENTITY, size: 0.0 };
    const fn new(at: Vec3, turn: Quat) -> Thing {
        Thing { at, turn, size: 1.0 }
    }
    #[optimize(size)]
    fn sized(self, size: f32) -> Thing {
        Thing { size, ..self }
    }
    /// Between two places. What is not there yet, or not any more, comes from nowhere in particular.
    #[inline(never)]
    #[optimize(size)]
    fn mix(&self, o: &Thing, t: f32) -> Thing {
        let a = if self.size > 0.0 { *self } else { Thing { size: 0.0, ..*o } };
        let b = if o.size > 0.0 { *o } else { Thing { size: 0.0, ..a } };
        Thing { at: a.at.lerp(b.at, t), turn: a.turn.slerp(b.turn, t), size: lerp(a.size, b.size, t) }
    }
    /// The same in one hop, `k` of the way.
    #[optimize(size)]
    fn hops(&self, o: &Thing, k: f32) -> Thing {
        let mut m = self.mix(o, k);
        m.at.y += 0.42 * bump(k);
        m
    }
    #[optimize(size)]
    fn place(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(Vec3::splat(self.size.max(1e-3)), self.turn, self.at)
    }
    #[optimize(size)]
    fn there(&self) -> bool {
        self.size > 0.04
    }
}
/// On its table, before its chest.
#[optimize(size)]
fn held() -> Thing {
    Thing::new(HOLD, turned(0.0, LEANS, 0.0))
}

/// Everything that is there with it.
#[derive(Clone, Copy)]
struct Set {
    table: Thing,
    strip: Thing,
    corn: Thing,
    leaf: Thing,
    /// So much of the leaf lies on its face, and not where it is said to be. The same for the note.
    worn: f32,
    /// The plate has been turned round so far (0 to 1).
    chief: f32,
}
impl Set {
    const NONE: Set = Set { table: Thing::NONE, strip: Thing::NONE, corn: Thing::NONE, leaf: Thing::NONE, worn: 0.0, chief: 0.0 };
    #[optimize(size)]
    fn mix(&self, o: &Set, t: f32) -> Set {
        let f = |a: &Thing, b: &Thing| a.mix(b, t);
        Set {
            table: f(&self.table, &o.table), strip: f(&self.strip, &o.strip), corn: f(&self.corn, &o.corn), leaf: f(&self.leaf, &o.leaf),
            worn: lerp(self.worn, o.worn, t), chief: lerp(self.chief, o.chief, t),
        }
    }
}

/// The plane on which a thing is stamped: z = 0 is its surface, y is up there as one reads it.
#[optimize(size)]
fn paper(strip: &Thing) -> Affine3A {
    strip.place() * Affine3A::from_translation(Vec3::Z * FRONT)
}
#[optimize(size)]
fn wood(table: &Thing) -> Affine3A {
    table.place() * Affine3A::from_rotation_translation(Quat::from_rotation_x(-FRAC_PI_2), Vec3::Y * (TOP + 0.004))
}
/// Where somebody who presses at this place of the stage meets such a plane, in its own axes.
#[optimize(size)]
fn meets(at: Vec2, plane: &Affine3A) -> Vec2 {
    let [a, b] = [2.0, 0.0].map(|near| plane.inverse().transform_point3(under(at, near)));
    let d = a.z - b.z;
    a.lerp(b, if d.abs() < 1e-4 { 0.5 } else { a.z / d }).truncate()
}
/// What is seen at this place of the stage, so near.
#[optimize(size)]
fn under(at: Vec2, near: f32) -> Vec3 {
    let cam = Cam::new(0.0, 0.0, 100.0, TILT);
    cam.place(vec2(at.x, -at.y) * 100.0, near)
}
/// And where a spot of the stage is seen, as a press there tells it (`Act::wants`).
#[optimize(size)]
fn seen(p: Vec3) -> Vec2 {
    let cam = Cam::new(0.0, 0.0, 100.0, TILT);
    cam.stage(cam.at(p))
}

// ---- the stamp ----

/// Down it goes in no time; there it stays for a moment, pressed flat; and up it springs.
const DOWN: f32 = 0.07;
const STAYS: f32 = 0.05;
const SPRINGS: f32 = 0.15;
/// Prints on the table, and on the duck, go within so many seconds.
const FADES: f32 = 3.0;

/// What it comes down on, and where there.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    Paper(Vec2),
    Wood(Vec2),
    Forehead,
    /// Somewhere else on the duck (on the stage).
    Skin(Vec2),
}

#[derive(Clone, Copy, Debug)]
struct Press {
    on: On,
    /// Where it comes from, and where it goes: where it touches down, and how far its handle leans towards us.
    from: Thing,
    to: Thing,
    askew: f32,
    t: f32,
    landed: bool,
}

/// A print on something flat.
#[derive(Clone, Copy, Debug)]
struct Print {
    wood: bool,
    at: Vec2,
    askew: f32,
    t: f32,
}

/// They have taken the stamp from its place, and have not let go: where they have pressed, and where they are now.
#[derive(Clone, Copy, Debug)]
struct Grab {
    from: Vec2,
    at: Vec2,
}

/// The lines of such a print as a thing of its own, `fresh` as it was, on something of this colour.
#[optimize(size)]
fn print(rig: &mut Rig, plane: &Affine3A, at: Vec2, askew: f32, fresh: f32, on: u32, cam: &Cam) {
    thread_local!(static MADE: Mesh = {
        let mut m = Mesh::default();
        let half = 0.5 * ink::STAMP.wide;
        for line in ink::print() {
            let first = m.pos.len();
            for i in 0..line.len() {
                let way = (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)]).normalize_or(Vec2::X);
                for s in [-half, half] {
                    desk::corner(&mut m, (line[i] + way.perp() * s).extend(0.0), Vec3::Z, hex(ink::STAMP.colour));
                }
            }
            desk::skin(&mut m, first, 2, false, false);
        }
        m
    });
    let place = *plane * Affine3A::from_rotation_translation(Quat::from_rotation_z(askew), at.extend(0.0));
    MADE.with(|m| {
        if fresh >= 1.0 {
            rig.add(m, &place, Paint::GENTLE, cam);
        } else if fresh > 0.02 {
            let mut m = m.clone();
            m.col.iter_mut().for_each(|c| *c = hex(on).lerp(*c, fresh));
            rig.add(&m, &place, Paint::GENTLE, cam);
        }
    });
}

// ---- the act ----

/// What it is at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// Its table comes trotting in, and there it sits.
    Comes,
    /// It has not put its feet on the table, not at all.
    Sneaks,
    /// A strip stands there and waits for the stamp.
    Waits,
    /// What was on it comes true.
    True(Does),
    /// Nobody stamps: it takes the stamp into its own beak.
    Alone,
    /// Here is its forehead.
    Offers,
    /// And there the print is.
    Approved,
    End(&'static str),
}

pub struct Work {
    both: Both,
    at: At,
    /// Seconds since that has begun, and since the step before.
    u: f32,
    dt: f32,
    /// How everything was when that began, and how fast it glides over from there.
    old: Option<(Pose, Set, [Reach; 2])>,
    glides: f32,
    /// People know how it goes; and it has begun.
    knows: bool,
    begun: bool,
    over: bool,

    /// What it asks for in this round, which of them is up, and how many have been stamped.
    round: Vec<usize>,
    n: usize,
    done: u32,
    /// Which of `SLIPS` comes in between, and before which strip.
    slip: Option<usize>,
    slip_at: usize,
    /// How often people have stamped something; and since they have come and gone.
    hands: u32,
    wait: Wait,
    shows: f32,
    /// They have pressed something while it was busy: it need not go on about that.
    hurry: bool,
    /// Where their pointer was, and for how many seconds it has not moved from there. And it is somewhere here now.
    was: Vec2,
    still: f32,
    near: bool,

    set: Set,
    /// What it holds the strip with; its feet are so far up on the table; and so far it leans back. All that glides.
    reach: [Reach; 2],
    feet: [bool; 2],
    foot: [f32; 2],
    back: f32,
    sits: f32,
    /// It has lain down; and so far the corn has fallen off the table: there it stays.
    lies: bool,
    fell: f32,
    /// How the leaf lies on its face: so far off it, turned back by so much, and turned round by so much.
    lift: (Vec3, Vec2),
    /// Seconds since a stamp has shaken it out of its sleep; and it is the chief for the rest of this round.
    woken: f32,
    chief: bool,
    grain: Option<Thing>,
    /// Which strip was up when it began to stamp them itself; and where its corn was when it lost that.
    alone_from: usize,
    flung: Thing,
    /// Seconds since `old`.
    since: f32,
    /// It is half asleep, 0 to 1; its foot is before the words, 0 to 1; it has pulled the strip away: seconds since then.
    dozes: f32,
    covers: f32,
    /// Its eyes go from the stamp to people and back in one jump, and its head comes after them.
    heads: f32,
    snatched: Option<f32>,
    /// A blow has shaken the table: how far down it is, and seconds since then.
    shakes: Wob,
    blow: f32,
    bites: usize,
    pops: Option<(Vec3, f32)>,
    /// Corn that is not on its table: where, how it is turned, and how large; and seconds since a whole cart of it has come down.
    rains: Vec<(Vec3, f32, f32)>,
    heap: Option<f32>,

    stamp: Thing,
    /// Late to the side it leans; pressed flat, 1 it is not; and so much of it is in its beak, or stuck on its forehead.
    sway: Wob,
    flat: f32,
    beaked: f32,
    stuck: f32,
    /// The stamp lies here, and nobody has it (an ending has thrown it).
    thrown: Option<Thing>,
    press: Option<Press>,
    /// They hold it by its handle; or they have taken it with a click, and their pointer has not left its place since.
    grab: Option<Grab>,
    taken: bool,
    /// So many seconds it has gone along with what they point at.
    along: f32,
    /// Fingers were on the duck a moment ago.
    held: bool,
    prints: Vec<Print>,
    inks: Vec<(Ink, Spot, f32)>,
    /// The one on its forehead: seconds since then. And before that: here is where.
    approved: Option<(Ink, f32)>,
    here: Option<Ink>,

    ends: ends::Ends,
    boards: [Board; 2],
    rank: usize,
    chick: Option<Chick>,
    /// So far it moves in before it sits down.
    aside: f32,
    /// So far everything reaches in this scene: to the left, to the right and upwards.
    far: Vec3,
    /// Seconds since it was cut short.
    gone: Option<f32>,
}

// What acting is full of. As in util.rs and mien.rs, but there is one copy of each: whoever opens the page waits until all of it is there.
// (For the same reason all of this act is built for size: a picture costs what is drawn in it, and not what is thought about it.)
#[inline(never)]
#[optimize(size)]
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    util::smooth(a, b, x)
}
#[inline(never)]
#[optimize(size)]
fn part(a: f32, b: f32, x: f32) -> f32 {
    util::part(a, b, x)
}
/// This face, `k` of the way, and it looks there: right and up, -1 to 1.
#[inline(never)]
#[optimize(size)]
fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}
#[optimize(size)]
fn mix(a: &[Reach; 2], b: &[Reach; 2], t: f32) -> [Reach; 2] {
    std::array::from_fn(|i| {
        let (a, b) = (&a[i], &b[i]);
        // (A wing that does nothing yet comes from nowhere in particular.)
        let a = if a.grip > 0.0 { *a } else { Reach { grip: 0.0, ..*b } };
        let b = if b.grip > 0.0 { *b } else { Reach { grip: 0.0, ..a } };
        Reach { to: a.to.lerp(b.to, t), along: a.along.lerp(b.along, t), out: a.out.lerp(b.out, t), round: lerp(a.round, b.round, t), grip: lerp(a.grip, b.grip, t) }
    })
}
/// A wing at each end of a strip, wherever that is.
#[inline(never)]
#[optimize(size)]
fn grips(strip: &Thing, grip: [f32; 2]) -> [Reach; 2] {
    let place = strip.place();
    // (Also when it stands there the wrong way round, or on its head: each wing has the end on its own side.)
    let side = (3.0 * place.matrix3.x_axis.x / strip.size.max(1e-3)).clamp(-1.0, 1.0);
    std::array::from_fn(|i| {
        let m = [1.0f32, -1.0][i];
        Reach {
            to: place.transform_point3(vec3(0.61 * m * side, 0.02, -0.01)), along: vec3(-0.5 * m, 0.5, 0.75), out: vec3(m, 0.1, 0.3), round: 0.0,
            grip: if strip.there() { grip[i] } else { 0.0 },
        }
    })
}

impl Work {
    #[optimize(size)]
    pub fn new(with: &str) -> Self {
        let mid = |size: Vec2| Board::new(size, -0.5 * size.y, Stuff::Paper);
        Work {
            both: Both::new("work", with),
            at: At::Comes,
            u: 0.0,
            dt: 0.0,
            old: None,
            glides: 0.18,
            knows: false,
            begun: false,
            over: false,
            round: Vec::new(),
            n: 0,
            done: 0,
            slip: None,
            slip_at: 99,
            hands: 0,
            wait: Wait::default(),
            shows: 9.0,
            hurry: false,
            was: Vec2::ZERO,
            still: 9.0,
            near: false,
            set: Set::NONE,
            reach: Default::default(),
            feet: [false; 2],
            foot: [0.0; 2],
            back: 0.0,
            sits: 0.0,
            lies: false,
            fell: 0.0,
            lift: (Vec3::ZERO, Vec2::ZERO),
            woken: 9.0,
            chief: false,
            grain: None,
            alone_from: 0,
            flung: Thing::NONE,
            since: 9.0,
            dozes: 0.0,
            covers: 0.0,
            heads: 0.0,
            snatched: None,
            shakes: Wob::default(),
            blow: 9.0,
            bites: 0,
            pops: None,
            rains: Vec::new(),
            heap: None,
            stamp: Thing::NONE,
            sway: Wob::default(),
            flat: 1.0,
            beaked: 0.0,
            stuck: 0.0,
            thrown: None,
            press: None,
            grab: None,
            taken: false,
            along: 0.0,
            held: false,
            prints: Vec::new(),
            inks: Vec::new(),
            approved: None,
            here: None,
            ends: ends::Ends::default(),
            boards: [mid(STRIP), mid(aside::PLATE)],
            rank: 0,
            chick: None,
            aside: 0.0,
            far: SEAT,
            gone: None,
        }
    }
    /// The one step in which that moment of its clock comes.
    #[inline(never)]
    #[optimize(size)]
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    /// The same, and it can be heard.
    #[inline(never)]
    #[optimize(size)]
    fn sounds(&self, c: &mut Ctx, at: f32, sound: Sound, pitch: f32, gain: f32) -> bool {
        let now = self.now(at);
        if now {
            c.sound(sound, pitch, gain);
        }
        now
    }
    /// From here on it is at that, and glides over within so many seconds.
    #[inline(never)]
    #[optimize(size)]
    fn go(&mut self, at: At, glides: f32, pose: &Pose) {
        (self.at, self.u, self.since, self.glides) = (at, 0.0, 0.0, glides);
        self.old = Some((*pose, self.set, self.reach));
        self.shows = 9.0;
        self.hurry = false;
        self.far = SEAT;
    }
    #[optimize(size)]
    fn begin(&mut self, c: &mut Ctx) {
        let past = self.both.past(c);
        self.knows = past.times >= 2;
        self.wait = Wait::new(self.knows);
        self.rank = rank(past.step);
        self.aside = makes_room(c, [REACHES; 2]);
        // What they have asked for by name comes in that order (the studio, and tests).
        let asked: Vec<&str> = self.both.with.split('+').collect();
        let named: Vec<usize> = asked.iter().filter_map(|w| DECK.iter().position(|s| s.0 == *w)).collect();
        let whole = !asked.contains(&"none");
        self.round = if !named.is_empty() {
            named
        } else if self.both.tired() {
            vec![NAPS[c.bags.draw("work.naps", NAPS.len(), c.rng)]]
        } else if past.times == 0 {
            FIRST.to_vec()
        } else {
            let corn = CORN[c.bags.draw("work.corn", CORN.len(), c.rng)];
            let show = SHOWS[c.bags.draw("work.shows", SHOWS.len(), c.rng)];
            let nap = NAPS[c.bags.draw("work.naps", NAPS.len(), c.rng)];
            // The second time it sees to it that it need not wash for a while, or not lift anything; and now and then again.
            let free = past.times == 1 || c.rng.chance(0.3);
            let other = if show == FEET[0] {
                FEET[1]
            } else if free {
                LEAVE[c.bags.draw("work.leave", 2, c.rng)]
            } else {
                KEEPS.start + c.bags.draw("work.keeps", KEEPS.len(), c.rng)
            };
            vec![corn, show, other, nap]
        };
        // Whoever has just waited for it has seen enough of that.
        if self.round.len() > 2 && !c.memory.sulks.balked && whole {
            let k = self.both.pick(c, "work.slip", &SLIPS);
            self.slip = Some(k);
            self.slip_at = if k == 0 { 1 } else { 2 };
            if SLIPS[k] == "covers" {
                self.round.insert(2, CART);
            }
        }
    }
    #[optimize(size)]
    fn does(&self) -> Does {
        self.round.get(self.n).map_or(Does::Keeps, |k| DECK[*k].1)
    }
    #[optimize(size)]
    fn slips(&self, what: &str) -> bool {
        self.n == self.slip_at && self.slip.is_some_and(|k| SLIPS[k] == what)
    }
    /// What stands on the strip that is up, and on its back.
    #[optimize(size)]
    fn words(&self) -> [&'static str; 2] {
        match self.at {
            At::Comes => ["", ""],
            At::Offers | At::Approved => [ME, ""],
            At::End("gift") => [ends::GIFT, ""],
            At::End(_) => [if self.ends.other { ends::CHICK } else { NOTE }, ""],
            _ => [self.round.get(self.n).map_or("", |k| DECK[*k].0), ""],
        }
    }
    /// Where the strip that is up is stamped: on the side that people see. That is its back while it stands there the wrong way round.
    #[optimize(size)]
    fn front(&self, strip: Affine3A) -> Affine3A {
        let back = matches!(self.at, At::Waits | At::True(_)) && self.does() == Does::Later;
        strip * Affine3A::from_rotation_translation(if back { Quat::from_rotation_y(PI) } else { Quat::IDENTITY }, Vec3::Z * if back { -FRONT } else { FRONT })
    }

    // ---- their hand ----

    /// Where their pointer is on the stage, if it is anywhere near.
    #[optimize(size)]
    fn pointer(&self, c: &Ctx) -> Option<Vec2> {
        let p = c.hand.pointer.filter(|_| c.means != Means::Touch)?;
        let at = (p - c.spot) * vec2(1.0, -1.0) / c.unit;
        ((-1.45..1.50).contains(&at.x) && (-0.15..1.85).contains(&at.y)).then_some(at)
    }
    /// The stamp stands at its place now, or it would if nobody pointed there: whoever presses not further from here than `TAKES` means it.
    #[optimize(size)]
    fn stand(&self) -> Option<Vec2> {
        let there = self.beaked < 0.5 && self.stuck <= 0.0 && self.thrown.is_none() && self.stamp.size > 0.8 && !matches!(self.at, At::End(_));
        there.then(|| seen(RESTS + Vec3::Y * 0.2))
    }
    #[optimize(size)]
    fn home(&self, at: Vec2) -> bool {
        self.stand().is_some_and(|q| q.distance(at) < TAKES)
    }
    /// So much further than its edge a strip can be pressed (duck units).
    #[optimize(size)]
    fn wide(&self, c: &Ctx) -> f32 {
        (if c.means == Means::Touch { 24.0 } else { 10.0 }) * c.area.scale / c.unit
    }
    /// The strip is up, and can be stamped.
    #[optimize(size)]
    fn open(&self) -> bool {
        self.set.strip.size > 0.6 && match self.at {
            At::Waits | At::Alone => true,
            At::Offers => self.u < LAYS,
            At::True(_) => self.u < 0.40,
            _ => false,
        }
    }
    /// It wants its forehead approved, or has just got that: is this there? Who presses there means that, and does not poke the duck.
    #[optimize(size)]
    fn brow(&self, at: Vec2) -> bool {
        matches!(self.at, At::Offers | At::Approved) && ((at - vec2(0.0, 1.38)) / vec2(0.62, 0.40)).length() < 1.0
    }
    /// What the stamp comes down on when they press here, and how it stands there.
    #[optimize(size)]
    fn aims(&self, c: &Ctx, at: Vec2) -> (On, Thing) {
        let stands = |at: Vec3, fore: f32| Thing::new(at, turned(0.0, fore, 0.0));
        // (Some are quicker than the duck: that counts as soon as anybody has been able to read what it wants.)
        if self.at == At::Offers && self.u > READ && self.brow(at) {
            let spot = c.skin.dot(vec2(0.0, 1.36)).map_or(vec3(0.0, 1.45, 0.85), |d| c.skin.stands(&d));
            return (On::Forehead, stands(spot, 0.95));
        }
        let wide = self.wide(c);
        let plane = self.front(self.set.strip.place());
        let q = meets(at, &plane);
        if self.open() && q.x.abs() < 0.5 * STRIP.x + wide && q.y.abs() < 0.5 * STRIP.y + wide {
            // (A print does not hang over the edge.)
            let to = q.clamp(vec2(-0.44, -0.10), vec2(0.44, 0.10));
            return (On::Paper(to), stands(plane.transform_point3(to.extend(0.0)), 1.12));
        }
        let plane = wood(&self.set.table);
        let q = meets(at, &plane);
        if self.set.table.size > 0.6 && q.x.abs() < HALF.x + 0.10 && q.y.abs() < HALF.y + 0.12 {
            let to = q.clamp(vec2(-0.66, -0.20), vec2(0.66, 0.16));
            return (On::Wood(to), stands(plane.transform_point3(to.extend(0.0)), 0.25));
        }
        let on = c.skin.dot(at).map(|d| c.skin.stands(&d)).unwrap_or(under(at, 1.0));
        (On::Skin(at), stands(on, 0.95))
    }
    /// They press: down it goes, wherever that is.
    #[optimize(size)]
    fn presses(&mut self, c: &mut Ctx, at: Vec2) {
        // The one before has not even landed: then it does so now.
        if let Some(q) = self.press.take().filter(|q| !q.landed) {
            self.lands(c, q);
        }
        let goes_on = self.both.t > PLAYS && !matches!(self.aims(c, at).0, On::Paper(_) | On::Forehead);
        if self.at == At::Alone && self.u < self.awake() {
            if goes_on {
                // (The stamp is in its beak. That was only their hand on the table.)
                (self.shakes.v, self.blow) = (-0.8, 0.0);
                c.soft.bounce(-0.5);
                c.sound(Sound::Thud, 1.0, 0.45);
                c.fx.pop(Bit::Puff, at, c.rng);
                return;
            }
            // There they are after all: the stamp is theirs, and what stands there is what they stamp. Has it stamped that already? Then
            // the next one is.
            (self.beaked, self.thrown) = (0.0, None);
            let left = self.open() && !self.prints.iter().any(|p| !p.wood);
            if !left {
                self.n = (self.alone_from + self.alone_done()).min(self.round.len());
            }
            self.feet = [self.n >= 2, self.n >= 3];
            self.wait = Wait::new(true);
            if !left {
                c.sound(Sound::Pop, 0.9, 0.35);
                self.turn(c);
                return;
            }
            self.go(At::Waits, 0.14, c.pose);
            self.u = 0.36;
        }
        if !matches!(self.at, At::End(_)) {
            let (on, to) = self.aims(c, at);
            // (A strip that stands on its head is stamped the right way up all the same.)
            let over = if matches!(on, On::Paper(_)) && self.does() == Does::Upside { PI } else { 0.0 };
            self.press = Some(Press { on, from: self.stamp, to, askew: over + c.rng.range(-0.14, 0.14), t: 0.0, landed: false });
            if self.slips("snatch") && self.at == At::Waits && matches!(on, On::Paper(_)) && self.snatched.is_none() {
                // Away with it! What it was meant to hit is its belly now. (How that goes on: `snatches`.)
                self.snatched = Some(0.0);
                let (at, belly) = (seen(to.at), Rig::place(c.pose, vec3(0.05, 0.62, 0.90)));
                self.press = self.press.map(|q| Press { on: On::Skin(at), to: Thing { at: belly, ..q.to }, ..q });
            }
        }
        self.hurry |= matches!(self.at, At::True(_) | At::Sneaks);
        self.hands += 1;
        self.shows = 9.0;
        if !goes_on {
            self.wait = Wait::new(true);
        }
    }
    /// Bang.
    #[optimize(size)]
    fn lands(&mut self, c: &mut Ctx, q: Press) {
        let at = seen(q.to.at);
        let pitch = c.rng.range(0.94, 1.06);
        match q.on {
            On::Paper(to) => {
                self.prints.push(Print { wood: false, at: to, askew: q.askew, t: 0.0 });
                self.blows(c, at, 1.0);
                c.sound(Sound::Thud, 1.35 * pitch, 0.55);
                c.sound(Sound::Bonk, 0.80 * pitch, 0.40);
                if self.at == At::Waits {
                    // That is dealt with, and so is what it has said about it.
                    c.bubble.hush();
                }
                self.stamped(c);
            }
            On::Wood(to) => {
                self.prints.push(Print { wood: true, at: to, askew: q.askew, t: 0.0 });
                self.blows(c, at, 0.8);
                c.sound(Sound::Thud, 1.1 * pitch, 0.55);
            }
            On::Forehead => self.approve(c),
            On::Skin(to) => {
                if let Some(spot) = Spot::under(&c.skin, to) {
                    self.inks.push((Ink::stamp(c.skin.rig, &spot, q.askew), spot, 0.0));
                    c.sound(Sound::DuangBelly, 1.15 * pitch, 0.5);
                    c.soft.kick(if to.y < 1.0 { Node::Belly } else { Node::Head }, vec3(0.0, -0.3, -1.4));
                } else {
                    c.sound(Sound::Tick, 0.8 * pitch, 0.35);
                }
                self.dots(c, at, 3);
                if self.snatched.is_some() && self.at == At::Waits {
                    c.soft.kick(Node::Belly, vec3(0.0, -0.6, -2.2));
                }
            }
        }
        if self.prints.len() > 12 {
            self.prints.remove(0);
        }
        if self.inks.len() > 4 {
            self.inks.remove(0);
        }
        // (By now it is somewhere else, or it stays for a moment.)
        self.press = Some(Press { landed: true, ..q });
    }
    /// The table jumps, all that stands on it as well, and so does the duck; and there are a few drops of red ink.
    #[optimize(size)]
    fn blows(&mut self, c: &mut Ctx, at: Vec2, how: f32) {
        self.shakes.v = -1.25 * how;
        self.blow = 0.0;
        c.soft.bounce(-0.8 * how);
        self.dots(c, at, 4);
    }
    #[optimize(size)]
    fn dots(&self, c: &mut Ctx, at: Vec2, n: usize) {
        for _ in 0..n {
            let by = vec2(c.rng.range(-0.13, 0.13), c.rng.range(-0.02, 0.10));
            c.fx.pop(Bit::Crumb(ink::STAMP.colour), at + by, c.rng);
        }
    }
    /// The strip that is up has its stamp: once is enough, and twice is as good.
    #[optimize(size)]
    fn stamped(&mut self, c: &mut Ctx) {
        if self.at != At::Waits {
            return;
        }
        self.done += 1;
        self.both.earn(c, self.hands.min(6) as f32);
        if self.dozes > 0.3 {
            self.woken = 0.0;
        }
        let does = self.does();
        if let Does::Leave(k) = does {
            c.memory.leave[k] = c.now.unix;
            c.asks.push(crate::pet::Ask::Save);
        }
        self.go(At::True(does), 0.06, c.pose);
    }
    /// On its forehead: that is what it has come to work for.
    #[optimize(size)]
    fn approve(&mut self, c: &mut Ctx) {
        if self.approved.is_some() {
            return;
        }
        self.thrown = None;
        self.approved = Some((Ink::stamp(c.skin.rig, &Spot::FOREHEAD, 0.0), 0.0));
        c.sound(Sound::Bonk, 1.0, 0.8);
        c.sound(Sound::DuangHead, 1.0, 0.7);
        c.soft.kick(Node::Head, vec3(0.0, -1.6, -1.8));
        let at = seen(Rig::place(c.pose, vec3(0.0, 1.55, 0.60)));
        self.dots(c, at, 4);
        for x in [-0.42, 0.42] {
            c.fx.pop(Bit::Star, at + vec2(x, 0.12), c.rng);
        }
        self.both.earn(c, 8.0 + self.hands.min(6) as f32);
        self.both.done(c, self.done + 1);
        self.both.mark(c);
        self.blow = 0.0;
        self.go(At::Approved, 0.05, c.pose);
    }
    /// They press on the stamp where it stands: tick, and it is in their hand. Whoever has only clicked on it sees what it is for: on glass it
    /// hops over to where it is wanted, and back; and beside a pointer it stays.
    #[optimize(size)]
    fn takes(&mut self, c: &mut Ctx, at: Vec2) {
        c.sound(Sound::Tick, 1.15, 0.5);
        self.dots(c, seen(RESTS) + Vec2::Y * 0.05, 2);
        (self.grab, self.taken) = (Some(Grab { from: at, at }), true);
        self.sway.v += 2.4;
        if self.both.t < PLAYS {
            self.wait = Wait::new(true);
        }
    }
    /// So they hold it: by its handle; and on glass over their fingertip, or nobody would see it.
    #[optimize(size)]
    fn hangs(&self, c: &Ctx, g: &Grab) -> Vec2 {
        g.at + if c.means == Means::Touch { Vec2::Y * 0.22 } else { Vec2::Y * -0.24 }
    }
    /// And here they let go of it. Over something that can be stamped, down it comes; else it goes home.
    #[optimize(size)]
    fn drops(&mut self, c: &mut Ctx) {
        let Some(g) = self.grab.take() else { return };
        if g.from.distance(g.at) < 0.12 {
            if c.means == Means::Touch && matches!(self.at, At::Waits | At::Offers) {
                self.shows = 0.0;
            }
            return;
        }
        self.taken = false;
        let on = [g.at, self.hangs(c, &g)].into_iter().find(|p| !self.home(*p) && (!matches!(self.aims(c, *p).0, On::Skin(_)) || c.skin.dot(*p).is_some()));
        match on {
            Some(p) => self.presses(c, p),
            None => c.sound(Sound::Tick, 0.9, 0.3),
        }
    }

    /// The stamp follows their hand, and everything about it.
    #[optimize(size)]
    fn stamps(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        for t in c.touches {
            match *t {
                Touch::Down(p) if self.ends.gives(p) => self.ends.given(c),
                Touch::Down(p) if self.both.wants(p) => {}
                Touch::Down(p) if self.home(p) => self.takes(c, p),
                Touch::Down(p) => self.presses(c, p),
                Touch::Move(p) => self.grab.iter_mut().for_each(|g| g.at = p),
                Touch::Up(p) => {
                    self.grab.iter_mut().for_each(|g| g.at = p);
                    self.drops(c);
                }
                _ => {}
            }
        }
        // Whoever pinches the duck has the stamp in his hand as well: that leaves something.
        let holds = c.hand.hold.filter(|h| !h.lifted);
        if let (Some(h), false, true) = (holds, self.held, self.set.table.there()) {
            let at = (h.from - c.spot) * vec2(1.0, -1.0) / c.unit;
            if !matches!(self.at, At::End(_) | At::Comes) {
                self.presses(c, at);
            }
        }
        self.held = holds.is_some();

        // Beside what they point at, as long as there is something to be stamped, or their hand moves; else it stands at its place, and hops
        // now and then: take me. Who points at it there finds it there, until he takes it.
        let at = self.pointer(c);
        let moves = at.is_some_and(|p| p.distance(self.was) > 0.03);
        self.still = if moves { 0.0 } else { self.still + dt };
        self.was = if moves { at.unwrap_or_default() } else { self.was };
        let asks = matches!(self.at, At::Waits | At::Offers);
        let home = at.is_some_and(|p| self.home(p));
        self.near = at.is_some();
        self.taken &= home || self.grab.is_some();
        let point = at.filter(|_| self.follows() && if home { self.taken } else { asks || self.still < IDLE });
        let idles = if home { 0.6 } else if asks && self.press.is_none() { bump(part(0.0, 0.34, self.both.t % 2.6)) } else { 0.0 };
        let rests = Thing::new(RESTS + Vec3::Y * 0.09 * idles, turned(0.0, 0.0, -0.10 * idles));
        let grab = self.grab.filter(|_| !matches!(self.at, At::Alone | At::End(_)));
        let goal = match (self.thrown, grab, point) {
            (Some(t), ..) => t,
            (_, Some(g), _) => {
                let far = smooth(0.04, 0.30, g.from.distance(g.at));
                Thing::new(under(self.hangs(c, &g), 1.40), turned(0.0, 0.50 * far, -0.12 * far))
            }
            (.., Some(p)) => {
                let mut to = (p + BESIDE).min(vec2(1.30, 1.75));
                let over = smooth(-1.02, -0.90, p.x) * smooth(0.12, 0.26, p.y) * smooth(1.85, 1.75, p.y);
                to.x = lerp(to.x, to.x.max(CLEAR + 0.10 * p.x), over);
                Thing::new(under(to, 1.40), turned(0.0, 0.42, -0.36))
            }
            _ => {
                // Half a move: over the strip, down until it almost touches it, and back.
                let s = self.shows;
                let over = hold(s, 1.05, 0.24, 0.26);
                let dips = hold(s - 0.36, 0.34, 0.12, 0.14);
                // (And over its forehead, right above what is drawn there.)
                let to = if over > 0.0 && self.at == At::Offers {
                    let on = self.aims(c, vec2(0.0, 1.38)).1;
                    Thing::new(on.at + on.turn * Vec3::Y * (0.24 - 0.20 * dips), on.turn)
                } else {
                    Thing::new(vec3(0.30, 0.96 - 0.17 * dips, 1.36), turned(0.0, 0.62 + 0.40 * dips, 0.0))
                };
                let mut m = rests.mix(&to, over);
                m.at.y += 0.25 * bump(over);
                m
            }
        };
        let was = self.stamp.at;
        let there = if self.at == At::Comes { smooth(0.95, 1.20, self.u) } else { 1.0 };
        // (It sets out for what they point at, and does not leap there. In their hand it is at once.)
        self.along = if point.is_some() { self.along + dt } else { 0.0 };
        let half = if grab.is_some() { 0.016 } else { lerp(0.055, 0.016, smooth(0.0, 0.15, self.along)) };
        if self.stamp.size <= 0.0 || self.thrown.is_some() {
            self.stamp = goal;
        } else {
            let k = 1.0 - 0.5f32.powf(dt / half);
            self.stamp = Thing { at: self.stamp.at.lerp(goal.at, k), turn: self.stamp.turn.slerp(goal.turn, k), size: self.stamp.size };
        }
        self.stamp.size = there * self.thrown.map_or(1.0, |t| t.size) * self.left();
        self.sway.step((-0.09 * (self.stamp.at.x - was.x) / dt.max(1e-3)).clamp(-0.5, 0.5), 4.0, 0.4, dt);
        self.flat = 1.0;
        if let Some(mut q) = self.press {
            q.t += dt;
            if !q.landed && q.t >= DOWN {
                self.press = None;
                self.lands(c, q);
                q.landed = true;
            }
            let down = part(0.0, DOWN, q.t).powi(2);
            let up = smooth(DOWN + STAYS, DOWN + STAYS + SPRINGS, q.t);
            let from = if q.t < DOWN { q.from } else { self.stamp };
            let at = from.mix(&q.to, if q.t < DOWN { down } else { 1.0 - up });
            self.stamp = Thing { size: self.stamp.size, ..at };
            // Drawn long on its way, flat where it is.
            self.flat = 1.0 + 0.14 * bump(part(0.0, DOWN, q.t)) - 0.20 * hold(q.t - DOWN, STAYS + 0.10, 0.008, 0.09);
            self.press = Some(q).filter(|q| q.t < DOWN + STAYS + SPRINGS);
        }
    }
    /// The stamp goes where their hand goes now.
    #[optimize(size)]
    fn follows(&self) -> bool {
        self.beaked < 0.5 && match self.at {
            At::Comes => self.u > 1.25,
            At::End(_) | At::Alone | At::Approved => false,
            _ => true,
        }
    }

    // ---- how it sits there ----

    /// At its table: its feet under it, or on both sides of the strip; upright, or leaning back.
    #[optimize(size)]
    fn at_table(&self, p: &mut Pose) {
        let k = self.sits;
        p.hips.y -= 0.07 * k;
        p.squash *= 1.0 - 0.07 * k;
        p.lean.x -= 0.34 * self.back;
        p.head.x += 0.18 * self.back;
        p.curious = 0.0;
        for (i, f) in p.foot.iter_mut().enumerate() {
            let (m, up) = ([1.0, -1.0][i], self.foot[i].clamp(0.0, 1.0));
            // (It goes around the edge of the table, and not through it.)
            let way = bump(up);
            f.at += (vec3(0.13 * m, 0.03, 0.42).lerp(vec3(0.42 * m, 0.40, 0.62), up) + vec3(0.0, 0.10, 0.36) * way) * k;
            f.pitch += lerp(1.05, 1.25, up) * k;
            f.yaw += lerp(0.30, 0.12, up) * k;
        }
        // Its foot is before the words, or tries to be.
        let c = self.covers;
        if c > 0.0 {
            let f = &mut p.foot[0];
            f.at = f.at.lerp(vec3(-0.24, 0.47, 1.02), c);
            f.pitch = lerp(f.pitch, 1.34, c);
            f.yaw = lerp(f.yaw, -0.10, c);
        }
        // The blow has thrown it up a little.
        let hop = bump(part(0.0, 0.17, self.blow));
        p.at.y += 0.03 * hop;
        p.squash += 0.02 * hop - 0.03 * hold(self.blow - 0.16, 0.16, 0.03, 0.1);
    }
    /// What is under the table stays under it when the duck draws itself up: its toes give way.
    #[optimize(size)]
    fn toes(&self, p: &mut Pose) {
        let tall = (p.squash * p.size - 0.95).max(0.0) * self.sits;
        for (f, up) in p.foot.iter_mut().zip(self.foot) {
            let k = tall * (1.0 - up.clamp(0.0, 1.0));
            f.at.y -= 0.40 * k;
            f.pitch -= 1.4 * k;
        }
    }
    /// Which wing still holds the strip: a foot that is up there does that as well.
    #[optimize(size)]
    fn holds(&self) -> [f32; 2] {
        std::array::from_fn(|i| (1.0 - self.foot[i].max(0.0)) * (1.0 - self.dozes) * (1.0 - self.back))
    }
    /// Its eyes are where the stamp is, and now and then on people.
    #[optimize(size)]
    fn watches(&self) -> [f32; 2] {
        let to = seen(self.stamp.at);
        [(0.75 * to.x).clamp(-0.9, 0.9), ((to.y - 1.25) * 0.9).clamp(-0.8, 0.8)]
    }

    /// The table comes trotting in on its own four legs; it would rather not have seen that. It sits down all the same, and knocks its
    /// strips even, as busy people do.
    #[optimize(size)]
    fn comes(&mut self, c: &mut Ctx) {
        let fast = if self.knows { 1.25 } else { 1.0 };
        let (was, t) = ((self.u - self.dt).max(0.0) * fast, self.u * fast);
        const HOPS: [f32; 4] = [0.04, 0.34, 0.62, 0.88];
        let k = HOPS.partition_point(|h| *h <= t).clamp(1, 3);
        let hop = part(HOPS[k - 1], HOPS[k], t);
        let far = (k as f32 - 1.0 + smooth(0.0, 1.0, hop)) / 3.0;
        let side = if self.aside < 0.0 { -1.0 } else { 1.0 };
        // Before its belly, and with the last hop against it.
        let x = lerp(1.15, 0.0, far) * side;
        let size = lerp(0.35, 1.0, smooth(0.0, 0.42, t)) * smooth(0.0, 0.10, t);
        let fore = lerp(1.06, TABLE.z, smooth(0.62, 0.88, t));
        let rolls = 0.13 * [1.0, -1.0, 0.6][k - 1] * bump(hop) * side;
        self.set.table = Thing { at: vec3(x, 0.11 * bump(hop), fore), turn: turned(0.0, 0.0, rolls), size };
        c.walk.x += self.aside * (smooth(0.0, 0.8, t) - smooth(0.0, 0.8, was));
        self.sits = smooth(0.96, 1.12, t);
        // The pile, its back to us: tock, tock.
        let there = smooth(1.06, 1.22, t);
        let knocks = 0.09 * (hold(t - 1.12, 0.20, 0.10, 0.05) + hold(t - 1.38, 0.17, 0.08, 0.05));
        self.set.strip = Thing { at: HOLD + Vec3::Y * (0.02 + knocks), turn: turned(PI, 0.0, 0.0), size: there };
        self.reach = grips(&self.set.strip, [there; 2]);
        let p = &mut *c.pose;
        let hears = hold(t, 0.30, 0.05, 0.16);
        p.squash += 0.06 * hears;
        p.tuft.y -= 0.35 * hears;
        face(p, &mien::SURPRISED, 0.9 * side, -0.35, hold(t, 0.62, 0.05, 0.12));
        p.head += vec3(-0.06, 0.40 * side, 0.0) * hold(t - 0.05, 0.70, 0.14, 0.20);
        // It has run into its belly.
        let hit = t - 0.88;
        p.hips.z -= 0.05 * hold(hit, 0.20, 0.06, 0.14);
        p.squash += 0.05 * hold(hit, 0.12, 0.06, 0.06) - 0.13 * hold(t - 1.10, 0.18, 0.04, 0.12);
        mien::MONDAY.on(p, smooth(0.86, 0.94, t) * (1.0 - smooth(1.62, 1.74, t)));
        face(p, &mien::KEEN, 0.0, 0.0, smooth(1.62, 1.74, t));
        self.at_table(p);
        for (i, at) in HOPS[1..].iter().enumerate() {
            if was < *at && t >= *at {
                let x = lerp(1.15, 0.0, (i + 1) as f32 / 3.0) * side;
                c.fx.pop(Bit::Puff, vec2(x - 0.5, 0.04), c.rng);
                c.fx.pop(Bit::Puff, vec2(x + 0.5, 0.04), c.rng);
            }
        }
        if was < 0.88 && t >= 0.88 {
            c.soft.kick(Node::Belly, vec3(-0.4 * side, 0.5, -1.8));
        }
        if was < 1.12 && t >= 1.12 {
            c.soft.bounce(-1.6);
        }
        if was < 1.24 && t >= 1.24 {
            self.both.say(c, "ready");
        }
        c.score(was, t, &[
            (0.02, Sound::Slide, 1.4, 0.25), (0.34, Sound::Step, 1.3, 0.5), (0.62, Sound::Step, 1.2, 0.5), (0.88, Sound::Thud, 1.1, 0.6), (0.90, Sound::DuangBelly, 1.0, 0.45),
            (1.12, Sound::Thud, 0.9, 0.5), (1.33, Sound::Tick, 0.9, 0.5), (1.57, Sound::Tick, 1.0, 0.5),
        ]);
        if t > 1.76 {
            self.turn(c);
        }
    }

    /// The next strip, or what comes before it; and after the last one its forehead.
    #[optimize(size)]
    fn turn(&mut self, c: &mut Ctx) {
        self.prints.retain(|p| p.wood);
        (self.snatched, self.dozes) = (None, 0.0);
        if self.n >= self.round.len() {
            self.go(At::Offers, 0.12, c.pose);
        } else if self.slips("feet") && self.hands > 0 {
            self.go(At::Sneaks, 0.20, c.pose);
            self.slip = None;
        } else {
            self.go(At::Waits, 0.12, c.pose);
        }
    }

    /// Nobody has put any feet on any table.
    #[optimize(size)]
    fn sneaks(&mut self, c: &mut Ctx) {
        let t = self.u;
        let near = self.pointer(c).is_some_and(|p| p.distance(vec2(0.0, 0.8)) < 1.2);
        // As soon as somebody looks they are where they belong.
        let caught = self.ends.caught.get_or_insert(9.0);
        if *caught > 8.0 && t > 1.05 && (near || t > 1.9) || *caught > 8.0 && self.hurry && t > 0.4 {
            *caught = 0.0;
            c.sound(Sound::Whoosh, 1.7, 0.35);
            c.sound(Sound::Tick, 1.2, 0.4);
        }
        let caught = if *caught > 8.0 { None } else { *caught += self.dt; Some(*caught) };
        for (i, f) in self.foot.iter_mut().enumerate() {
            *f = match caught {
                // One toe after the other.
                None => 0.86 * smooth(0.25 + 0.45 * i as f32, 0.85 + 0.45 * i as f32, t),
                Some(s) => f.min(1.0 - smooth(0.0, 0.13, s)),
            };
        }
        self.set.strip = Thing { size: 0.0, ..held() };
        self.reach = Default::default();
        let p = &mut *c.pose;
        self.at_table(p);
        face(p, &mien::CURIOUS, 0.5, 1.0, 1.0);
        p.face.purse = 0.9;
        p.head += vec3(0.16, 0.20, 0.06 * osc(t, 0.8));
        if let Some(s) = caught {
            let k = smooth(0.0, 0.08, s);
            face(p, &mien::STARTLED, 0.0, 0.0, k);
            face(p, &mien::CALM, 0.0, 0.0, smooth(0.35, 0.45, s));
            p.head *= 1.0 - k;
            p.squash += 0.05 * hold(s, 0.75, 0.05, 0.2);
        }
        for at in [0.55, 1.0] {
            self.sounds(c, at, Sound::Squeak, 1.3, 0.12);
        }
        if caught.is_some_and(|s| s > 0.80) {
            self.ends.caught = None;
            self.go(At::Waits, 0.12, c.pose);
        }
    }

    /// A strip is up. It looks at them, at the stamp, at them.
    #[optimize(size)]
    fn waits(&mut self, c: &mut Ctx) {
        let t = self.u;
        let does = self.does();
        // Out from under its wing, and round.
        let up = part(0.0, 0.30, t);
        let from = if self.n == 0 { Thing::new(HOLD, turned(PI, 0.0, 0.0)) } else { Thing::new(vec3(-0.72, 0.66, 0.30), turned(1.9, 0.0, 0.5)).sized(0.30) };
        let mut to = held();
        if does == Does::Later {
            to.turn = turned(PI, -LEANS, 0.0);
        } else if does == Does::Upside {
            to.turn = turned(0.0, LEANS, PI);
        }
        let from = if does == Does::Later && self.n == 0 { to } else { from };
        self.set.strip = from.mix(&to, back_out(up));
        self.set.strip.size = lerp(from.size, 1.0, smooth(0.0, 0.7, up));
        self.set.strip.at += vec3(0.0, 0.10, 0.12) * bump(up);
        // It pushes it a little closer to them: here.
        self.shows += self.dt;
        let here = hold(self.shows - 0.10, 0.80, 0.14, 0.22);
        self.set.strip.at += vec3(0.0, 0.035, 0.10) * here;
        self.sounds(c, 0.02, Sound::Rustle, 1.2, 0.35);
        // What it does meanwhile, sometimes.
        let naps = self.slips("naps");
        let falls = if naps { smooth(0.45, 1.05, t) * (1.0 - smooth(3.9, 4.05, t)) } else { 0.0 };
        self.dozes = falls;
        let cover = does == Does::Cart;
        glide(&mut self.covers, if cover && t > 0.22 { 1.0 } else { 0.0 }, 0.05, self.dt);
        if cover && self.now(0.62) {
            self.both.say(c, "covers");
        }
        if let Some(s) = &mut self.snatched {
            *s += self.dt;
            self.set.strip = self.set.strip.mix(&aloft(), smooth(0.0, 0.06, *s));
        }
        self.reach = grips(&self.set.strip, self.holds());
        if self.snatched.is_some() {
            self.reach[1].grip = 1.0;
        }
        let watches = self.watches();
        let blinks = self.shows < 1.0 || t % 4.2 > 2.9;
        let look = if self.press.is_some() || blinks { watches } else { [0.0, 0.05] };
        glide(&mut self.heads, look[0], 0.06, self.dt);
        let p = &mut *c.pose;
        self.at_table(p);
        let lazy = 0.5 * (self.foot[0] + self.foot[1]);
        face(p, &mien::KEEN, look[0], look[1], 1.0);
        face(p, &mien::SMUG, look[0], look[1], lazy.min(1.0));
        p.face.tongue = 0.0;
        p.head += vec3(0.05, 0.10 * self.heads, 0.05 * osc(t, 0.3));
        p.head.x += 0.08 * here;
        p.squash += 0.02 * hold(t, 0.35, 0.10, 0.15);
        if cover {
            // It looks at anything but that.
            face(p, &mien::SMUG, 0.9, 0.5, self.covers);
        }
        if does == Does::Upside {
            p.head.z += 0.22 * smooth(0.4, 0.7, t);
        }
        if naps {
            mien::ASLEEP.on(p, falls);
            p.head += vec3(-0.18 - 0.05 * osc(t, 0.45), 0.0, 0.16) * falls;
            p.squash *= 1.0 - 0.06 * falls;
            // It wakes up by itself, and has not slept.
            let wakes = hold(t - 3.92, 0.5, 0.04, 0.2);
            face(p, &mien::STARTLED, 0.0, 0.0, wakes);
            for at in [1.15, 2.05, 2.95] {
                if self.now(at) {
                    c.fx.pop(Bit::Zed, ZEDS, c.rng);
                }
            }
        }
        if let Some(s) = self.snatched {
            self.snatches(c, s);
            return;
        }
        let plays = self.both.t < PLAYS;
        if t < 0.35 || self.press.is_some_and(|q| plays || !q.landed) {
            return;
        }
        match self.wait.step(self.dt, plays && self.grab.is_some()) {
            Some(Nudge::Shows) => {
                self.shows = 0.0;
                c.sound(Sound::Squeak, 1.1, 0.15);
            }
            Some(Nudge::Says) => {
                self.both.recite(c, "nudge");
                self.shows = 0.0;
            }
            Some(Nudge::Alone) => {
                self.alone_from = self.n;
                self.go(At::Alone, 0.20, c.pose);
            }
            None => {}
        }
    }

    /// It has pulled the strip away, `s` seconds ago, and holds it high up. That was quick! Only there is something on its belly now. It has
    /// a good look at that, and at people: well, that counts. And then it puts the strip away.
    #[optimize(size)]
    fn snatches(&mut self, c: &mut Ctx, s: f32) {
        let p = &mut *c.pose;
        face(p, &mien::HAPPY, -0.6, 0.4, hold(s, 0.30, 0.05, 0.08));
        let down = hold(s - 0.30, 0.60, 0.12, 0.10);
        face(p, &mien::SURPRISED, 0.0, -1.0, down);
        p.head += vec3(-0.13, 0.04, 0.10) * down;
        p.squash += 0.04 * down;
        face(p, &mien::SMUG, 0.0, 0.05, smooth(0.86, 0.96, s));
        let then = |at: f32| s >= at && s - self.dt < at;
        if then(0.36) {
            c.sound(Sound::Surprise, 1.25, 0.3);
        }
        if then(SAYS) {
            self.both.say(c, "belly");
        }
        if s >= SAYS + 0.35 {
            self.stamped(c);
        }
    }

    /// The last strip: that one it means. Here is where.
    #[optimize(size)]
    fn offers(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.feet = [false; 2];
        self.wait = Wait::new(true);
        let up = part(0.0, 0.30, t);
        let from = Thing::new(vec3(-0.72, 0.66, 0.30), turned(1.9, 0.0, 0.5)).sized(0.30);
        self.set.strip = from.mix(&held(), back_out(up));
        self.set.strip.size = lerp(0.3, 1.0, smooth(0.0, 0.7, up));
        // It lays it down before itself, and itself upon it.
        let lays = smooth(LAYS, LAYS + 0.28, t);
        self.set.strip = self.set.strip.mix(&flat(), lays);
        self.reach = grips(&self.set.strip, [1.0; 2]);
        for (r, m) in self.reach.iter_mut().zip([1.0f32, -1.0]) {
            r.to = r.to.lerp(vec3(0.56 * m, TOP + 0.13, 0.90), lays);
            r.along = r.along.lerp(vec3(-0.1 * m, -0.2, 1.0), lays);
            r.out = r.out.lerp(vec3(0.3 * m, 1.0, 0.2), lays);
        }
        // Closer still: and?
        self.shows += self.dt;
        let nods = [2.2, 4.0].iter().map(|at| bump(part(*at, at + 0.50, t))).sum::<f32>();
        if self.now(2.2) && self.press.is_none() {
            self.shows = 0.0;
        }
        for at in [0.02, LAYS + 0.2] {
            self.sounds(c, at, Sound::Rustle, 1.1, 0.3);
        }
        let look = self.watches();
        // Where it goes has been drawn there already.
        if self.here.is_none() {
            self.here = Some(Ink::frame(c.skin.rig, &Spot::FOREHEAD));
        }
        let p = &mut *c.pose;
        self.at_table(p);
        face(p, &mien::KEEN, 0.0, 0.0, 1.0);
        face(p, &mien::HAPPY, 0.0, 0.1, hold(t - 0.2, LAYS - 0.1, 0.1, 0.2));
        p.head.z += 0.12 * hold(t - 0.2, LAYS - 0.1, 0.15, 0.2);
        let here = smooth(LAYS + 0.05, LAYS + 0.35, t);
        p.lean.x += (0.34 + 0.05 * nods) * here;
        p.head.x -= (0.44 + 0.12 * nods) * here;
        face(p, &mien::KEEN, 0.5 * look[0], 0.95, here);
        p.face.tongue = 0.0;
        p.tail.x += 0.5 * osc(t, 3.0) * here;
        // Nobody? The stamp cannot wait any longer: up it hops, and down onto that.
        self.thrown = None;
        if t > ALONE && (self.both.t > PLAYS || self.press.is_none() && self.grab.is_none()) {
            let s = t - ALONE;
            face(p, &mien::SURPRISED, look[0], 1.0, smooth(0.10, 0.20, s));
            let k = part(0.12, 0.46, s);
            let mut hops = Thing::new(RESTS, Quat::IDENTITY).mix(&self.aims(c, vec2(0.0, 1.38)).1, k * k * (2.0 - k));
            hops.at.y += 0.80 * bump(k) - 0.03 * bump(part(0.0, 0.12, s));
            self.thrown = Some(hops);
            self.sounds(c, ALONE + 0.12, Sound::Whoosh, 1.5, 0.25);
            if s > 0.46 {
                (self.thrown, self.stuck) = (None, 1.0);
                self.approve(c);
            }
        }
    }

    /// There it is. Nothing moves; only its eyes go up as far as they can.
    #[optimize(size)]
    fn approves(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.set.strip = flat();
        self.reach = Default::default();
        // The stamp that stuck to it falls off: tock.
        if self.stuck > 0.0 && t > 0.55 {
            self.stuck = 0.0;
            self.stamp.at = Rig::place(c.pose, vec3(0.0, 1.45, 1.0));
            c.sound(Sound::Pop, 0.9, 0.35);
        }
        let p = &mut *c.pose;
        self.at_table(p);
        let still = smooth(0.16, 0.30, t);
        p.life = 1.0 - still * (1.0 - smooth(1.5, 1.7, t));
        p.lean.x += 0.12 * (1.0 - still);
        p.squash -= 0.10 * hold(t, 0.22, 0.03, 0.15);
        mien::TICKLED.put(p);
        mien::SQUINT.on(p, still);
        p.face.look = [0.0, lerp(p.face.look[1], 1.0, still)];
        p.face.cross = 2.4 * still;
        p.head.x += 0.10 * still;
        // One blink.
        let shut = hold(t - 0.98, 0.14, 0.05, 0.05);
        p.face.eye.iter_mut().for_each(|e| e.upper = lerp(e.upper, -0.2, shut));
        let glad = smooth(1.42, 1.56, t);
        face(p, &mien::HAPPY, 0.0, 0.1, glad);
        p.squash += 0.04 * hold(t - 1.42, 0.3, 0.08, 0.15);
        p.tail.x += 0.6 * osc(t, 3.5) * glad;
        if self.now(1.46) && self.hands > 0 {
            self.both.recite(c, "approved");
            c.sound(Sound::Proud, 1.15, 0.45);
        }
        // (Time enough to read the longest of what it says.)
        if t > if self.hands > 0 { 2.90 } else { 1.75 } {
            let how = self.both.ending(c);
            self.ends(c, how);
        }
    }

    /// However low it is, at its table it looks out over its strip: it hangs its lids then, and its tuft, but not its head. (Its mood is put on
    /// it after this, `Mood::wear`; so much is taken off here.)
    #[optimize(size)]
    fn sits_up(&self, c: &mut Ctx) {
        let (p, k) = (&mut *c.pose, self.sits);
        let plain = Pose { life: p.life, ..Pose::default() };
        let mut low = plain;
        c.mood.wear(&mut low);
        p.squash *= lerp(1.0, plain.squash / low.squash, k);
        p.head += (plain.head - low.head) * k;
        p.crane += (plain.crane - low.crane) * k;
        p.lean += (plain.lean - low.lean) * k;
    }
    /// Something of all that is on its way just now, in the air or on the table. Whoever pokes the duck stops the duck: it turns to them, and
    /// meanwhile that falls down, or sails on, or gets where it was going.
    #[optimize(size)]
    fn flies(&self) -> bool {
        let u = self.u;
        let within = |spans: &[(f32, f32)]| spans.iter().any(|s| u >= s.0 && u < s.1);
        self.since < self.glides || self.fell > 0.0 && self.fell < 1.0 || match self.at {
            At::Comes | At::Alone => true,
            At::Sneaks | At::Approved => false,
            At::Waits => u < 0.30 || self.snatched.is_some(),
            At::True(does) => within(does.flights()),
            At::Offers => within(&[(0.0, 0.30), (LAYS, LAYS + 0.30), (ALONE, 99.0)]),
            At::End(how) => how != "gift" || u < 0.35 || self.ends.taken.is_some(),
        }
    }
    /// How much picture all of that takes: as little as there is, for every row of it costs. It goes by steps, and in one scene it only grows:
    /// a picture of another size is drawn from scratch, and one that turns out to be too small is drawn twice (`Pet::frame`).
    #[optimize(size)]
    fn measures(&mut self) {
        let mut far = SEAT;
        let mut takes = |at: Vec3, x: f32, y: f32| {
            let at = seen(at);
            far = far.max(vec3(x - at.x, x + at.x, y + at.y));
        };
        let s = &self.set;
        match self.at {
            // (With dust on both sides of it.)
            At::Comes => takes(vec3(if self.aside < 0.0 { -0.80 } else { 0.80 }, 0.0, 0.0), 0.98, 0.5),
            // That one is twice as tall now.
            At::True(Does::Tuft(_)) => takes(Vec3::Y * 2.10, 0.0, 0.50),
            _ => takes(s.table.at, 0.98 * s.table.size, 0.0),
        }
        if s.strip.there() {
            let [x, y] = [Vec3::X * 0.62, Vec3::Y * 0.26].map(|v| (s.strip.turn * v).abs());
            takes(s.strip.at, x.x + y.x, x.y + y.y);
        }
        if s.leaf.size > 0.0 {
            takes(s.leaf.at, 0.60 * s.leaf.size.max(1.0), 0.42);
        }
        if s.corn.size > 0.0 {
            takes(s.corn.at, 0.34, 0.34);
        }
        if let Some(t) = self.thrown.filter(Thing::there) {
            takes(t.at + t.turn * Vec3::Y * 0.24, 0.30, 0.30);
        }
        if self.heap.is_some() {
            [-1.24, 1.36].into_iter().for_each(|x| takes(vec3(x, 2.55, 0.14), 0.34, 0.34));
        }
        for (at, half) in self.pops.map(|p| (p.0, 0.34)).into_iter().chain(self.grain.map(|g| (g.at, 0.14))).chain(self.chick.as_ref().map(|k| (k.at, 0.42))) {
            takes(at, half, half);
        }
        self.far = self.far.max(SEAT + ((far - SEAT) / 0.4).ceil() * 0.4);
    }

    /// What glides whatever it does.
    #[optimize(size)]
    fn settles(&mut self, c: &mut Ctx) {
        let dt = self.dt;
        if !matches!(self.at, At::Sneaks) {
            for i in 0..2 {
                glide(&mut self.foot[i], if self.feet[i] { 1.0 } else { 0.0 }, 0.055, dt);
            }
        }
        if self.at != At::Waits {
            glide(&mut self.covers, 0.0, 0.05, dt);
        }
        // With every foot that is up there it lies back a little more.
        let back = if self.lies { 1.0 } else { 0.18 * (self.foot[0] + self.foot[1]) };
        glide(&mut self.back, back, 0.10, dt);
        self.set.chief = if self.chief { 1.0 } else { self.set.chief };
        self.shakes.step(0.0, 7.0, 0.32, dt);
        self.blow += dt;
        if let Some((_, t)) = &mut self.approved {
            *t += c.dt;
        }
        self.prints.iter_mut().filter(|p| p.wood).for_each(|p| p.t += dt);
        self.prints.retain(|p| p.t < FADES);
        self.inks.iter_mut().for_each(|p| p.2 += dt);
        self.inks.retain(|p| p.2 < FADES);
    }
}

/// It has pulled its strip away: up there it holds it, beside its head; and so many seconds later it says something about that.
#[optimize(size)]
fn aloft() -> Thing {
    Thing::new(vec3(-0.80, 1.44, 0.98), turned(-0.3, 0.0, 0.42))
}
const SAYS: f32 = 0.95;
/// Where what it dreams rises: beside its head, on the side where its cross is not.
const ZEDS: Vec2 = vec2(-0.86, 1.46);

/// By now people have read its last strip; so long it shows that before it lays it down; and so long it holds out its forehead.
const READ: f32 = 0.55;
const LAYS: f32 = 0.95;
const ALONE: f32 = 6.2;
/// The strip lies flat on the table.
#[optimize(size)]
fn flat() -> Thing {
    Thing::new(vec3(0.0, TOP + 0.05, 1.0), turned(0.0, -1.50, 0.0))
}

impl Act for Work {
    #[optimize(size)]
    fn name(&self) -> &'static str {
        "work"
    }
    #[optimize(size)]
    fn busy(&self) -> bool {
        true
    }
    #[optimize(size)]
    fn firm(&self) -> bool {
        true
    }
    #[optimize(size)]
    fn lifts(&self) -> bool {
        true
    }
    #[optimize(size)]
    fn pads(&self) -> bool {
        true
    }
    #[optimize(size)]
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn shows_duck(&self) -> bool {
        !self.ends.away
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.both.huff.still = true;
        // (On a telephone it moves in, or the edge of the screen would cut it off.)
        let stop = self.both.step(c, vec2(CROSS.x.min(c.free(1.0) - 0.20).max(1.0), CROSS.y), 2.5);
        // (What flies does not stop for a poke.)
        self.dt = if self.flies() { c.dt } else { self.both.dt(c) };
        self.u += self.dt;
        self.since += self.dt;
        if !std::mem::replace(&mut self.begun, true) {
            self.begin(c);
        }
        if self.at != At::Comes {
            self.both.stays(c, [REACHES; 2]);
        }
        // What is there only for a moment is asked for in every step.
        (self.set.leaf, self.set.worn, self.pops, self.grain) = (Thing { size: 0.0, ..self.set.leaf }, 0.0, None, None);
        self.rains.clear();
        self.corn_rests();
        self.heaps();
        match self.at {
            At::Comes => self.comes(c),
            At::Sneaks => self.sneaks(c),
            At::Waits => self.waits(c),
            At::True(does) => self.truths(c, does),
            At::Alone => self.alone(c),
            At::Offers => self.offers(c),
            At::Approved => self.approves(c),
            At::End(how) => self.ending(c, how),
        }
        self.settles(c);
        if let Some((pose, set, reach)) = &self.old {
            let k = smooth(0.0, self.glides, self.since);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
                self.set = set.mix(&self.set, k);
                self.reach = mix(reach, &self.reach, k);
            } else {
                self.old = None;
            }
        }
        self.toes(c.pose);
        // (After it knows where everything is: people hit what they see.)
        self.stamps(c);
        self.measures();
        self.both.wear(c.pose);
        self.sits_up(c);
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        // All of it shrinks where it is. Only the chick does not: that runs behind the duck, round the outside.
        let t = self.gone.get_or_insert(0.0);
        *t += dt;
        let left = 1.0 - smooth(0.0, 0.28, *t);
        if let Some(k) = &mut self.chick {
            let (at, way) = ends::rounds(self.ends.round * (1.0 - part(0.0, 0.26, *t)));
            *k = Chick { at, yaw: way + PI, ..Chick::new(0) }.run(*t, 4.0);
        }
        for s in [&mut self.set.table, &mut self.set.strip, &mut self.set.corn, &mut self.set.leaf, &mut self.stamp].into_iter().chain(&mut self.grain) {
            s.size = s.size.min(left);
        }
        self.ends.packs(left);
        left > 0.0
    }
    #[optimize(size)]
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        if self.both.wants(at) || self.brow(at) || self.ends.gives(at) {
            return true;
        }
        if matches!(self.at, At::End(_)) {
            return false;
        }
        let q = meets(at, &self.front(self.set.strip.place()));
        let t = meets(at, &wood(&self.set.table));
        // (Also when it is not there just now: whoever is quicker than the duck stamps its belly, and does not pinch it.)
        let q = if self.open() { q } else { at - seen(HOLD) };
        let strip = (self.open() || matches!(self.at, At::Waits | At::True(_) | At::Sneaks)) && q.x.abs() < 0.5 * STRIP.x + 0.10 && q.y.abs() < 0.5 * STRIP.y + 0.10;
        let table = self.set.table.size > 0.8 && t.x.abs() < HALF.x + 0.02 && (-HALF.y - 0.14..HALF.y * 0.2).contains(&t.y);
        // (It has pulled it away, and they press where that was.)
        let missed = self.snatched.is_some() && (at - seen(HOLD)).abs().cmplt(0.5 * STRIP).all();
        strip || missed || table || self.home(at)
    }
    #[optimize(size)]
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    #[optimize(size)]
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    #[optimize(size)]
    fn room(&self) -> Room {
        self.space_for()
    }
    #[optimize(size)]
    fn crown(&self, p: &Pose) -> f32 {
        if self.set.leaf.there() && self.set.worn < 0.5 && self.set.leaf.at.y > 1.7 {
            return 2.55;
        }
        // (On its back it is not that high.)
        lerp(0.35 + 1.70 * p.squash.clamp(0.55, 1.1), 1.05, smooth(0.4, 1.3, p.pitch)) + p.at.y
    }
    #[optimize(size)]
    fn pace(&self) -> f32 {
        self.paces()
    }
    /// What stands on the strip that is up. (On its back there is nothing to be read, and nobody knows what that is.)
    #[optimize(size)]
    fn written(&self) -> [&str; 3] {
        [if self.set.strip.size > 0.6 { self.words()[0].trim_end() } else { "" }, "", ""]
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let size = self.left();
        let jolt = Affine3A::from_translation(Vec3::Y * self.shakes.x * 0.6);
        let s = &self.set;
        if s.table.there() {
            let place = jolt * s.table.place();
            desk::table(rig, &place, cam);
            let hangs = place * Affine3A::from_rotation_translation(Quat::from_rotation_y(PI * s.chief), aside::HANGS);
            self.boards[1].draw(rig, &hangs, Side::Words(RANKS[self.rank], aside::RANK), Side::Words(CHIEF, aside::RANK), cam);
            for p in self.prints.iter().filter(|p| p.wood) {
                print(rig, &(jolt * wood(&s.table)), p.at, p.askew, smooth(FADES, FADES - 1.2, p.t), 0xD9B184, cam);
            }
        }
        if s.strip.there() {
            // What stands on the table goes up when that comes back.
            let hop = Affine3A::from_translation(Vec3::Y * 0.05 * bump(part(0.03, 0.20, self.blow)));
            let strip = if self.at == At::End("face") { self.ends.note(rig, &s.strip) } else { clear(rig, hop * jolt * s.strip.place()) };
            let [front, back] = self.words();
            let side = |w: &'static str| if w.is_empty() { Side::Bare } else { Side::Words(w, if w.ends_with(' ') { SIGNED } else { SIZE }) };
            self.boards[0].draw(rig, &strip, side(front), side(back), cam);
            let plane = self.front(strip);
            for p in self.prints.iter().filter(|p| !p.wood) {
                print(rig, &plane, p.at, p.askew, 1.0, 0xFFF6E2, cam);
            }
        }
        if s.corn.there() {
            let food = Food::new(0);
            food.draw(rig, &(jolt * s.corn.place()), if self.bites == 0 { 0.0 } else { food.after(self.bites) }, cam);
        }
        for (at, turn, big) in self.rains.iter().filter(|r| r.2 > 0.04) {
            Food::new(0).draw(rig, &Thing::new(*at, turned(0.0, 0.0, *turn)).sized(big * size).place(), 0.0, cam);
        }
        if let Some((at, big)) = self.pops {
            desk::popcorn(rig, &Thing::new(at, Quat::IDENTITY).sized(big * size).place(), cam);
        }
        if s.leaf.there() {
            let place = worn(rig, &s.leaf, vec3(0.0, -0.04, 0.42), self.lift, s.worn);
            desk::leaf(rig, &place, cam);
            if self.at == At::True(Does::Rain) && self.reach[0].grip > 0.2 {
                aside::stem(rig, s.leaf.at, self.reach[0].to, cam);
            }
        }
        self.draws_grain(rig, cam);
        self.ends.props(rig, cam, size);
        if self.stamp.there() {
            let sways = Quat::from_rotation_z(self.sway.x);
            let (wide, tall) = (1.0 / self.flat.sqrt(), self.flat);
            let place = Affine3A::from_scale_rotation_translation(vec3(wide, tall, wide) * self.stamp.size, sways * self.stamp.turn, self.stamp.at);
            desk::stamp(rig, &self.stamped_at(rig, place), cam);
        }
        for (ink, spot, t) in &self.inks {
            ink.show(rig, cam, &Pen { fresh: smooth(FADES, FADES - 1.2, *t), ..spot.pen() }, &|_, _| Vec2::ZERO);
        }
        if let Some(ink) = self.here.as_ref().filter(|_| self.at == At::Offers && self.gone.is_none()) {
            let fresh = smooth(LAYS + 0.10, LAYS + 0.35, self.u) * (0.62 + 0.30 * osc(self.u, 0.9));
            ink.show(rig, cam, &Pen { fresh, ..Spot::FOREHEAD.pen() }, &|_, _| Vec2::ZERO);
        }
        // (Then what is left of it on its forehead is drawn by itself: `Both::mark`.)
        if let Some((ink, _)) = self.approved.as_ref().filter(|q| q.1 < 0.6) {
            ink.show(rig, cam, &Spot::FOREHEAD.pen(), &|_, _| Vec2::ZERO);
        }
        if let Some(k) = &self.chick {
            k.draw(rig, cam);
        }
    }
    #[optimize(size)]
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let u = cam.unit;
        let mut under = |at: Vec3, half: Vec2, much: f32| {
            let far = (-2.6 * at.y.max(0.0)).exp();
            shade(c, body, cam.at(vec3(at.x, 0.0, at.z)), half * u, much * far);
        };
        let s = &self.set;
        if s.table.there() {
            under(s.table.at, vec2(0.92, 0.15) * s.table.size, 0.30 * s.table.size);
        }
        if self.stamp.there() && self.stamp.at.y < 0.35 && self.beaked + self.stuck < 0.1 {
            under(self.stamp.at, vec2(0.17, 0.05), 0.26 * self.stamp.size);
        }
        if s.corn.there() && s.corn.at.y < 0.35 {
            under(s.corn.at - Vec3::Y * 0.14, vec2(0.26, 0.055), 0.26 * s.corn.size);
        }
        for (at, _, big) in self.rains.iter().filter(|r| r.0.y < 0.35) {
            under(*at - Vec3::Y * 0.12, vec2(0.26, 0.055) * *big, 0.26 * big * self.left());
        }
        for (at, half) in self.ends.low() {
            under(at, half, 0.20);
        }
        if let Some(k) = &self.chick {
            under(k.at, vec2(0.24, 0.06), 0.24);
        }
    }
    #[optimize(size)]
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.draws_bell(c, cam);
    }
    #[optimize(size)]
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        // What it says does not cover what is to be read (nor where that will be in a moment), nor the stamp.
        if self.gone.is_none() {
            let strip = if let At::End(_) = self.at { self.set.strip } else { held() };
            for (at, half, there) in [(strip.at, 0.5 * STRIP * strip.size, 1.0), (RESTS + Vec3::Y * 0.2, vec2(0.18, 0.28), 0.0)] {
                crate::bubble::reserve(Rect::around(cam.at(at), half * cam.unit), there);
            }
        }
        // (Its handle is thin. Whoever presses beside that means it, too, and no window behind is to get that press: as long as there is a
        // pointer a cushion lies there that nobody sees, like the one under their fingertip. `pad::HALF` is 24.)
        if let Some(at) = self.stand().filter(|_| self.near && self.gone.is_none()) {
            let mut under = Pad::default();
            under.press(vec2(cam.x + at.x * cam.unit, cam.y - at.y * cam.unit), CUSHION / 24.0 * cam.unit);
            under.draw(c, Vec2::ZERO);
        }
        // (Cut short, its cross gets smaller where it is, as everything does.)
        let left = self.left();
        if let Some(at) = self.both.cross().filter(|_| left > 0.0) {
            let by = cam.unit * (1.0 - left);
            let mut small = *cam;
            (small.x, small.y, small.unit) = (cam.x + at.x * by, cam.y - at.y * by, cam.unit * left);
            self.both.front(c, &small);
        }
    }
}

/// A strip that stands before its beak, and not in it: when that comes down behind it, the strip gives way, towards us.
#[optimize(size)]
fn clear(rig: &Rig, strip: Affine3A) -> Affine3A {
    let axis = |a: glam::Vec3A, to: Vec3| {
        let a = Vec3::from(a).normalize_or_zero();
        a * a.dot(to).signum()
    };
    let m = strip.matrix3;
    let (side, up, out) = (axis(m.x_axis, Vec3::X), axis(m.y_axis, Vec3::Y), axis(m.z_axis, Vec3::Z));
    let beak = Vec3::from(rig.hook(Hook::Beak).translation - strip.translation);
    let over = |half: f32, at: f32| smooth(half + 0.14, half + 0.02, at.abs());
    let by = (beak.dot(out) + 0.13).clamp(0.0, 0.22) * over(0.5 * STRIP.x, beak.dot(side)) * over(0.5 * STRIP.y, beak.dot(up)) * smooth(0.6, 0.9, up.y);
    // (Step by step, and no step can be seen: a strip that stirs with every breath is drawn anew in every picture.)
    Affine3A::from_translation(out * (by / 0.015).ceil() * 0.015) * strip
}

/// Between its place on the stage and one on its face (`at`: from the middle between its eyes; `by`: and so far from there, turned back so
/// much, and so much to the left).
#[optimize(size)]
fn worn(rig: &Rig, thing: &Thing, at: Vec3, by: (Vec3, Vec2), k: f32) -> Affine3A {
    let own = thing.place();
    if k <= 0.0 {
        return own;
    }
    let (size, turn, mid) = own.to_scale_rotation_translation();
    let (_, r, on) = (rig.hook(Hook::Face) * Affine3A::from_translation(at + by.0)).to_scale_rotation_translation();
    Affine3A::from_scale_rotation_translation(size, turn.slerp(r * Quat::from_rotation_x(by.1.x) * Quat::from_rotation_z(by.1.y), k), mid.lerp(on, k))
}

impl Work {
    /// The stamp in its beak, or on its forehead, or where it is said to be.
    #[optimize(size)]
    fn stamped_at(&self, rig: &Rig, place: Affine3A) -> Affine3A {
        let on = |hook: Hook, at: Vec3, turn: Quat, k: f32| {
            let (_, r, mid) = (rig.hook(hook) * Affine3A::from_translation(at)).to_scale_rotation_translation();
            let own = place.to_scale_rotation_translation();
            Affine3A::from_scale_rotation_translation(own.0, own.1.slerp(r * turn, k), own.2.lerp(mid, k))
        };
        if self.stuck > 0.0 {
            return on(Hook::Face, vec3(0.0, 0.36, 0.02), turned(0.0, 1.10, 0.0), self.stuck);
        }
        if self.beaked > 0.0 {
            // It bites on the handle, and the stamp hangs out before it. (On its way there it goes around the table, and not through it.)
            let around = Affine3A::from_translation(vec3(0.0, 0.25, 0.35) * bump(self.beaked));
            return around * on(Hook::Beak, vec3(0.0, -0.37, 0.20), turned(0.0, -0.45, 0.0), self.beaked);
        }
        place
    }
    /// So much of everything is left once it has been cut short.
    #[optimize(size)]
    fn left(&self) -> f32 {
        self.gone.map_or(1.0, |t| 1.0 - smooth(0.0, 0.28, t))
    }
    /// How much picture that needs.
    #[optimize(size)]
    fn space_for(&self) -> Room {
        let [side, up] = self.ends.room();
        Room { left: self.far.x.max(side), right: self.far.y.max(side), up: self.far.z.max(up), down: 0.40 }
    }
    /// As many as there are while their hand has the stamp, and while paper flies; else it is only a duck at its table.
    #[optimize(size)]
    fn paces(&self) -> f32 {
        let quick = self.press.is_some() || self.blow < 0.4 || self.grab.is_some() || self.still < 0.5 && self.follows() || self.at == At::Comes || matches!(self.at, At::End(_));
        if quick { crate::pace::QUICK } else { crate::pace::USUAL }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Forty strips and a cart: people read them from the far side of a small table, so they are short, and as wide as the strip at most.
    /// It asks for itself, it hurries nobody, and nobody has done anything wrong.
    #[test]
    fn what_it_asks_for() {
        assert_eq!(DECK.len(), CART + 1);
        let mut said = std::collections::HashSet::new();
        for w in DECK.iter().map(|s| s.0).chain([ME, NOTE, ends::CHICK.trim_end(), ends::GIFT.trim_end()]).chain(RANKS) {
            assert!(said.insert(w), "twice: {w}");
            assert!((2..=5).contains(&w.chars().count()) && crate::text::measure(w, 100.0).x * SIZE / 100.0 <= STRIP.x - 0.04, "{w}");
            assert!(!["快点", "赶紧", "必须", "加班", "扣", "罚", "怪你", "都怪", "老板", "公司"].iter().any(|no| w.contains(no)), "{w}");
        }
        // Everything it draws from is where it is said to be, and what only makes a show does not come up as an ordinary one.
        let is = |k: usize, does: Does| assert!(DECK[k].1 == does, "{}", DECK[k].0);
        (is(FEET[0], Does::Left), is(FEET[1], Does::Right), is(LEAVE[0], Does::Leave(0)), is(LEAVE[1], Does::Leave(1)), is(CART, Does::Cart));
        assert!(CORN.iter().all(|k| matches!(DECK[*k].1, Does::Corn | Does::Two)));
        assert!(NAPS.iter().all(|k| matches!(DECK[*k].1, Does::Naps | Does::Lies)));
        assert!(KEEPS.clone().all(|k| DECK[k].1 == Does::Keeps) && SHOWS.iter().all(|k| DECK[*k].1 != Does::Keeps));
        assert!((0..KEEPS.end).all(|k| FIRST.contains(&k) || CORN.contains(&k) || NAPS.contains(&k) || SHOWS.contains(&k) || LEAVE.contains(&k) || KEEPS.contains(&k)));
        // The words of `LEAVES` are deeds of its.
        assert!(LEAVES.iter().all(|w| super::super::DEEDS.iter().any(|d| d.name == *w)));
    }
}

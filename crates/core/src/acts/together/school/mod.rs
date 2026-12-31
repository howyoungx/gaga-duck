//! School: twelve days, three classes, and people sit beside it.
//!
//! The teacher is a chick, half as large, on a pile of books. It asks, the duck looks at people, and they pass a slip of paper. What is right it
//! has known all along; what is wrong it copies just as gladly. things.rs has what there is to see, ends.rs how a day at school ends.
use super::{makes_room, Both, Deed, NONE};
use crate::acts::keys::{osc, wings};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::grow::Grow;
use crate::mien::{self, Mien};
use crate::mood::today;
use crate::pose::Pose;
use crate::props::bar::pea;
use crate::props::chick::{Chick, Eyes};
use crate::props::{desk, popup, tub};
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Region, Rig, TILT};
use crate::synth::Sound;
use crate::util::{self, bump, hold, lerp, Rng};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use things::{place, Kit, BOOKS, SLIP};

mod ends;
pub(crate) mod things;

/// Sheet 53 is done: school is in the menu, and what it has learned there (acts/skill.rs).
pub const READY: bool = true;

/// Behind its name in the menu.
pub fn line(g: &Grow, today: u32) -> String {
    if g.class >= 12 {
        "（毕业了，回去玩）".into()
    } else if g.class_day == today && g.class > 0 {
        "（今天放学了）".into()
    } else if g.class == 0 {
        "（它说它教）".into()
    } else {
        let class = ["小班", "中班", "大班"][g.class as usize / 4];
        match g.class % 4 {
            3 => format!("（{class}考试）"),
            k => format!("（{class}第 {} 课）", k + 1),
        }
    }
}

/// A lesson is over: `both.done(c, 1)`, and in the same step, if `line` has not said that it has been there today, `Grow::class` goes on
/// by one and `Grow::class_day` is today. Peas, diary, photographs and certificates follow from that by themselves.
pub const DEED: Deed = Deed {
    name: "school",
    menu: "上学",
    feels: ["在上课，别传纸条", "举着翅膀，没人点它"],
    says: &[
        ("school.ready", &["上学？我去教他们。", "书包空的，脑子也轻。", "我坐第一排，离门最近。", "老师比我矮，我让着他。"]),
        ("school.slip", &["别给。……哪张是答案？", "我自己会。先借我看看。", "这题我会，翅膀不会。", "你写的字，长得像你。"]),
        ("school.mine", &["抄？我是在检查它。", "看，全是我想的。", "这叫灵感。纸做的。", "我早会了，在等他问。"]),
        ("school.still", &["我没笑。是脸在笑。", "我坐过了，刚才那会儿。", "屁股没动，是椅子动。", "他先看我的。"]),
        ("school.won", &["老师先动的。记他。", "我赢了。我本来就懒。", "他该去墙边站。踩着书站。", "坐好？我天天这样。"]),
        ("school.after", &["下课。老师该谢谢我。", "学完了。又忘了，正好。", "今天我教得不错。", "作业？我批准不写。"]),
        ("school.exam", &["分数是他抖着手写的。", "看见没。准。红的。", "我客气，没考太多。", "字太多了，我就看准。"]),
        ("school.hat", &["帽子还你。我头大。", "毕业了，老师别送。", "扔得真准。我教的。", "戴着吧，挡风。"]),
        ("school.next", &["昨天那题，我让着它的。", "我把三落在学校了。", "今天没作业，我问过自己。", "同桌，明天你替我去。"]),
    ],
    ends: &["back", "nap"],
    low: 0.35,
    new: |with| Box::new(School::new(with)),
    ..NONE
};

// (One copy of each, made small: see bath/mod.rs.)
#[inline(never)]
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    util::smooth(a, b, x)
}
#[inline(never)]
fn part(a: f32, b: f32, x: f32) -> f32 {
    util::part(a, b, x)
}
#[inline(never)]
fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}

const CROSS: Vec2 = Vec2::new(1.30, 2.00);
/// To its right, and to its left.
const REACHES: [f32; 2] = [1.10, 1.78];
/// Where the board stands, and how high its lower edge is; the teacher, on the ground under the books.
const BOARD: Vec3 = vec3(-1.24, 1.02, -0.40);
const TEACHER: Vec3 = vec3(-1.20, 0.0, 0.62);
/// Behind the duck nobody sees him.
const BEHIND: Vec3 = vec3(0.0, 0.0, -1.0);
/// The table is as small as it is, there; and how high it is after somebody has leant on it.
const SMALL: f32 = 0.80;
const DESK: f32 = 0.98;
const TOP: f32 = desk::TOP * SMALL * SINKS;
const SINKS: f32 = 1.25;
/// The slips lie before it, so far apart.
const APART: f32 = 0.64;
const LANE: f32 = 1.52;
const PEA: f32 = 0.85;
/// The question is put; so long it waits for people, and for those who have not come the last time; at an exam.
const ASKS: f32 = 1.9;
const WAITS: [f32; 3] = [7.0, 4.5, 4.0];
/// It copies; and eats what it has copied from.
const COPIES: f32 = 1.75;
const EATS: f32 = 1.30;
/// It shows what it has; and when it has to better that once more.
const SHOWS: f32 = 2.3;
const TWIST: f32 = 4.7;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    In,
    Ask,
    Wait,
    Copy,
    Show,
    /// Nobody moves; somebody has laughed (true: that was the teacher).
    Still,
    Bursts(bool),
    Grade,
    Hat,
    Back,
    Nap,
}

/// A question: what stands on the board, what on the slips, and which of them is right.
#[derive(Clone, Default)]
struct Quiz {
    board: String,
    slips: [String; 3],
    right: usize,
    /// Peas on the table: a heap, another one, and so many of them it eats.
    peas: [u32; 3],
}
const PICTURES: [[&str; 3]; 3] = [["鸭", "鹅", "嘎"], ["圆", "方", "软"], ["你", "我", "呆"]];
impl Quiz {
    #[optimize(size)]
    fn new(class: usize, words: bool, last: &str, rng: &mut Rng) -> Quiz {
        let mut q = Quiz::default();
        loop {
            q.right = rng.below(3);
            if words {
                let k = rng.below(3);
                q.board = format!("*{}", [3 * class + k, 8][usize::from(class == 2 && k == 2)]);
                let mut all = PICTURES[class];
                all.swap(k, q.right);
                q.slips = all.map(String::from);
            } else {
                let (a, b) = match class {
                    0 => (3 + rng.below(6) as u32, 0),
                    1 => (2 + rng.below(4) as u32, 2 + rng.below(3) as u32),
                    _ => (5 + rng.below(5) as u32, 2 + rng.below(3) as u32),
                };
                let sum = [a, a + b, a - b.min(a)][class];
                q.peas = [[a, 0, 0], [a, b, 0], [a, 0, b]][class];
                q.board = match class { 0 => "几颗？".into(), 1 => format!("{a}+{b}=?"), _ => format!("{a}-{b}=?") };
                let mut wrong = [sum + 1, if sum > 1 { sum - 1 } else { sum + 2 }];
                if rng.chance(0.5) {
                    wrong.swap(0, 1);
                }
                let mut w = wrong.into_iter();
                q.slips = std::array::from_fn(|i| if i == q.right { sum } else { w.next().unwrap_or(0) }.to_string());
            }
            let name = format!("{}{}", q.board, q.slips[q.right]);
            if name != last {
                return q;
            }
        }
    }
    fn name(&self) -> String {
        format!("{}{}", self.board, self.slips[self.right])
    }
}

pub struct School {
    both: Both,
    kit: Kit,
    at: At,
    u: f32,
    dt: f32,
    t: f32,
    begun: bool,
    over: bool,
    old: Option<(Pose, f32)>,
    hops: f32,
    /// The class it is in, 0 to 2; what is on today: 0 numbers, 1 words, 2 sitting still, 3 the exam; and whether that counts.
    class: usize,
    kind: usize,
    counts: bool,
    quiz: Quiz,
    /// How many there have been, and how many there will be.
    n: usize,
    most: usize,
    /// The slip it has taken. Somebody has passed it (else it has taken that itself).
    slip: usize,
    given: bool,
    helps: bool,
    lines: u32,
    /// Sitting still: so often somebody has teased it, when that was; how far the pointer has gone since, and where it was.
    teased: u32,
    since: f32,
    way: f32,
    pointer: Option<Vec2>,
    /// How large everything is that stands there; the slips; and what is on the board.
    size: f32,
    slips: [f32; 3],
    board: String,
    pose: Pose,
    reach: [Reach; 2],
    gone: f32,
}

impl School {
    fn new(with: &str) -> Self {
        School {
            both: Both::new("school", with), kit: Kit::new(), at: At::In, u: 0.0, dt: 0.0, t: 0.0, begun: false, over: false, old: None, hops: 0.0, class: 0, kind: 0, counts: false,
            quiz: Quiz::default(), n: 0, most: 3, slip: 0, given: false, helps: false, lines: 0, teased: 0, since: 9.0, way: 0.0, pointer: None, size: 0.0, slips: [0.0; 3],
            board: String::new(), pose: Pose::default(), reach: Default::default(), gone: 0.0,
        }
    }
    fn go(&mut self, at: At, glides: f32) {
        (self.at, self.u) = (at, 0.0);
        self.old = Some((self.pose, glides));
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    fn exam(&self) -> bool {
        self.kind == 3
    }
    fn begins(&mut self, c: &mut Ctx) {
        let g = &c.memory.grow;
        self.counts = g.class < 12 && !(g.class > 0 && g.class_day == today(c.now));
        self.class = if g.class < 12 { g.class as usize / 4 } else { c.rng.below(3) };
        self.kind = if self.counts { g.class as usize % 4 } else { c.rng.below(3) };
        for (k, name) in ["count", "word", "still", "exam"].iter().enumerate() {
            if self.both.with.split('+').any(|w| w == *name) {
                self.kind = k;
            }
        }
        self.most = if self.both.tired() { 1 } else if self.kind == 2 { 2 } else { 3 };
        self.pose = c.plain;
        self.hops = makes_room(c, REACHES);
    }
    /// Once in a while it has something to say about that.
    fn says(&mut self, c: &mut Ctx, what: &str) {
        c.bubble.hush_read();
        self.both.recite(c, what);
    }
    fn next(&mut self, c: &mut Ctx) {
        if self.n >= self.most {
            return self.ends(c);
        }
        let words = match self.kind { 0 => false, 1 => true, _ => (self.n + self.class) % 2 == 1 };
        self.quiz = Quiz::new(self.class, words, &self.quiz.name(), c.rng);
        if self.kind == 2 {
            self.quiz = Quiz { board: "坐好".into(), slips: ["噗", "嘿", "哈"].map(String::from), ..Quiz::default() };
        }
        self.go(At::Ask, 0.15);
    }

    // ---- what it does ----

    /// It sits: that is higher than one would think.
    fn sits(p: &mut Pose) {
        p.hips.y -= 0.05;
        p.squash *= 0.97;
        p.curious = 0.0;
    }
    #[optimize(size)]
    fn comes_in(&mut self, c: &mut Ctx) {
        let t = self.u;
        c.walk.x += self.hops * if t < 0.6 { self.dt / 0.6 } else { 0.0 };
        self.size = smooth(0.0, 0.35, t);
        let p = &mut *c.pose;
        // Its satchel: it turns that over, and there is one pea in it. Not any more.
        let shakes = hold(t - 0.35, 1.0, 0.12, 0.15);
        p.wing[0].raise += 1.5 * shakes + 0.20 * osc(t, 6.0) * shakes;
        p.wing[0].swing += 0.4 * shakes;
        p.at.y += 0.05 * bump(part(0.0, 0.3, t));
        face(p, &mien::CURIOUS, 0.9, 0.0, shakes);
        face(p, &mien::SMUG, -0.8, 0.0, smooth(1.35, 1.5, t));
        c.score(t - self.dt, t, &[
            (0.05, Sound::Pop, 0.7, 0.6), (0.18, Sound::Board, 1.0, 0.5), (0.30, Sound::Peep, 1.0, 0.5), (0.42, Sound::Rustle, 1.0, 0.5), (0.62, Sound::Rustle, 1.2, 0.5), (0.95, Sound::Tick, 1.5, 0.6),
            (1.45, Sound::Tick, 0.9, 0.7), (1.58, Sound::Tick, 0.9, 0.7), (1.85, Sound::Squeak, 0.6, 0.6),
        ]);
        if self.now(0.45) {
            self.both.say(c, "ready");
        }
        if self.now(1.85) {
            c.soft.bounce(-1.5);
        }
        self.board = "上课".into();
        if t > 2.5 {
            self.next(c);
        }
    }
    #[optimize(size)]
    fn asks(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.now(0.30) {
            self.board = self.quiz.board.clone();
        }
        for i in 0..3 {
            self.slips[i] = smooth(0.0, 0.22, t - 0.75 - 0.14 * i as f32);
        }
        c.score(t - self.dt, t, &[(0.16, Sound::Tick, 0.9, 0.7), (0.30, Sound::Board, 1.2, 0.5), (0.42, Sound::Tick, 0.9, 0.6), (0.78, Sound::Tick, 1.2, 0.5), (0.92, Sound::Tick, 1.35, 0.5), (1.06, Sound::Tick, 1.5, 0.5)]);
        let p = &mut *c.pose;
        Self::sits(p);
        // The board. The slips. The sky.
        face(p, &mien::SMILE, -0.9, 0.4, 1.0);
        face(p, &mien::SURPRISED, 0.0, -0.9, smooth(0.85, 0.95, t));
        face(p, &mien::SHY, 0.5, 1.0, smooth(1.40, 1.50, t));
        // Those are for counting, and it has not had breakfast.
        let eats = self.quiz.peas[2] > 0;
        if eats {
            let k = hold(t - 0.75, 0.75, 0.15, 0.15);
            p.lean.x -= 0.30 * k;
            p.head.x -= 0.30 * k;
            p.at.x += 0.16 * k;
            face(p, &mien::CRAVING, 0.5, -0.9, k);
            p.beak = lerp(p.beak, 0.7 + 0.3 * osc(t, 7.0), k);
            face(p, &mien::CHEWING, 0.4, 0.9, smooth(1.60, 1.70, t));
            c.score(t - self.dt, t, &[(0.95, Sound::Nibble, 1.1, 0.6), (1.65, Sound::Gulp, 1.0, 0.5)]);
        }
        if t > if self.exam() { 1.5 } else { ASKS } + if eats { 0.3 } else { 0.0 } {
            self.wait_for();
        }
    }
    fn wait_for(&mut self) {
        (self.given, self.teased, self.since, self.way) = (false, 0, 0.0, 0.0);
        self.go(if self.kind == 2 { At::Still } else { At::Wait }, 0.15);
    }
    #[optimize(size)]
    fn waits(&mut self, c: &mut Ctx) {
        let t = self.u;
        let most = WAITS[if self.exam() { 2 } else { usize::from(!self.helps && self.n > 0) }];
        let hit = c.touches.iter().find_map(|q| if let Touch::Down(at) = q { self.over(*at) } else { None });
        let p = &mut *c.pose;
        Self::sits(p);
        // It is far too proud to ask: only its eyes go there again and again.
        let turn = (t / 1.5) as usize % 3;
        let k = t % 1.5;
        let s = [0.6, -0.6, 0.0][turn];
        face(p, &mien::SHY, 0.6 * s, 0.9, 1.0);
        face(p, &mien::CURIOUS, s, -0.95, hold(k - 0.1, 0.75, 0.08, 0.10));
        p.head.z += 0.08 * osc(t, 0.6);
        // A wing, by chance, gets in the way of the nearest one.
        let hooks = hold(t - 0.55 * most, 0.7, 0.15, 0.2);
        p.wing[0].raise += 0.5 * hooks;
        p.wing[0].swing += 1.3 * hooks;
        p.lean.x -= 0.18 * hooks;
        face(p, &mien::MONDAY, -0.7, 0.8, hooks);
        // It puts up a wing. Nobody has asked it to.
        let up = hold(t - 1.6, 1.0, 0.12, 0.2);
        p.wing[0].raise += (1.9 + 0.2 * osc(t, 3.0)) * up;
        if self.now(0.55 * most) {
            c.sound(Sound::Slide, 1.4, 0.4);
        }
        if let Some(i) = hit {
            (self.slip, self.given, self.helps) = (i, true, true);
        } else if t > most {
            // (It takes one itself, and that is as good as any.)
            self.slip = if c.rng.chance(0.5) { self.quiz.right } else { c.rng.below(3) };
        } else {
            return;
        }
        c.sound(Sound::Rustle, 1.3, 0.7);
        c.sound(Sound::Whoosh, 1.4, 0.4);
        self.go(At::Copy, 0.12);
    }
    /// It copies behind the slip; and then it eats that.
    #[optimize(size)]
    fn copies(&mut self, c: &mut Ctx) {
        let t = self.u;
        for i in 0..3 {
            if i != self.slip {
                self.slips[i] = 1.0 - smooth(0.1, 0.35, t);
            }
        }
        let p = &mut *c.pose;
        Self::sits(p);
        let hides = hold(t - 0.15, EATS - 0.25, 0.15, 0.12);
        p.head.x -= 0.16 * hides;
        p.squash *= 1.0 - 0.06 * hides;
        // Has anybody seen that? Left. Right.
        let (s, k) = (if t < 0.70 { -1.0 } else { 1.0 }, smooth(0.0, 0.1, t));
        face(p, &mien::SPEECHLESS, s, 0.3, k);
        p.face.eye.iter_mut().for_each(|e| e.upper = 0.6);
        p.head.y += 0.10 * s * hides;
        p.head.z += 0.03 * osc(t, 7.0) * hides;
        let eats = smooth(EATS - 0.10, EATS, t);
        face(p, &mien::CHEWING, 0.6, 0.8, eats);
        p.beak = lerp(p.beak, 0.35 + 0.35 * osc(t, 6.0), eats);
        c.score(t - self.dt, t, &[(0.35, Sound::Tick, 1.8, 0.4), (0.50, Sound::Tick, 1.7, 0.4), (0.65, Sound::Tick, 1.9, 0.4), (0.85, Sound::Tick, 1.7, 0.4), (EATS, Sound::Crunch, 1.2, 0.6), (EATS + 0.35, Sound::Gulp, 1.1, 0.5)]);
        self.reach = [1.0f32, -1.0].map(|m| Reach { to: vec3(0.27 * m, TOP + 0.52, 1.20), along: vec3(-0.5 * m, 0.7, 0.4), out: vec3(0.6 * m, 0.0, 0.8), round: 0.25, grip: hides });
        if self.now(0.30) && self.lines < 2 && self.given {
            self.lines += 1;
            c.bubble.hush_read();
            self.both.say(c, "slip");
        }
        if t > COPIES {
            self.slips = [0.0; 3];
            self.go(At::Show, 0.12);
        }
    }
    fn right(&self) -> bool {
        self.slip == self.quiz.right
    }
    /// The last one it has right, and people have given it that. So it is not quite right yet.
    fn twists(&self) -> bool {
        !self.exam() && self.n + 1 == self.most && self.given && self.right()
    }
    /// What it has written.
    fn answer(&self) -> &str {
        let worse = self.at == At::Show && self.twists() && (1.35..3.05).contains(&self.u);
        &self.quiz.slips[if worse { (self.slip + 1) % 3 } else { self.slip }]
    }
    #[optimize(size)]
    fn shows(&mut self, c: &mut Ctx) {
        let (t, right, twists) = (self.u, self.right(), self.twists());
        if self.now(0.05) {
            c.sound(Sound::Board, 1.3, 0.6);
        }
        if self.now(0.55) {
            c.sound(if right { Sound::Ding } else { Sound::Peep }, if right { 1.3 } else { 0.8 }, 0.5);
            if right && !twists {
                self.board = "对".into();
            }
        }
        let p = &mut *c.pose;
        Self::sits(p);
        p.squash *= 1.0 + 0.05 * hold(t, SHOWS, 0.2, 0.3);
        p.head.x += 0.10;
        face(p, &mien::SMUG, -0.7, 0.4, 1.0);
        p.tail.x += 0.4 * osc(t, 3.0);
        if twists {
            // One stroke more: now it is art. And back again, before he has turned round.
            let writes = hold(t - 1.10, 0.35, 0.06, 0.06) + hold(t - 2.80, 0.35, 0.05, 0.05);
            p.lean.x -= 0.14 * writes;
            p.head.x -= 0.25 * writes;
            face(p, &mien::KEEN, 0.0, -0.9, writes);
            face(p, &mien::STARTLED, -0.9, 0.3, hold(t - 2.45, 0.35, 0.05, 0.05));
            face(p, &mien::SHY, 0.6, 1.0, smooth(3.25, 3.35, t));
            p.face.purse = lerp(p.face.purse, 1.0, smooth(3.25, 3.35, t));
            c.score(t - self.dt, t, &[(1.15, Sound::Tick, 1.7, 0.6), (1.30, Sound::Tick, 1.5, 0.6), (2.0, Sound::Peep, 0.7, 0.7), (2.85, Sound::Tick, 1.8, 0.6), (3.0, Sound::Tick, 1.6, 0.6), (3.7, Sound::Peep, 1.2, 0.5), (4.0, Sound::Ding, 1.3, 0.5)]);
            if self.now(4.0) {
                self.board = "对？".into();
            }
        } else if !right {
            // He has it otherwise. Then he must have it wrong.
            c.score(t - self.dt, t, &[(0.90, Sound::Whoosh, 0.8, 0.5), (1.55, Sound::Tick, 0.8, 0.7)]);
        } else if self.now(0.9) && self.given && !self.exam() && self.n == 0 {
            self.says(c, "mine");
        }
        if t > if twists { TWIST } else if self.exam() { 1.5 } else { SHOWS } {
            self.n += 1;
            self.both.earn(c, 2.0 * self.n as f32 + if self.helps { 3.0 } else { 0.0 });
            self.next(c);
        }
    }
    /// Nobody moves. People do what they can about that.
    #[optimize(size)]
    fn still(&mut self, c: &mut Ctx, poked: bool) {
        let t = self.u;
        self.since += self.dt;
        let at = c.hand.pointer.map(|q| (q - c.spot) / c.unit * vec2(1.0, -1.0)).filter(|q| q.length() < 3.5);
        if let (Some(a), Some(b)) = (at, self.pointer) {
            self.way += a.distance(b);
        }
        self.pointer = at;
        let waves = std::mem::take(&mut self.way);
        self.way = if waves > 1.6 && self.since > 0.9 { 0.0 } else { waves };
        let hit = c.touches.iter().find_map(|q| if let Touch::Down(at) = q { self.over(*at) } else { None });
        let hand = poked || hit.is_some() || waves > 1.6;
        // (Where nobody is, the thought of it is enough.)
        if t > 0.4 && self.since > 0.45 && (hand || self.since > 2.1) {
            self.helps |= hand;
            (self.teased, self.since) = (self.teased + 1, 0.0);
            if let Some(i) = hit {
                self.slips[i] = 1.35;
            }
            c.sound(Sound::Squeak, 1.0 + 0.2 * self.teased as f32, 0.5);
            c.sound(Sound::Puff, 1.4, 0.4);
        }
        self.slips.iter_mut().for_each(|s| *s += (1.0 - *s) * (6.0 * self.dt).min(1.0));
        let n = 5u32.saturating_sub((t / 1.3) as u32).max(1);
        if !self.board.starts_with(&n.to_string()) {
            self.board = n.to_string();
            c.sound(Sound::Tick, 0.9, 0.5);
        }
        let p = &mut *c.pose;
        Self::sits(p);
        p.life = 0.2;
        // Only its eyes.
        let look = at.map_or(vec2(0.5 * osc(t, 0.3), -0.2), |q| ((q - vec2(0.0, 1.4)) * 0.8).clamp(Vec2::NEG_ONE, Vec2::ONE));
        let k = self.teased as f32;
        let fresh = (-2.0 * self.since).exp() * (k > 0.0) as u8 as f32;
        let mine = self.n == 0;
        face(p, &mien::SPEECHLESS, look.x, look.y, 1.0);
        p.face.eye.iter_mut().for_each(|e| (e.upper, e.lower) = (0.8, 0.95));
        if mine {
            p.cheek = [0.35 * k; 2];
            p.flush = 0.30 * k;
            p.at.x += 0.012 * osc(t, 11.0) * k;
            p.face.purse = 0.4 * k;
            face(p, &mien::TICKLED.shut(), 0.0, 0.0, 0.8 * fresh * (k - 1.0).clamp(0.0, 1.0));
            p.cheek = [0.35 * k; 2];
        }
        p.squash *= 1.0 - 0.05 * fresh;
        if self.teased >= 3 && self.since > 0.35 {
            self.go(At::Bursts(!mine), 0.05);
        }
    }
    #[optimize(size)]
    fn bursts(&mut self, c: &mut Ctx, teacher: bool) {
        let t = self.u;
        self.slips = [1.0 - smooth(0.0, 0.25, t); 3];
        if self.now(0.0) || t <= self.dt {
            c.sound(if teacher { Sound::Peep } else { Sound::Burst }, 1.2, 0.9);
        }
        if teacher {
            c.score(t - self.dt, t, &[(0.15, Sound::Peep, 1.4, 0.6), (0.32, Sound::Peep, 1.6, 0.6), (0.50, Sound::Peep, 1.5, 0.6), (0.72, Sound::Thud, 1.4, 0.6), (1.5, Sound::Proud, 1.0, 0.5)]);
        }
        let p = &mut *c.pose;
        Self::sits(p);
        if teacher {
            face(p, &mien::SPEECHLESS, -0.9, 0.0, 1.0);
            face(p, &mien::SMUG, -0.8, -0.3, smooth(1.2, 1.35, t));
            p.squash *= 1.0 + 0.05 * smooth(1.2, 1.5, t);
        } else {
            let laughs = 1.0 - smooth(1.7, 2.0, t);
            mien::laughing(t).on(p, laughs);
            p.head.x += 0.25 * laughs;
            p.lean.x += (0.14 + 0.05 * osc(t, 5.0)) * laughs;
            wings(p, (0.8 + 0.5 * osc(t, 5.5)) * laughs, 0.4 * laughs);
            face(p, &mien::SHY, 0.7, 0.6, 1.0 - laughs);
            c.score(t - self.dt, t, &[(0.10, Sound::Gagaga, 1.0, 0.7), (1.0, Sound::Board, 1.1, 0.5)]);
            if self.now(0.05) {
                c.soft.bounce(2.0);
                (0..4).for_each(|i| c.fx.pop(Bit::Drop, vec2(0.35 * (i as f32 - 1.5), 1.5), c.rng));
            }
        }
        if self.now(1.0) {
            self.board = if teacher { "重来" } else { "坐过" }.into();
        }
        if self.now(1.5) {
            self.says(c, if teacher { "won" } else { "still" });
        }
        if t > 3.1 {
            self.n += 1;
            self.both.earn(c, 3.0 * self.n as f32 + if self.helps { 3.0 } else { 0.0 });
            self.next(c);
        }
    }

    // ---- where things are ----

    fn lies(i: usize) -> Vec3 {
        vec3((i as f32 - 1.0) * APART, 0.0, LANE)
    }
    /// The slip there. (Larger than it looks: nobody has to aim.)
    fn over(&self, at: Vec2) -> Option<usize> {
        let mid = SLIP.y * 0.5 - LANE * self.slants().sin();
        (0..3).find(|i| self.slips[*i] > 0.8 && (at.x - Self::lies(*i).x).abs() < 0.32 && (at.y - mid).abs() < 0.31)
    }
    fn slants(&self) -> f32 {
        lerp(TILT, 0.17, self.size)
    }
    /// The teacher: most of the time on the books, and beside himself.
    #[optimize(size)]
    fn teacher(&self) -> Chick {
        let t = self.u;
        let up = TEACHER + Vec3::Y * BOOKS;
        let still = Chick { at: up, yaw: 0.45, look: vec2(0.5, 0.2), ..Chick::new(0) };
        let to_board = |k: f32| lerp(0.45, 2.75, k);
        match self.at {
            At::In => {
                // Out from behind it, up onto the books, and knock at the board.
                let k = part(0.22, 0.55, t);
                let knocks = hold(t - 1.35, 0.35, 0.10, 0.10);
                Chick { at: BEHIND.lerp(up, k) + Vec3::Y * 0.5 * bump(k), wing: [0.0, 1.3 * knocks + 0.3 * osc(t, 7.0) * knocks], beak: knocks * osc(t, 4.0).max(0.0), squash: 1.0 - 0.2 * bump(part(0.55, 0.75, t)), ..still }
            }
            At::Ask => {
                let knocks = hold(t, 0.6, 0.10, 0.15);
                Chick { wing: [0.0, 1.4 * knocks + 0.4 * osc(t, 6.0) * knocks], beak: hold(t - 0.7, 0.5, 0.05, 0.05) * osc(t, 3.5).abs(), look: vec2(lerp(-0.6, 0.9, smooth(0.6, 0.7, t)), 0.3), ..still }
            }
            // One eye on people.
            At::Wait => Chick { yaw: 0.25, look: vec2(0.9 * osc(t, 0.35), 0.0), head: vec3(0.0, 0.3 * osc(t, 0.35), 0.0), step: t * 9.0, stride: 0.15, ..still },
            // Of course he looks the other way.
            At::Copy => Chick { yaw: to_board(smooth(0.0, 0.25, t) - smooth(EATS, EATS + 0.3, t)), wing: [1.3, 0.0], head: vec3(0.1, 0.0, 0.1 * osc(t, 3.0)), ..still },
            At::Show if self.twists() => {
                let away = hold(t - 0.75, 0.85, 0.18, 0.15) + hold(t - 2.45, 1.05, 0.20, 0.15);
                let shocked = hold(t - 1.75, 0.60, 0.08, 0.15);
                let nods = hold(t - 0.4, 0.3, 0.05, 0.05) + hold(t - 3.9, 0.6, 0.1, 0.1);
                Chick { yaw: to_board(away), wide: shocked, beak: shocked, wing: [1.6 * shocked; 2], blink: hold(t - 3.60, 0.10, 0.03, 0.03) + hold(t - 3.80, 0.10, 0.03, 0.03), head: vec3(-0.25 * nods * osc(t, 3.0).abs(), 0.0, 0.25 * smooth(3.6, 3.7, t)), at: up + Vec3::Y * 0.10 * bump(part(1.72, 1.92, t)), ..still }
            }
            At::Show if self.right() => {
                let hop = |a: f32| bump(part(a, a + 0.25, t));
                Chick { at: up + Vec3::Y * 0.14 * (hop(0.5) + hop(0.8)), wing: [1.5 * hold(t - 0.5, 0.6, 0.05, 0.1); 2], eyes: if t > 0.5 && t < 1.4 { Eyes::Laughing } else { Eyes::Open }, beak: 0.6 * hop(0.5), ..still }
            }
            At::Show => {
                let away = hold(t - 0.85, 1.0, 0.15, 0.2);
                let shocked = hold(t - 0.45, 0.40, 0.05, 0.1);
                Chick { yaw: to_board(away), wide: shocked, beak: shocked, head: vec3(0.0, 0.0, 0.3 * away * osc(t, 0.9)), ..still }
            }
            At::Still => {
                let k = if self.n > 0 { self.teased as f32 } else { 0.0 };
                Chick { at: up + Vec3::X * 0.006 * k * osc(t, 12.0), yaw: 0.6, wing: [0.35, 0.35], squash: 1.0 - 0.05 * k, blink: 0.25 * k, look: vec2(0.6, 0.3), ..still }
            }
            At::Bursts(true) => {
                // Off the books with him.
                let k = part(0.35, 0.72, t);
                let back = part(2.2, 2.5, t);
                let down = up + vec3(-0.12, -BOOKS, 0.42);
                let lies = smooth(0.0, 1.0, k) * (1.0 - smooth(0.0, 0.6, back));
                Chick { at: up.lerp(down, k).lerp(up, back) + Vec3::Y * 0.3 * (bump(k) + bump(back)), roll: 1.35 * lies, eyes: if t < 2.1 { Eyes::Laughing } else { Eyes::Open }, beak: 0.5 + 0.5 * osc(t, 5.0), wing: [1.0 + 0.6 * osc(t, 4.0); 2], ..still }
            }
            At::Bursts(false) => {
                let writes = hold(t - 0.75, 0.5, 0.15, 0.15);
                Chick { yaw: to_board(writes), wide: hold(t, 0.6, 0.03, 0.1), wing: [1.4 * writes, 0.6 * hold(t - 1.5, 0.9, 0.1, 0.2)], ..still }
            }
            _ => self.leaves(still),
        }
    }
}

impl Act for School {
    fn name(&self) -> &'static str {
        "school"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn pads(&self) -> bool {
        matches!(self.at, At::Wait | At::Still)
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let x = CROSS.x.min(c.free(1.0) - 0.25).max(0.30);
        let stop = self.both.step(c, vec2(x, CROSS.y + 0.5 * (CROSS.x - x)), 2.5);
        self.both.huff.still = true;
        // While it sits still a poke is one more thing it has to bear.
        let poked = c.poke.is_some() && self.at == At::Still;
        if poked {
            self.both.huff = Default::default();
        }
        if !std::mem::replace(&mut self.begun, true) {
            self.begins(c);
        }
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        if self.at != At::In {
            self.both.stays(c, REACHES);
        }
        self.reach = Default::default();
        match self.at {
            At::In => self.comes_in(c),
            At::Ask => self.asks(c),
            At::Wait => self.waits(c),
            At::Copy => self.copies(c),
            At::Show => self.shows(c),
            At::Still => self.still(c, poked),
            At::Bursts(teacher) => self.bursts(c, teacher),
            At::Grade => self.grades(c),
            At::Hat => self.throws(c),
            At::Back => self.steps_on(c),
            At::Nap => self.naps(c),
        }
        if let Some((pose, glides)) = &self.old {
            let k = smooth(0.0, *glides, self.u);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
            } else {
                self.old = None;
            }
        }
        self.pose = *c.pose;
        self.both.wear(c.pose);
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.both.packs(dt) | (self.gone < 0.30)
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.both.wants(at) || self.pads() && self.over(at).is_some()
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn room(&self) -> Room {
        Room { left: 2.1, right: 2.0, up: if matches!(self.at, At::Hat | At::Grade) { 3.9 } else { 2.9 }, down: 0.75 }
    }
    fn tilt(&self) -> f32 {
        self.slants()
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        let k = self.size * (1.0 - smooth(0.0, 0.2, self.gone));
        if k > 0.05 {
            for (at, wide) in [(BOARD * vec3(1.0, 0.0, 1.0), 0.45), (TEACHER, 0.32), (vec3(0.0, 0.0, DESK), 0.62)] {
                tub::shade(c, cam, at, wide * k, 0.55 * k);
            }
        }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.2, self.gone);
        let (t, size) = (self.u, self.size * left);
        if size < 0.03 {
            return;
        }
        // The board: it turns round once when somebody has a doubt.
        let stand = BOARD * vec3(1.0, 0.0, 1.0);
        let turns = match self.at {
            At::Show if !self.right() => TAU * smooth(0.90, 1.55, t),
            _ => 0.0,
        };
        let shakes = match self.at { At::In | At::Ask => 0.03 * osc(t, 9.0) * hold(t - 0.1, 0.4, 0.05, 0.2), _ => 0.0 };
        let (at, turn, high) = self.lid().unwrap_or((vec3(BOARD.x, lerp(0.3, BOARD.y, self.size), BOARD.z), vec3(-0.06, 0.12 + turns, shakes), 1.0));
        self.kit.legs(rig, cam, stand, size);
        self.kit.slate(rig, cam, at, turn, high * size, &self.board);
        things::books(rig, cam, TEACHER, size);
        // The table gives a little when it sits down there.
        let sinks = if self.at == At::In { SINKS + 0.22 * (1.0 - smooth(1.80, 1.92, t)) } else { SINKS };
        desk::table(rig, &(place(vec3(0.0, 0.0, DESK), Vec3::ZERO, SMALL * size) * Affine3A::from_scale(vec3(1.0, sinks, 1.0))), cam);
        if self.t > 0.22 && (self.at != At::Hat || self.size > 0.98) {
            let mut k = self.teacher();
            // (When it is cut short he runs behind it.)
            k.at = k.at.lerp(BEHIND, 1.0 - left);
            k.draw(rig, cam);
            if matches!(self.at, At::Ask | At::In) && k.wing[1] > 0.4 {
                popup::stick(rig, k.tip(1), k.tip(1) + vec3(-0.10, 0.34, -0.22), cam);
            }
        }
        // Its satchel, and what was in it.
        if self.at == At::In && t < 1.7 {
            let over = smooth(0.40, 0.60, t);
            let wing = rig.hook(Hook::WingL).transform_point3(Vec3::ZERO);
            let k = smooth(0.0, 0.2, t) * (1.0 - smooth(1.45, 1.65, t)) * left;
            things::satchel(rig, cam, &(place(wing + vec3(0.03, 0.0, 0.16), vec3(0.0, 0.0, PI * over + 0.15 * osc(t, 6.0) * over), k)));
            let q = part(0.80, 1.10, t);
            if q > 0.0 && k > 0.0 {
                pea(rig, cam, vec3(wing.x + 0.10 * q, lerp(wing.y + 0.3, 0.07, q * q), wing.z + 0.2), k, 3.0 * q);
            }
        }
        self.counts(rig, cam, left);
        // The slips.
        for i in 0..3 {
            let (at, turn) = (Self::lies(i), vec3(-0.25, 0.10 * (1.0 - i as f32), 0.05 * (i as f32 - 1.0)));
            let words = &self.quiz.slips[i];
            if self.at == At::Copy && i == self.slip {
                let k = smooth(0.0, 0.18, t);
                let e = smooth(EATS - 0.12, EATS + 0.02, t);
                let beak: Vec3 = rig.hook(Hook::Beak).translation.into();
                let up = vec3(0.0, TOP + 0.30, 1.16);
                let at = at.lerp(up, k).lerp(beak - Vec3::Y * 0.05, e) + Vec3::Y * 0.25 * bump(k);
                self.kit.slip(rig, cam, at, turn.lerp(vec3(0.12, PI, 0.0), k), lerp(1.0, 1.25, k) * (1.0 - e) * left, words);
                continue;
            }
            // Now and then one of them hops, or is hooked.
            let by = if self.at == At::Wait { 0.07 * bump(part(0.0, 0.3, (t - 1.2 - 0.12 * i as f32).rem_euclid(2.4))) } else { 0.0 };
            let most = WAITS[usize::from(!self.helps && self.n > 0)];
            let pulls = if self.at == At::Wait && i == 2 { hold(t - 0.55 * most, 0.7, 0.2, 0.2) } else { 0.0 };
            self.kit.slip(rig, cam, at + Vec3::Y * by - Vec3::Z * 0.16 * pulls, turn + Vec3::Z * 0.12 * pulls, 0.94 * self.slips[i] * left, words);
        }
        // What it has got.
        if self.at == At::Show {
            let k = util::back_out(part(0.0, 0.22, t)) * (1.0 - smooth(-0.18, 0.0, t - if self.twists() { TWIST } else if self.exam() { 1.5 } else { SHOWS })) * left;
            let shivers = if self.twists() { 0.10 * osc(t, 8.0) * (hold(t - 1.10, 0.3, 0.05, 0.05) + hold(t - 2.80, 0.3, 0.05, 0.05)) } else { 0.0 };
            self.kit.slip(rig, cam, vec3(0.0, TOP, 1.12), vec3(-0.10, 0.0, 0.03 + shivers), 1.12 * k, self.answer());
        }
        self.finals(rig, cam, left);
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
}
impl School {
    /// The peas on the table.
    #[optimize(size)]
    fn counts(&self, rig: &mut Rig, cam: &Cam, left: f32) {
        let (t, [a, b, eats]) = (self.u, self.quiz.peas);
        let (k, asked) = match self.at {
            At::Ask => (1.0, true),
            At::Wait | At::Copy => (1.0, false),
            _ => return,
        };
        let k = if self.at == At::Copy { k - smooth(0.9, 1.2, t) } else { k };
        let gap = if b > 0 { 1.0 } else { 0.0 };
        let wide = (a + b) as f32 - 1.0 + gap;
        let beak: Vec3 = rig.hook(Hook::Beak).translation.into();
        for i in 0..a + b {
            let x = (i as f32 + if i >= a { gap } else { 0.0 } - 0.5 * wide) * 0.128;
            let r = crate::props::bar::PEA * PEA;
            let lands = if asked { part(0.0, 0.18, t - 0.30 - 0.05 * i as f32) } else { 1.0 };
            let mut at = vec3(x, TOP + r + 0.5 * (1.0 - lands * lands), DESK + 0.12);
            let mut s = PEA * smooth(0.0, 0.3, lands);
            if i >= a + b - eats && b == 0 {
                let e = if asked { smooth(0.0, 0.16, t - 1.0 - 0.14 * (a - 1 - i) as f32) } else { 1.0 };
                at = at.lerp(beak, e);
                s *= if e >= 1.0 { 0.0 } else { 1.0 };
            }
            pea(rig, cam, at, s * k * left, i as f32);
        }
    }
}
/// (For what ends.rs draws.)
fn turned(at: Vec3, q: Quat, size: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(size.max(0.001)), q, at)
}

//! It sings, and people lead it: as high as they hold the stick, so long its body gets, and so high its voice; held low it is as flat as
//! a pancake, and so is the note. Two chicks sing along. It dares not stop before they do: held still it quacks faster and faster until
//! all the air is out of it. The last note of all grows legs and runs away.
//!
//! What they need for that is in things.rs; what is left of the song, and how it lets people wait for it, in after.rs.
use super::nudge::{Nudge, Wait};
use super::{Both, Deed, NONE};
use crate::acts::keys::osc;
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::grow::Stage;
use crate::hud;
use crate::look;
use crate::mien;
use crate::pet::Means;
use crate::pose::Pose;
use crate::props::chick::{Chick, Eyes};
use crate::reach::Reach;
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth, Wob};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use things::{things, Things, LEG};

mod after;
mod half;
mod things;

pub const DEED: Deed = Deed {
    name: "sing",
    menu: "唱歌",
    far: |p| if p.times > 0 { format!("（跑调 {} 次）", p.far) } else { "（它说它是歌星）".into() },
    feels: ["在唱歌，别鼓掌太早", "嗓子开着，关不上"],
    says: &[
        ("sing.ready", &["勺子是甜的。", "我随便唱，你随便听。", "棒在你手里，调在我肚里。", "先说好，不退票。"]),
        ("sing.nudge", &["你举，我唱。", "棒子，上下动。", "举高一点？", "它在等你的手。"]),
        ("sing.puffed", &["……气放完了。", "你倒是放下啊。", "漏了。", "我没停，是气停了。"]),
        ("sing.high", &["最后一声。举过我头顶。", "还能更高。举。", "收尾要高。举上去。", "举过头顶，我不怕。"]),
        ("sing.runs", &["调跑了。它自己跑的。", "那个音长脚了。", "不是我跑调，是调跑。", "截住它，那是我的。"]),
        ("sing.back", &["回来了。装作没跑过。", "这下在调上了。", "它认识回家的路。", "刚才那段不算。"]),
        ("sing.eats", &["吞了。它还在里面唱。", "吃回来的也算唱。", "这个音有点咸。", "调在肚子里，没丢。"]),
        ("sing.yours", &["该你了。", "你来一句。", "勺子给你。唱。", "别光举棒，唱。"]),
        ("sing.tone", &["……跑调了。", "……还是我来吧。", "……勺子说它累了。", "……没事，我听过更好的。"]),
        ("sing.done", &["唱完了。", "没有了。就这些。", "掌声放门口就行。", "下一场，看心情。"]),
        ("sing.thanks", &["谢谢。", "都坐下。", "太热情了。", "谢谢后排。"]),
        ("sing.yet", &["……还没唱？", "……哦，还没开始。", "……我以为唱完了。", "……那先欠着。"]),
        ("sing.no", &["不——唱——。", "就哼一句。", "嗓子放假了。", "我只在洗澡时唱。"]),
        ("sing.half", &["谁在那儿吹？", "嗓子在搬家。", "这叫高音，你不懂。", "不是我。是你的棒。"]),
        ("sing.next", &["昨天那个调，还没回来。", "嗓子还在昨天。", "楼下问我几点再唱。", "昨天的歌，我改好了。"]),
    ],
    ends: &["runs", "yours"],
    low: 0.21,
    balks: &[("sing.thanks", || Box::<after::Thanks>::default())],
    seen: |p, t, k, you| {
        // It clears its throat: ahem. And looks whether they have noticed.
        let hem = (hold(t - 0.25, 0.32, 0.16, 0.16) + hold(t - 0.65, 0.36, 0.16, 0.18)) * k;
        p.squash *= 1.0 + 0.05 * smooth(0.0, 0.25, t) * k - 0.05 * hem;
        p.head.x += 0.12 * k;
        p.head.y += 0.20 * you * k * smooth(0.9, 1.4, t);
        p.beak = p.beak.max(0.35 * hem);
    },
    mark: Some((20.0 * 60.0, || Box::<after::Tune>::default())),
    new: |with| Box::new(Sing::new(with)),
    ..NONE
};

/// Five notes to an octave, and the first of the next: the pitch of a quack for each, and nothing in between sounds wrong.
pub const TONES: [f32; 6] = [0.625, 0.70, 0.78, 0.94, 1.04, 1.25];
/// How long its body is for the lowest and for the highest of them.
const TALL: [f32; 2] = [0.70, 1.24];
/// Held so high on the stage that is the lowest, and the highest; and that is above its head.
const HELD: [f32; 2] = [0.35, 2.10];
const OVER: f32 = 2.40;
/// One quack in so many seconds.
const BEAT: f32 = 0.46;
/// So many quacks make a song: the first time, when they know it, when it is tired. And that is enough of it, whatever they do.
const SONG: [u32; 3] = [22, 18, 10];
const ENOUGH: f32 = 26.0;
/// They hold the stick still for so many seconds: it gets nervous; and after so many more the air is out.
const STILL: f32 = 1.3;
const NERVES: f32 = 2.9;
/// So long they have to hold it above its head for the last note; after so many seconds without that it does it by itself.
const HOLDS: f32 = 0.8;
const GIVES_UP: f32 = 5.0;
/// The last note runs about for so long before the duck goes and gets it.
const FREE: f32 = 5.2;
const LANE: f32 = 0.85;
/// The song comes down again in so many bounces: when, and how tall it is then.
const FALLS: [(f32, f32, usize); 5] = [(0.0, 1.14, 4), (0.24, 1.00, 3), (0.46, 0.88, 2), (0.66, 0.78, 1), (0.84, 0.70, 0)];
const FALLEN: f32 = 1.45;
const COMES: f32 = 1.35;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Comes,
    Sings,
    /// All the air is out.
    Puffed,
    /// The last note: it waits for the stick above its head.
    High,
    Falls,
    /// That note runs; it has been sent back; the duck has it.
    Runs,
    Back,
    Eats,
    /// Now they are to sing.
    Yours,
    Bows,
}

pub struct Sing {
    both: Both,
    at: At,
    u: f32,
    dt: f32,
    begun: bool,
    old: Option<Pose>,
    pose: Pose,
    /// How the two of them stand just now: whatever they do next, they get into that, and do not snap into it.
    pair: [Option<Chick>; 2],
    things: Rc<Things>,
    end: &'static str,
    /// Where the chicks stand, and how far to the sides there is something to be seen.
    post: f32,
    wide: f32,

    /// The hand: where the stick is, and where that goes; how long it has not moved, and from where; fingers have to press for that.
    stick: Vec2,
    goal: Vec2,
    swing: Wob,
    from: Vec2,
    still: f32,
    touch: bool,
    down: bool,
    wait: Wait,
    shows: f32,
    /// What it does by itself when nobody comes.
    own: f32,

    tall: Wob,
    level: usize,
    beat: f32,
    /// Seconds since the last quack, and since the chicks have sung.
    sang: f32,
    count: u32,
    bars: u32,
    /// How much it has said; and it has asked for a hand.
    words: u32,
    begs: bool,
    sung: f32,
    nerves: f32,
    puffs: u32,
    over: f32,
    fallen: Option<f32>,
    score: Vec<u8>,

    /// The note that runs: the middle of its head, which way it looks, how large it is, its legs, their steps.
    note: Option<(Vec3, f32, f32, f32, f32)>,
    way: f32,
    caught: Vec3,
    spoon: (Vec3, Vec3, f32),
    reach: Reach,
    voice: half::Voice,
    gone: f32,
    t: f32,
}

impl Sing {
    fn new(with: &str) -> Self {
        Sing {
            both: Both::new("sing", with),
            at: At::Comes,
            u: 0.0,
            dt: 0.0,
            begun: false,
            pair: [None; 2],
            old: None,
            pose: Pose::default(),
            things: things(),
            end: "",
            post: 1.45,
            wide: 1.8,
            stick: vec2(1.10, 1.0),
            goal: vec2(1.10, 1.0),
            swing: Wob::default(),
            from: Vec2::ZERO,
            still: 99.0,
            touch: false,
            down: false,
            wait: Wait::default(),
            shows: 9.0,
            own: 1.0,
            tall: Wob { x: 1.0, ..Wob::default() },
            level: 2,
            beat: 0.0,
            sang: 9.0,
            count: 0,
            bars: 0,
            words: 0,
            begs: false,
            sung: 0.0,
            nerves: 0.0,
            puffs: 0,
            over: 0.0,
            fallen: None,
            score: Vec::new(),
            note: None,
            way: 1.0,
            caught: Vec3::ZERO,
            spoon: Default::default(),
            reach: Reach::default(),
            voice: half::Voice::default(),
            gone: 0.0,
            t: 0.0,
        }
    }
    fn go(&mut self, at: At) {
        (self.at, self.u, self.old) = (at, 0.0, Some(self.pose));
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    fn leads(&self) -> bool {
        matches!(self.at, At::Sings | At::Puffed | At::High | At::Falls)
    }
    /// They are at it.
    fn hand(&self) -> bool {
        self.still < 3.2
    }

    #[optimize(size)]
    fn follows(&mut self, c: &mut Ctx) {
        self.touch = c.means == Means::Touch;
        let mut to = None;
        for t in c.touches {
            match *t {
                Touch::Down(p) => (self.down, to) = (true, Some(p)),
                Touch::Move(p) if self.down => to = Some(p),
                Touch::Up(_) | Touch::Lost => self.down = false,
                _ => {}
            }
        }
        if !self.touch {
            to = c.hand.pointer.map(|q| vec2(q.x - c.spot.x, c.spot.y - q.y) / c.unit);
        }
        let to = to.filter(|p| p.x.abs() < 2.7 && (-0.5..3.6).contains(&p.y));
        self.still += c.dt;
        if let Some(p) = to {
            if p.distance(self.from) > 0.09 {
                // (Where the pointer lies when this begins is no sign from anybody.)
                if self.from != Vec2::ZERO || self.touch {
                    self.still = 0.0;
                }
                self.from = p;
            }
            self.goal = p;
        }
        if self.leads() && !self.wait.alone() || self.hand() {
            match self.wait.step(self.dt, self.hand()) {
                Some(Nudge::Shows) => self.shows = 0.0,
                Some(Nudge::Says) if self.at == At::Sings => {
                    self.both.say(c, "nudge");
                    (self.words, self.begs) = (self.words + 1, true);
                }
                _ => {}
            }
        }
        self.shows += self.dt;
        let mut goal = self.goal;
        if self.wait.alone() {
            // Nobody comes: the stick has a will of its own.
            self.own += self.dt;
            goal = vec2(1.05, if self.at == At::High { 2.75 } else { 1.25 + 0.95 * (0.62 * osc(self.own, 0.31) + 0.38 * osc(self.own, 0.73)) });
        } else {
            goal.y += 0.75 * hold(self.shows, 1.1, 0.35, 0.40);
        }
        let was = self.stick;
        let half = if self.hand() { 0.018 } else { 0.10 };
        for (x, g) in [(&mut self.stick.x, goal.x), (&mut self.stick.y, goal.y)] {
            glide(x, g, half, c.dt);
        }
        let fast = ((self.stick - was) / c.dt.max(1e-3)).clamp_length_max(8.0);
        self.swing.step(0.10 * fast.x + 0.05 * fast.y, 3.0, 0.35, c.dt);
    }

    /// One quack of the song.
    #[optimize(size)]
    fn quacks(&mut self, c: &mut Ctx, pitch: f32, beat: f32) {
        if !half::quacks(&mut self.voice, c, pitch) {
            c.cues.push(Cue::sung(Sound::Ga, pitch, 0.70));
        }
        for (i, by) in [1.26, 1.5].into_iter().enumerate() {
            // Both of them come late, each in its own way.
            c.cues.push(Cue { delay: beat * [0.24, 0.50][i], pan: [-0.6, 0.6][i], ..Cue::sung(Sound::Peep, pitch * by * 0.72, 0.30) });
        }
        self.sang = 0.0;
        self.count += 1;
        c.soft.bounce(0.5);
        let side = if self.count % 2 == 0 { 0.80 } else { -0.80 };
        c.fx.pop(Bit::Note, vec2(side, 1.08 * self.tall.x), c.rng);
    }

    /// One more word, if it has not talked enough by now.
    fn adds(&mut self, c: &mut Ctx, occasion: &str) {
        if self.words < 4 && self.both.recite(c, occasion) {
            self.words += 1;
        }
    }

    #[optimize(size)]
    fn comes(&mut self, c: &mut Ctx) {
        let t = self.u;
        let p = &mut *c.pose;
        // Out with the spoon. It has to be tasted first.
        mien::SMUG.looking(0.0, 0.1).on(p, smooth(0.0, 0.12, t));
        let licks = hold(t - 0.45, 0.50, 0.12, 0.12);
        mien::CRAVING.on(p, licks);
        p.face.cross = lerp(p.face.cross, 1.0, licks);
        p.head.x -= 0.10 * licks - 0.04 * osc(t, 5.0) * licks;
        p.head.y += 0.10 * licks;
        p.squash *= 1.0 - 0.07 * hold(t, 0.26, 0.08, 0.12) + 0.05 * smooth(1.0, 1.2, t);
        if self.now(0.05) {
            c.sound(Sound::Whoosh, 1.2, 0.4);
        }
        if self.now(0.50) {
            c.sound(Sound::Nibble, 1.5, 0.3);
        }
        // (Every other time it goes straight on, and has a word left for the end.)
        if self.now(0.80) && self.both.past(c).times % 2 == 0 {
            self.both.say(c, "ready");
            self.words += 1;
        }
        for (at, pitch) in [(0.30, 1.3), (0.55, 1.5)] {
            if self.now(at) {
                c.sound(Sound::Peep, pitch, 0.35);
            }
        }
        if t > COMES {
            self.beat = 0.25;
            self.go(At::Sings);
        }
    }

    #[optimize(size)]
    fn sings(&mut self, c: &mut Ctx) {
        let k = part(HELD[0], HELD[1], self.stick.y);
        if half::breaks(self, c, k) {
            return;
        }
        let level = (k * 5.0).round() as usize;
        let plays = self.hand() || self.wait.alone() || self.shows < 1.2;
        self.sung += self.dt;
        // It dares not stop.
        if self.still > STILL && self.puffs < 2 && !self.wait.alone() && self.still < 90.0 && (!self.touch || self.down) {
            self.nerves += self.dt / NERVES;
        } else {
            self.nerves = (self.nerves - self.dt / 0.5).max(0.0);
        }
        let hot = self.nerves.min(1.0);
        let beat = lerp(BEAT, 0.13, hot.sqrt()) * if plays || hot > 0.0 { 1.0 } else { 2.0 };
        self.beat -= self.dt;
        // (A new note does not wait for its turn.)
        if self.beat <= 0.0 || (level != self.level && self.sang > 0.21) {
            self.beat = beat;
            self.level = level;
            if self.score.last() != Some(&(level as u8)) || self.count % 3 == 0 {
                self.score.push(level as u8);
            }
            self.quacks(c, TONES[level] * (1.0 + 0.10 * hot), beat);
            // (What it stammers when it is nervous is no part of the song.)
            self.bars += u32::from(hot < 0.1);
        }
        self.tall.step(lerp(TALL[0], TALL[1], k) + 0.10 * hot, 4.2, 0.42, self.dt);
        self.sing_face(c.pose, k, hot, c.t);
        if self.nerves >= 1.0 {
            self.puffs += 1;
            self.go(At::Puffed);
            return;
        }
        let song = if self.both.tired() { SONG[2] } else { SONG[usize::from(self.both.past(c).times > 0)] };
        if self.nerves == 0.0 && (self.bars >= song && plays || self.sung > ENOUGH) {
            self.both.earn(c, 10.0);
            // (Whom nobody has answered so far asks for nothing more.)
            if !self.begs {
                self.both.say(c, "high");
                self.words += 1;
            }
            self.go(At::High);
        }
    }
    /// How it looks while it sings: `k` how high, `hot` how nervous.
    #[optimize(size)]
    fn sing_face(&self, p: &mut Pose, k: f32, hot: f32, t: f32) {
        let open = hold(self.sang, 0.24, 0.03, 0.13);
        let to = vec2((self.stick.x / 1.4).clamp(-1.0, 1.0), ((self.stick.y - 1.2) / 1.1).clamp(-1.0, 1.0));
        // Down there it is a bass, and very cool; up there it feels so much that it has to shut its eyes.
        mien::HAPPY.looking(to.x, to.y).put(p);
        mien::MONDAY.looking(to.x, -0.2).on(p, smooth(0.42, 0.12, k));
        mien::BLISS.on(p, smooth(0.70, 0.88, k) * (1.0 - smooth(0.0, 0.2, hot)));
        mien::STARTLED.looking(to.x, to.y).on(p, smooth(0.10, 0.45, hot));
        if hot > 0.72 {
            mien::TICKLED.on(p, smooth(0.72, 0.85, hot));
        }
        p.beak = lerp(0.06, 1.0, open);
        p.face.purse = 0.5 * smooth(0.5, 0.0, k);
        p.face.tongue = 0.0;
        p.cheek = [0.55 * smooth(0.35, 0.0, k) + 0.7 * hot * (1.0 - 0.5 * open); 2];
        p.flush = 0.95 * hot;
        p.squash *= 1.0 + 0.045 * open;
        p.head.x += lerp(-0.20, 0.26, k) + 0.10 * open;
        p.head.y += 0.16 * to.x;
        let sway = (self.sung * PI / BEAT).sin();
        p.lean.z += 0.05 * sway * (1.0 - hot);
        p.hips.x += 0.012 * osc(t, 17.0) * hot;
        // The free wing sings along.
        p.wing[1].raise += lerp(0.35, 1.25, k) + 0.12 * open;
        p.wing[1].swing += 0.35;
        p.tail.x += 0.35 * sway;
        p.curious = 0.0;
        p.life *= 0.4;
        half::sings(&self.voice, p, open);
    }

    /// Pffft.
    #[optimize(size)]
    fn puffs(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.nerves = 0.0;
        if self.now(0.01) || t == 0.0 {
            c.sound(Sound::Puff, 0.7, 0.9);
        }
        if self.now(0.12) {
            c.sound(Sound::Sigh, 0.9, 0.7);
            c.sound(Sound::DuangBelly, 0.8, 0.5);
        }
        for (i, at) in [0.05, 0.11, 0.17, 0.25, 0.34, 0.45].into_iter().enumerate() {
            if self.now(at) {
                c.fx.pop(Bit::Breath, vec2(if i % 2 == 0 { 0.45 } else { -0.45 }, 0.95), c.rng);
            }
        }
        let back = smooth(1.75, 2.15, t);
        self.tall.step(lerp(0.56, 1.0, back), if t < 1.0 { 5.0 } else { 3.0 }, 0.45, self.dt);
        let p = &mut *c.pose;
        let out = 1.0 - back;
        mien::DIZZY.on(p, hold(t, 1.0, 0.05, 0.15));
        mien::SPEECHLESS.on(p, smooth(1.0, 1.15, t));
        p.flush = 0.95 * smooth(0.5, 0.0, t);
        // It flies this way and that way as it empties.
        let whirls = hold(t, 0.62, 0.05, 0.25);
        p.at.x += 0.16 * osc(t, 3.6) * whirls;
        p.roll += 0.14 * osc(t + 0.05, 3.6) * whirls;
        p.beak = p.beak.max(0.5 * whirls);
        p.head.x -= 0.10 * out;
        p.wing.iter_mut().for_each(|w| w.raise += 0.30 * out);
        p.tuft += crate::pose::LIMP * 0.8 * out;
        if self.now(1.0) {
            self.both.recite(c, "puffed");
        }
        if t > 2.3 {
            (self.beat, self.still) = (0.0, if self.hand() { 0.0 } else { 90.0 });
            self.bars += 3;
            self.go(At::Sings);
        }
    }

    #[optimize(size)]
    fn highest(&mut self, c: &mut Ctx) {
        let up = self.stick.y > OVER || (self.stick.y > 1.35 * self.tall.x + 0.9);
        self.over = if up { self.over + self.dt } else { (self.over - 2.0 * self.dt).max(0.0) };
        let gives = part(GIVES_UP, GIVES_UP + 1.0, self.u);
        if gives >= 1.0 {
            self.over += 1.5 * self.dt;
        }
        let k = part(0.0, HOLDS, self.over);
        self.beat -= self.dt;
        if self.beat <= 0.0 {
            self.beat = lerp(BEAT, 0.12, smooth(0.0, 0.5, k));
            self.level = 5;
            self.quacks(c, lerp(TONES[if self.over > 0.0 { 5 } else { 3 }], 1.70, k), self.beat);
        }
        let held = part(HELD[0], OVER, self.stick.y).max(gives);
        self.tall.step(lerp(0.86, 1.26, held) + 0.16 * k, 4.2, 0.45, self.dt);
        self.sing_face(c.pose, 0.6 + 0.4 * k, 0.55 * k, c.t);
        let p = &mut *c.pose;
        if k == 0.0 {
            mien::KEEN.looking(0.2, 1.0).on(p, 0.6);
        }
        p.head.x += 0.10 * k;
        p.wing[1].raise += 0.3 * k;
        p.at.y += 0.03 * k;
        p.foot.iter_mut().for_each(|f| f.pitch -= 0.3 * k);
        if self.now(0.35) || self.now(1.6) || self.now(2.9) {
            // Up there.
            c.fx.pop(Bit::Star, vec2(0.0, 2.45), c.rng);
        }
        if k >= 1.0 {
            self.end = self.both.ending(c);
            c.cues.push(Cue::sung(Sound::Quack, 1.45, 1.0));
            c.sound(Sound::Ding, 1.4, 0.5);
            for x in [-0.5, 0.5, -0.2, 0.2] {
                c.fx.pop(Bit::Star, vec2(x, 2.0), c.rng);
            }
            (self.sang, self.fallen) = (0.0, None);
            self.both.earn(c, 16.0);
            self.go(At::Falls);
        }
    }

    /// The stick goes down, and the whole song comes down after it: duang, duang, duang, duang, duang.
    #[optimize(size)]
    fn falls(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.end != "yours" {
            // The note has come out. It is a good one. It falls down, and stands on two feet.
            const LANDS: f32 = 0.75;
            let k = part(0.0, LANDS, t);
            let from = Rig::place(&self.pose, look::JAW + Vec3::Z * 0.35);
            let to = vec3(0.92, 0.085 + LEG, LANE);
            let at = from.lerp(to, k) + Vec3::Y * 1.0 * bump(k);
            let lands = hold(t - LANDS, 0.25, 0.04, 0.18);
            self.note = Some((at - Vec3::Y * 0.05 * lands, 0.25 * smooth(0.8, 1.2, t), 1.15 * back_out(part(0.0, 0.55, t)), back_out(part(LANDS - 0.15, LANDS + 0.10, t)), 0.0));
            if self.now(LANDS) {
                c.sound(Sound::Pop, 1.4, 0.7);
                c.sound(Sound::Step, 1.5, 0.6);
            }
        }
        if self.fallen.is_none() && (self.stick.y < OVER - 0.25 && t > 0.15 || t > 1.1) {
            self.fallen = Some(0.0);
        }
        let mut goal = 1.38;
        if let Some(f) = self.fallen {
            for (at, tall, level) in FALLS {
                if f >= at {
                    goal = tall;
                }
                if f >= at && (f - self.dt < at || f == 0.0 && at == 0.0) {
                    c.cues.push(Cue::sung(Sound::Ga, TONES[level], 0.8));
                    c.cues.push(Cue { pull: 0.7, ..Cue::new(Sound::DuangBelly, 0.75 + 0.12 * level as f32, 0.55) });
                    c.soft.bounce(-2.2);
                    self.sang = 0.0;
                }
            }
            if f > 1.10 {
                goal = 1.0;
            }
            self.fallen = Some(f + self.dt);
        }
        self.tall.step(goal, 5.5, 0.28, self.dt);
        let p = &mut *c.pose;
        let f = self.fallen.unwrap_or(0.0);
        if self.fallen.is_none() {
            mien::BLISS.put(p);
            p.beak = 1.0;
            p.flush = 0.5;
            p.head.x += 0.36;
            p.wing[1].raise += 1.5;
            p.hips.x += 0.010 * osc(c.t, 15.0);
        } else {
            mien::TICKLED.put(p);
            p.beak = 0.15 + 0.85 * hold(self.sang, 0.18, 0.02, 0.10);
            p.flush = 0.5 * smooth(0.5, 0.0, f);
            p.wing.iter_mut().for_each(|w| w.raise += 0.8 * hold(self.sang, 0.2, 0.04, 0.14) + 0.3 * smooth(1.2, 0.9, f));
            mien::SPEECHLESS.on(p, smooth(1.10, 1.25, f));
        }
        if f > FALLEN {
            self.way = 1.0;
            self.go(if self.end == "yours" { At::Yours } else { At::Runs });
        }
    }

    /// Where the note is seen.
    fn sight(&self) -> Option<Vec2> {
        self.note.map(|n| vec2(n.0.x, n.0.y - 0.10 * n.0.z + 0.10))
    }
    #[optimize(size)]
    fn runs(&mut self, c: &mut Ctx) {
        let t = self.u;
        let Some((mut at, mut yaw, size, _, mut step)) = self.note else { return self.go(At::Bows) };
        let far = self.wide - 0.42;
        // First it only looks round: is anybody watching? Then it is off.
        let speed = 1.75 * smooth(0.45, 0.70, t);
        at.x += self.way * speed * self.dt;
        if at.x * self.way > far {
            self.way = -self.way;
            c.sound(Sound::Squeak, 1.8, 0.3);
        }
        glide(&mut yaw, if speed > 0.0 { 1.0 * self.way } else { 0.5 * osc(t, 2.4) }, 0.05, self.dt);
        let was = step;
        step += 17.0 * self.dt * speed / 1.75;
        at.y = 0.085 + LEG + 0.05 * step.sin().abs();
        if (was / PI).floor() != (step / PI).floor() {
            c.cues.push(Cue { pan: (at.x / 2.0).clamp(-1.0, 1.0), ..Cue::new(Sound::Step, 1.9, 0.35) });
        }
        self.note = Some((at, yaw, size, 1.0, step));
        if self.now(0.50) {
            self.both.say(c, "runs");
            self.words += 1;
            c.sound(Sound::Surprise, 1.0, 0.7);
        }
        self.tall.step(1.0, 4.0, 0.5, self.dt);
        let p = &mut *c.pose;
        let sees = (at.x / 1.2).clamp(-1.0, 1.0);
        mien::SURPRISED.looking(sees, -0.75).put(p);
        mien::HUFFY.looking(sees, -0.75).on(p, smooth(2.6, 2.9, t));
        p.beak *= smooth(2.8, 2.2, t);
        p.head.y += 0.55 * sees;
        p.head.x -= 0.16;
        p.lean.z -= 0.10 * sees;
        p.wing[1].raise += 0.5;
        p.curious = 0.0;
        let hit = self.sight().is_some_and(|n| c.touches.iter().any(|t| matches!(t, Touch::Down(p) if p.distance(n) < 0.45)));
        if hit {
            c.sound(Sound::Squeak, 1.4, 0.7);
            c.fx.pop(Bit::Star, self.sight().unwrap_or_default(), c.rng);
            self.both.earn(c, 22.0);
            self.caught = at;
            self.go(At::Back);
        } else if t > FREE && at.x.abs() < 0.9 {
            self.caught = at;
            self.go(At::Eats);
        }
    }

    /// Back into its beak, in a high bow (`itself`: the duck has got it, after it has run there).
    #[optimize(size)]
    fn swallows(&mut self, c: &mut Ctx, itself: bool) {
        let t = self.u;
        let gets = if itself { 0.62 } else { 0.10 };
        let k = part(gets, gets + if itself { 0.16 } else { 0.55 }, t);
        let gulps = gets + if itself { 0.22 } else { 0.60 };
        self.tall.step(1.0, 4.0, 0.4, self.dt);
        let p = &mut *c.pose;
        let side = self.caught.x.signum();
        if itself {
            // After it!
            let runs = hold(t, 1.15, 0.45, 0.40);
            p.at.x += (self.caught.x * 0.55) * runs;
            let steps = osc(t, 5.5) * hold(t, 0.55, 0.06, 0.06);
            p.roll += 0.12 * steps;
            p.foot[0].at.y += 0.12 * steps.max(0.0);
            p.foot[1].at.y += 0.12 * (-steps).max(0.0);
            p.yaw += 0.45 * side * runs;
            let snaps = hold(t - 0.42, 0.40, 0.14, 0.14);
            p.head.x -= 0.62 * snaps;
            p.lean.x += 0.22 * snaps;
            p.squash *= 1.0 - 0.12 * snaps;
            mien::KEEN.looking(0.5 * side, -0.7).put(p);
            p.beak = hold(t - 0.30, 0.46, 0.20, 0.04);
            p.wing[1].raise += 0.9 * runs;
        } else {
            mien::SURPRISED.looking(0.5 * side * (1.0 - k), 0.5).put(p);
            p.head.x += 0.25 * smooth(0.0, 0.3, t);
            p.beak = 0.9 * hold(t, gulps, 0.15, 0.05);
        }
        let after = t - gulps;
        p.gulp = if after > 0.0 { part(0.0, 0.7, after) } else { 1.0 };
        if after > 0.0 {
            mien::SPEECHLESS.on(p, smooth(0.0, 0.08, after));
            p.cheek = [0.8 * smooth(0.45, 0.1, after); 2];
        }
        // And there it is again: right in tune.
        let sings = after - 0.80;
        let proud = smooth(0.0, 0.08, sings);
        mien::HAPPY.looking(0.0, 0.1).on(p, proud);
        p.beak = p.beak.max(hold(sings, 0.50, 0.04, 0.2));
        p.squash *= 1.0 + 0.16 * hold(sings, 0.55, 0.06, 0.25);
        p.wing[1].raise += 1.2 * hold(sings, 0.8, 0.10, 0.3);
        let mouth = Rig::place(p, look::JAW + vec3(0.0, 0.0, 0.10));
        if self.now(gulps - 0.60 * if itself { 0.0 } else { 1.0 }) {
            c.sound(Sound::Whoosh, 1.5, 0.4);
        }
        if self.now(gulps) {
            c.sound(Sound::Gulp, 1.0, 0.9);
        }
        if self.now(gulps + 0.80) {
            if itself {
                // (From in there it sounds a little different.)
                c.sound(Sound::Muffled, 1.5, 0.9);
                c.soft.kick(Node::Belly, vec3(0.0, 0.8, 2.0));
            } else {
                c.cues.push(Cue::sung(Sound::Proud, 1.15, 0.9));
            }
            for x in [-0.8, 0.8] {
                c.fx.pop(Bit::Note, vec2(x, 1.15), c.rng);
            }
        }
        if self.now(gulps + 1.20) {
            self.adds(c, if itself { "eats" } else { "back" });
        }
        if let Some((at, yaw, size, legs, step)) = &mut self.note {
            *at = self.caught.lerp(mouth, k) + Vec3::Y * if itself { 0.12 } else { 0.95 } * bump(k);
            *yaw = if itself { 0.0 } else { TAU * k };
            *size = 1.15 * (1.0 - 0.75 * smooth(0.55, 1.0, k));
            *legs = 1.0;
            *step += 30.0 * self.dt;
        }
        if t >= gulps {
            self.note = None;
        }
        if after > 3.0 {
            self.go(At::Bows);
        }
    }

    /// They have had the stick all the time. Now they are to sing.
    #[optimize(size)]
    fn asks(&mut self, c: &mut Ctx) {
        let t = self.u;
        const HEARS: f32 = 3.0;
        if self.now(0.35) {
            self.both.say(c, "yours");
            self.words += 2;
        }
        if self.now(HEARS) {
            self.both.recite(c, "tone");
            c.sound(Sound::Sigh, 1.1, 0.5);
        }
        self.tall.step(1.0 - 0.07 * smooth(HEARS, HEARS + 0.2, t), 4.0, 0.5, self.dt);
        let p = &mut *c.pose;
        mien::CURIOUS.looking(0.0, 0.0).put(p);
        // All ears.
        let hears = hold(t - 0.6, HEARS - 0.6, 0.25, 0.10);
        p.head.z += 0.26 * hears;
        p.lean.x += 0.10 * hears;
        p.wing[1].raise += 1.0 * hears;
        p.wing[1].swing += 0.4 * hears;
        mien::TICKLED.shut().on(p, hold(t - HEARS + 0.25, 0.50, 0.05, 0.10));
        p.face.smile = lerp(p.face.smile, -0.8, hold(t - HEARS + 0.25, 0.50, 0.05, 0.10));
        mien::SPEECHLESS.on(p, smooth(HEARS + 0.22, HEARS + 0.34, t));
        if t > HEARS + 2.1 {
            self.go(At::Bows);
        }
    }

    #[optimize(size)]
    fn bows(&mut self, c: &mut Ctx) -> bool {
        let t = self.u;
        self.tall.step(1.0, 4.0, 0.5, self.dt);
        let p = &mut *c.pose;
        mien::SMUG.looking(0.0, 0.1).put(p);
        let bows = hold(t - 0.15, 1.10, 0.25, 0.25);
        mien::BLISS.on(p, bows);
        p.lean.x += 0.22 * bows;
        p.head.x -= 0.42 * bows;
        p.wing[1].raise += 0.9 * bows;
        p.wing[1].swing -= 0.4 * bows;
        if self.now(0.20) {
            c.sound(Sound::Ding, 1.0, 0.5);
            self.both.earn(c, 20.0);
            self.both.done(c, 1);
            let from = self.score.len().saturating_sub(12);
            *c.keeps = Some(Rc::new(after::Score(self.score.split_off(from))));
            self.both.mark(c);
        }
        if self.now(1.40) {
            self.adds(c, "done");
        }
        t > 2.7
    }

    #[optimize(size)]
    fn chick(&self, i: usize) -> Option<Chick> {
        let s = [-1.0, 1.0][i];
        // Out from behind the duck, round its side, and back there when all is over.
        let (k, out) = match self.at {
            At::Comes => (smooth(0.0, 1.0, part(0.12 + 0.12 * i as f32, 1.12 + 0.12 * i as f32, self.u)), 1.0),
            At::Bows => (1.0 - smooth(0.0, 1.0, part(1.60, 2.45, self.u)), -1.0),
            _ => (1.0, 1.0),
        };
        if k <= 0.0 {
            return None;
        }
        let (a, b, z) = (vec3(0.22 * s, 0.0, -1.05), vec3((self.post + 0.25).min(self.wide - 0.2) * s, 0.0, -0.75), vec3(self.post * s, 0.0, 0.38));
        let at = a * (1.0 - k) * (1.0 - k) + b * 2.0 * k * (1.0 - k) + z * k * k;
        let mut c = Chick { at, yaw: -s * 0.40, ..Chick::new(i) };
        c.blink = bump(((self.t + 1.3 * i as f32) % 3.3) / 0.15);
        if k < 1.0 {
            c.yaw = s * out * lerp(1.4, 0.2, k);
            return Some(c.run(self.t, 2.4));
        }
        let look = |c: &mut Chick, x: f32, y: f32| {
            c.look = vec2(x, y);
            c.head.y += 0.20 * x;
        };
        let u = self.u;
        match self.at {
            At::Sings | At::High | At::Falls => {
                // As tall as the big one, and a little late.
                let late = self.sang - [0.10, 0.22][i];
                let open = hold(late, 0.17, 0.03, 0.08);
                c.squash = lerp(1.0, self.tall.x, 0.85) * (1.0 + 0.06 * open);
                c.beak = open;
                c.head.x += 0.5 * (self.tall.x - 0.95) + 0.12 * open;
                c.wing = [0.35 + 0.9 * (self.tall.x - 0.7).max(0.0) + 0.2 * open; 2];
                look(&mut c, ((self.stick.x - at.x) * 0.7).clamp(-1.0, 1.0), (self.stick.y - 0.8).clamp(-1.0, 1.0));
                if self.tall.x > 1.17 {
                    c.eyes = Eyes::Squeezed;
                }
                c.wide = smooth(0.3, 0.8, self.nerves);
            }
            At::Puffed => {
                c.squash = lerp(0.72, 1.0, smooth(0.2, 0.5, u));
                c.wide = hold(u - 0.2, 1.4, 0.1, 0.2);
                c.beak = 0.5 * c.wide;
                look(&mut c, -s, 0.1);
                if u > 1.2 + 0.2 * i as f32 {
                    c = c.hop(u - 1.2 - 0.2 * i as f32);
                }
            }
            At::Runs => {
                let x = self.note.map_or(0.0, |n| n.0.x);
                look(&mut c, ((x - at.x) * 1.2).clamp(-1.0, 1.0), -0.5);
                c.wide = 0.7;
                c.beak = 0.45;
                // It has run right past it!
                let near = smooth(0.55, 0.20, (x - at.x).abs());
                c.at.y += 0.22 * near;
                c.wing = [0.3 + 1.2 * near; 2];
            }
            At::Back | At::Eats if u > 1.65 => c = c.cheer(u - 1.65),
            At::Back | At::Eats => {
                look(&mut c, -s, 0.4);
                c.wide = 0.8;
            }
            At::Yours => {
                let hears = hold(u - 0.7, 2.0, 0.2, 0.1);
                c.pitch += 0.12 * hears;
                c.head.z += 0.22 * s * hears;
                look(&mut c, 0.0, 0.1);
                if u > 2.9 {
                    c.eyes = Eyes::Squeezed;
                    c.wing = [1.7; 2];
                    c.reach = [0.1; 2];
                }
            }
            At::Bows => c = c.bow(u),
            At::Comes => {}
        }
        Some(c)
    }

    /// Where the spoon is, before its beak; and the wing that holds it.
    #[optimize(size)]
    fn holds(&mut self, p: &Pose) {
        let there = match self.at {
            At::Comes => back_out(part(0.05, 0.35, self.u)),
            At::Bows => 1.0 - smooth(1.50, 1.75, self.u),
            _ => 1.0,
        };
        // Beside the beak, and not before its face.
        let mut bowl = Rig::place(p, vec3(0.34, 0.84, 0.80));
        // (Flat as it may be, that does not go into the ground.)
        let mut down = vec3(0.42, -0.90, -0.05).lerp(vec3(0.95, -0.30, 0.05), smooth(0.95, 0.68, p.squash));
        if self.at == At::Comes {
            bowl += vec3(-0.12, 0.10, 0.06) * hold(self.u - 0.42, 0.52, 0.12, 0.12);
        }
        if self.at == At::Yours {
            // Here, take it.
            let k = smooth(0.15, 0.40, self.u) * smooth(3.4, 3.2, self.u);
            bowl = bowl.lerp(vec3(0.42, 0.92, 1.45), k);
            down = down.lerp(vec3(0.25, -0.75, -0.62), k);
        }
        if self.voice.half {
            half::spoon(&mut self.voice, p, matches!(self.at, At::Sings | At::High), self.dt, &mut bowl, &mut down);
        }
        let down = down.normalize();
        self.spoon = (bowl, down, there);
        self.reach = Reach { to: bowl + down * 0.36 + vec3(0.03, 0.0, 0.02), along: vec3(-0.45, 0.45, 0.75), out: vec3(1.0, 0.1, 0.35), round: 0.0, grip: there.clamp(0.0, 1.0) };
    }
}

impl Act for Sing {
    fn name(&self) -> &'static str {
        "sing"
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
        true
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !std::mem::replace(&mut self.begun, true) {
            // On a telephone the choir stands closer together.
            let free = 0.5 * (c.free(1.0) + c.free(-1.0));
            self.post = if free < 1.97 { 0.95 } else { 1.45 };
            self.wide = free.clamp(1.25, 1.85);
            self.wait = Wait::new(c.memory.deeds[super::find("sing").unwrap_or(0)].times > 0);
            self.voice.half = c.memory.grow.stage() == Stage::Lanky;
            self.pose = c.plain;
            self.old = Some(c.plain);
        }
        let x = 1.30f32.min(c.free(1.0) - 0.25).max(0.30);
        let stop = self.both.step(c, vec2(x, 2.15 + 0.5 * (1.30 - x)), 2.5);
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        self.sang += self.dt;
        self.both.stays(c, [self.post + 0.52; 2]);
        self.follows(c);
        let mut over = false;
        match self.at {
            At::Comes => self.comes(c),
            At::Sings => self.sings(c),
            At::Puffed => self.puffs(c),
            At::High => self.highest(c),
            At::Falls => self.falls(c),
            At::Runs => self.runs(c),
            At::Back => self.swallows(c, false),
            At::Eats => self.swallows(c, true),
            At::Yours => self.asks(c),
            At::Bows => over = self.bows(c),
        }
        c.pose.squash *= self.tall.x;
        if let Some(old) = &self.old {
            let k = smooth(0.0, 0.14, self.u);
            if k < 1.0 {
                // (How tall it is glides by itself.)
                let tall = c.pose.squash;
                *c.pose = old.mix(c.pose, k);
                c.pose.squash = lerp(old.squash, tall, k);
            } else {
                self.old = None;
            }
        }
        self.pose = *c.pose;
        self.both.wear(c.pose);
        let p = *c.pose;
        self.holds(&p);
        for i in 0..2 {
            let to = self.chick(i);
            match (&mut self.pair[i], &to) {
                (Some(k), Some(to)) => k.nears(to, 0.035, self.dt),
                (k, _) => *k = to,
            }
        }
        if stop || over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.both.packs(dt) | (self.gone < 0.25)
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.both.wants(at)
            || self.at == At::Runs && self.sight().is_some_and(|n| at.distance(n) < 0.45)
            || self.leads() && if self.touch { at.x.abs() < 2.7 } else { on.is_none() && at.distance(self.stick) < 0.4 }
    }
    fn reach(&self) -> [Reach; 2] {
        [self.reach, Reach::default()]
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn room(&self) -> Room {
        Room { left: 2.05, right: 2.05, up: 3.30, down: 0.45 }
    }
    fn crown(&self, p: &Pose) -> f32 {
        0.20 + 1.85 * p.squash.clamp(0.7, 1.45) + p.at.y
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.touch && self.leads() {
            // A finger needs something to take hold of.
            hud::catches(c, vec2(cam.x + self.stick.x * cam.unit, cam.y - self.stick.y * cam.unit), Vec2::splat(0.45 * cam.unit), hud::round);
        }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.22, self.gone);
        if left <= 0.0 {
            return;
        }
        for i in 0..2 {
            if let Some(mut k) = self.pair[i] {
                if self.gone > 0.0 {
                    // They run behind it.
                    k.at = k.at.lerp(vec3(0.0, 0.0, -1.0), 1.0 - left);
                }
                k.draw(rig, cam);
            }
        }
        let (bowl, down, there) = self.spoon;
        if there * left > 0.02 {
            let turn = Quat::from_rotation_arc(Vec3::NEG_Y, down);
            self.things.spoon(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(there * left), turn, bowl), cam);
        }
        let stick = left * match self.at {
            At::Comes => back_out(part(0.90, 1.20, self.u)),
            At::Runs | At::Yours => 1.0 - smooth(0.0, 0.25, self.u),
            At::Back | At::Eats | At::Bows => 0.0,
            _ => 1.0,
        };
        if stick > 0.02 {
            // It is in their hand, in front of everything.
            let lift = if self.touch && self.down { 0.30 } else { 0.0 };
            let at = cam.place(vec2(cam.x + self.stick.x * cam.unit, cam.y - (self.stick.y + lift) * cam.unit), cam.near + 1.75);
            let tick = 0.16 * hold(self.sang, 0.26, 0.05, 0.18);
            let lean = if self.stick.x > 0.0 { 0.55 } else { -0.55 };
            let turn = Quat::from_rotation_z(lean * (1.0 + tick) + self.swing.x.clamp(-0.7, 0.7));
            self.things.baton(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(stick), turn, at), cam);
        }
        if let Some((at, yaw, size, legs, step)) = self.note {
            let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(0.10 * step.sin());
            self.things.note(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(size * left), turn, at), legs, step, cam);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
}

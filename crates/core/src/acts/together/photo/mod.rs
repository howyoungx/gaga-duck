//! A photograph for its papers. People press the button, and up to that moment it is perfect: every picture shows what it did just then.
//! They fall out one by one; the worst of them is the one it wants to keep, and people can copy it.
//!
//! What it looks like in the pictures is in looks.rs, the pictures themselves are in print.rs: they are made out of what has just been
//! drawn here, nothing else of the screen gets into them, and they are only kept in memory. What is left of it is in after.rs.
use super::{Both, Deed, NONE};
use crate::acts::keys::osc;
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::{capsule, circle, ink, Canvas, SHADE};
use crate::fx::Bit;
use crate::grow::Stage;
use crate::hud;
use crate::look;
use crate::mien;
use crate::pet::{Ask, Means};
use crate::pose::Pose;
use crate::props::chick::Chick;
use crate::reach::Reach;
use crate::rig::{Cam, Region, Rig};
use crate::synth::{Cue, Sound};
use crate::text;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use looks::{BACK, CLOSE, FLAT, FLIES, GOOD, SNEEZE, WAYS};
use print::{Print, TALL, WIDE};
use std::cell::{Cell, RefCell};
use std::f32::consts::PI;
use std::rc::Rc;

mod after;
mod half;
mod looks;
pub(crate) mod print;

pub const DEED: Deed = Deed {
    name: "photo",
    menu: "证件照",
    far: |p| if p.times > 0 { format!("（拍坏 {} 张）", p.far.min(9999)) } else { "（它说一张就够）".into() },
    feels: ["在绷着，快按", "美着呢，别催"],
    says: &[
        ("photo.ready", &["拍吧。这边脸贵一点。", "一张就够。你准备好。", "按吧，我一直这么美。", "快点拍，美有时限。"]),
        ("photo.after", &["刚才那下不算。", "你按早了，美在后面。", "那是别的鸭子。", "相机坏了吧。我没坏。"]),
        ("photo.hold", &["拍了没？我快撑不住了。", "别按。……你按了吧。", "快……按……", "美是要憋气的。"]),
        ("photo.mine", &["你不会拍，我来。", "让开，看专业的。", "还是得靠我自己。", "学着点。用屁股按。"]),
        ("photo.best", &["这张最像我，留着。", "证件要真实，就用这张。", "这张有神。就它了。", "别的都太普通了。"]),
        ("photo.nice", &["这张太好看，不像我。", "别看。拍得太正常了。", "这谁啊，这么好看。", "这张不能给人看。"]),
        ("photo.hair", &["不拍。……头发先弄好。", "等等，有一根不听话。", "先别拍。它又翘了。", "头发没到齐，不拍。"]),
        ("photo.half", &["镜头缩水了。", "我还没长完，等等。", "你往后退。再退。", "刚才还装得下的。"]),
        ("photo.next", &["昨天那张，我天天看。", "证件照贴哪儿了？", "昨天我眨眼了吗？", "再拍一张？就一张。"]),
    ],
    ends: &["best", "nice"],
    low: 0.24,
    balks: &[("photo.hair", || Box::<after::Hair>::default())],
    seen: |p, t, k, you| {
        // It has heard "photograph", and holds still already.
        let on = smooth(0.1, 0.35, t) * k;
        looks::strikes(p, on, you);
    },
    mark: Some((20.0 * 60.0, || Box::<after::Badge>::default())),
    new: |with| Box::new(Photo::new(with)),
    ..NONE
};

/// What gets into a picture: the middle of it on the stage, and half of its width and its height.
const MID: Vec2 = vec2(0.0, 1.16);
const HALF: Vec2 = vec2(0.95, 1.05);
/// So many of them.
const ALL: usize = 4;
const TIRED: usize = 2;
/// It stands like that for so long after the button; flat as a pancake it needs longer.
const FREEZE: f32 = 0.45;
const LIES: f32 = 1.0;
/// It holds its pose: more and more beautiful, a wink, and from then on it is hard work.
const SHINES: f32 = 1.5;
const WINKS: f32 = 2.5;
const HARD: f32 = 4.0;
/// Nobody presses: it breathes out, and begins again. And after so many seconds it does it itself.
const BREATHES: f32 = 8.0;
const ITSELF: f32 = 15.0;
/// It presses the button itself, and that takes the picture so much later.
const SITS: f32 = 0.72;
const TIMER: f32 = 2.35;
/// It laughs, and the camera takes that by itself.
const CLICKS: f32 = 1.05;
const SHOWN: f32 = 4.4;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Comes,
    Posed,
    Snap(usize),
    /// It does it itself.
    Mine,
    /// It gives up, and that is a good one.
    Laughs,
    Picks,
    Bye,
}

struct Card {
    print: Option<Rc<Print>>,
    look: usize,
    /// Seconds since the camera has let go of it.
    age: f32,
}

pub struct Photo {
    both: Both,
    at: At,
    u: f32,
    t: f32,
    dt: f32,
    begun: bool,
    old: Option<Pose>,
    pose: Pose,
    phone: bool,
    /// It is half grown: and so much higher they hold the camera then.
    half: Option<f32>,
    end: &'static str,
    hand: Vec2,
    /// Nobody has pressed for so long; and it does the rest by itself.
    idle: f32,
    alone: bool,
    talked: bool,
    boasts: bool,
    /// How many it will be this time.
    all: usize,
    pressed: f32,
    flash: f32,
    cards: Vec<Card>,
    /// The one in its wing, since when, and whether people have asked for it.
    held: Option<(usize, f32)>,
    bare: f32,
    copied: Option<f32>,
    /// What is to be photographed in the next picture that is drawn, and what came of that.
    take: Cell<Option<(Vec2, Vec2, bool)>>,
    taken: RefCell<Option<Print>>,
    /// Somebody copies it: then it is alone with its photograph.
    still: Cell<bool>,
    chicks: f32,
    flies: f32,
    reach: [Reach; 2],
    /// How far a press on the button counts, and the smallest letters.
    near: f32,
    small: f32,
    gone: f32,
}

impl Photo {
    fn new(with: &str) -> Self {
        Photo {
            both: Both::new("photo", with),
            at: At::Comes,
            u: 0.0,
            t: 0.0,
            dt: 0.0,
            begun: false,
            old: None,
            pose: Pose::default(),
            phone: false,
            half: None,
            end: "",
            hand: Vec2::splat(9.0),
            idle: 0.0,
            alone: false,
            talked: false,
            boasts: false,
            all: ALL,
            pressed: 9.0,
            flash: 9.0,
            cards: Vec::new(),
            held: None,
            bare: 0.0,
            copied: None,
            take: Cell::default(),
            taken: RefCell::default(),
            still: Cell::default(),
            chicks: 0.0,
            flies: 9.0,
            reach: Default::default(),
            near: 0.24,
            small: 13.0,
            gone: 0.0,
        }
    }
    fn go(&mut self, at: At) {
        // (What the button does to it is there in the very same picture.)
        self.old = if matches!(at, At::Snap(_)) { None } else { Some(self.pose) };
        (self.at, self.u) = (at, 0.0);
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    fn button(&self) -> Vec2 {
        if self.phone { vec2(0.80, 0.02) } else { vec2(1.10, 0.02) }
    }
    /// Click: this is what is photographed.
    fn shoots(&mut self, c: &mut Ctx, look: usize) {
        c.sound(Sound::Switch, 1.5, 0.9);
        c.sound(Sound::Tick, 1.9, 0.7);
        self.flash = 0.0;
        let part = match look {
            CLOSE => (looks::close(), vec2(0.46, 0.51)),
            FLAT => (MID - Vec2::Y * 0.32, HALF),
            _ => half::part(look).unwrap_or((MID, HALF)),
        };
        self.take.set(Some((part.0, part.1, look == SNEEZE)));
        self.cards.push(Card { print: None, look, age: -FREEZE });
    }

    #[optimize(size)]
    fn comes(&mut self, c: &mut Ctx) {
        let t = self.u;
        let p = &mut *c.pose;
        // It looks whether the light is right, and spits on its curl.
        mien::CURIOUS.looking(0.6, 0.7).on(p, hold(t, 0.55, 0.12, 0.12));
        p.head.y += 0.25 * hold(t, 0.55, 0.12, 0.12);
        looks::strikes(p, back_out(part(0.55, 0.90, t)), 1.0);
        p.squash *= 1.0 + 0.06 * hold(t - 0.55, 0.40, 0.10, 0.25);
        for (at, pitch) in [(0.10, 1.5), (0.18, 1.6), (0.26, 1.7), (0.34, 1.8)] {
            if self.now(at) {
                c.sound(Sound::Tick, pitch, 0.4);
            }
        }
        if self.now(0.85) {
            self.both.say(c, "ready");
            c.sound(Sound::Ding, 1.5, 0.3);
        }
        if t > 1.0 {
            self.go(At::Posed);
        }
    }

    #[optimize(size)]
    fn poses(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.idle += self.dt;
        let n = self.cards.len();
        let p = &mut *c.pose;
        looks::strikes(p, 1.0, 1.0);
        if self.half.is_some() {
            half::poses(p, n, self.all, t);
        }
        // First a look at what has just come out.
        let sees = if n == 0 { 0.0 } else { hold(t - 0.10, 0.95, 0.15, 0.20) };
        let side = if self.phone { vec2(0.0, -1.0) } else { vec2(-1.0, 0.0) };
        mien::SPEECHLESS.on(p, sees);
        p.face.look = [lerp(p.face.look[0], side.x, sees), lerp(p.face.look[1], side.y, sees)];
        p.head.y += 0.55 * side.x * sees;
        p.head.x += 0.20 * side.y * sees;
        let after = if n == 0 { 0.0 } else { 0.8 };
        let t = t - after;
        looks::shines(p, smooth(SHINES - 0.3, SHINES, t), bump(part(WINKS, WINKS + 0.55, t)));
        let hard = part(HARD - 0.3, BREATHES - 1.2, t);
        looks::strains(p, hard, self.t);
        if n == 1 && self.now(0.30) {
            self.both.recite(c, if self.half.is_some() { "half" } else { "after" });
        }
        for at in [SHINES, WINKS + 0.2] {
            if self.now(at + after) {
                c.sound(Sound::Ding, 1.7, 0.35);
                for x in [-0.62, 0.70] {
                    c.fx.pop(Bit::Star, vec2(x, 1.75), c.rng);
                }
            }
        }
        if self.now(HARD + 0.7 + after) && !std::mem::replace(&mut self.talked, true) {
            self.both.recite(c, "hold");
        }
        if hard > 0.2 && (t * 3.0).fract() < 3.0 * self.dt {
            c.sound(Sound::Stretch, 1.0 + hard, 0.5);
            c.fx.pop(Bit::Sweat, vec2(0.5, 1.6), c.rng);
        }
        let near = self.hand.distance(self.button()) < 0.55;
        let button = self.button();
        let hit = c.touches.iter().any(|q| matches!(q, Touch::Down(q) if q.distance(button) < self.near));
        if hit && self.flash > 1.0 {
            (self.idle, self.alone, self.pressed) = (0.0, false, 0.0);
            let first = self.both.past(c).times == 0 && n == 0;
            let look = if hard > 0.12 {
                FLAT
            } else if first {
                0
            } else {
                self.both.pick(c, "photo.looks", WAYS)
            };
            // (They do not come twice on one strip.)
            let look = if look != FLAT && self.cards.iter().any(|q| q.look == look) { (0..WAYS.len()).find(|k| self.cards.iter().all(|q| q.look != *k)).unwrap_or(look) } else { look };
            let look = if self.half.is_some() { half::look(n, self.all) } else { look };
            self.go(At::Snap(look));
            return;
        }
        let good = n >= 2 && (t > 6.0 && !near && self.both.past(c).times > 0 || self.end == "nice" && n == self.all - 1 && t > 3.3);
        if good && !self.alone && self.half.is_none() {
            self.go(At::Laughs);
        } else if self.idle > if self.both.tired() { 4.0 } else { ITSELF } || self.alone {
            self.alone = true;
            self.go(At::Mine);
        } else if t > BREATHES {
            c.sound(Sound::Sigh, 1.1, 0.6);
            c.fx.pop(Bit::Breath, vec2(0.3, 1.1), c.rng);
            self.go(At::Posed);
        }
    }

    #[optimize(size)]
    fn snaps(&mut self, c: &mut Ctx, look: usize) {
        if self.u <= self.dt && self.flash > 0.5 {
            self.shoots(c, look);
            c.bubble.hush();
            match look {
                SNEEZE => c.cues.push(Cue::new(Sound::Burst, 1.3, 0.9)),
                BACK => c.sound(Sound::Squeak, 0.9, 0.7),
                CLOSE => c.sound(Sound::Muffled, 0.8, 0.8),
                FLIES => {
                    self.flies = 0.0;
                    c.cues.push(Cue::new(Sound::Peep, 1.5, 0.9));
                    c.sound(Sound::Whoosh, 1.5, 0.6);
                }
                FLAT => {
                    c.sound(Sound::Puff, 0.7, 1.0);
                    c.cues.push(Cue { pull: 0.8, ..Cue::new(Sound::DuangBelly, 0.8, 0.8) });
                }
                _ => c.cues.push(half::sounds(look).unwrap_or(Cue::new(Sound::Ga, 0.8, 0.8))),
            }
            if look == FLAT {
                for x in [-0.6, 0.6, -0.4, 0.4] {
                    c.fx.pop(Bit::Breath, vec2(x, 0.6), c.rng);
                }
            }
            self.both.earn(c, 5.0 + 3.0 * self.cards.len() as f32);
        }
        looks::ruined(c.pose, look, self.u);
        if self.u > if look == FLAT { LIES } else { FREEZE } {
            self.next(c);
        }
    }
    /// One more is done: what comes now?
    fn next(&mut self, c: &mut Ctx) {
        let n = self.cards.len();
        if n == self.all - 1 && self.end.is_empty() && self.half.is_none() {
            self.end = self.both.ending(c);
        }
        if n >= self.all {
            self.end = "best";
        }
        self.go(if n >= self.all {
            At::Picks
        } else if n == self.all - 1 && self.end != "nice" && self.half.is_none() || self.alone {
            At::Mine
        } else {
            At::Posed
        });
    }

    /// Out of the picture, bottom on the button, and back into the picture. Nearly.
    #[optimize(size)]
    fn itself(&mut self, c: &mut Ctx) {
        let t = self.u;
        let n = self.cards.len() - usize::from(t > TIMER);
        let x = (self.button().x + 0.50).min(c.free(1.0) - 0.45);
        // (Where it has only just said something, a little later.)
        if (self.now(0.10) || self.now(1.0)) && !self.boasts && (n + 1 == self.all && !self.alone || n == 0) {
            self.boasts = self.both.recite(c, "mine");
        }
        if self.now(SITS) {
            self.pressed = 0.0;
            c.sound(Sound::Squeak, 1.2, 0.7);
            c.sound(Sound::Tick, 0.9, 0.9);
        }
        let p = &mut *c.pose;
        let out = smooth(0.0, 0.50, t);
        let back = smooth(TIMER - 0.46, TIMER + 0.03, t);
        // Each time it misses by something else.
        let to = [0.52, -0.56, 0.64, 0.50][n.min(3)];
        p.at.x += lerp(x * out, to, back);
        let walks = hold(t, 0.52, 0.06, 0.06) + hold(t - TIMER + 0.45, 0.60, 0.05, 0.05);
        let step = osc(t, 4.5) * walks;
        p.foot[0].at.y += 0.13 * step.max(0.0);
        p.foot[1].at.y += 0.13 * (-step).max(0.0);
        p.roll += 0.10 * step;
        p.yaw += 1.35 * out * (1.0 - smooth(0.90, 1.20, t));
        mien::SMUG.looking(-0.4, 0.0).on(p, out);
        // Down on it.
        let sits = hold(t - SITS + 0.16, 0.36, 0.12, 0.14);
        p.squash *= 1.0 - 0.22 * sits;
        p.lean.x -= 0.24 * sits;
        p.tail.y += 0.5 * sits;
        // There is time. There is time. There is none.
        let waits = hold(t - 1.10, 0.85, 0.15, 0.08);
        looks::strikes(p, waits, -1.0);
        let late = smooth(TIMER - 0.52, TIMER - 0.44, t);
        mien::STARTLED.looking(-1.0, 0.1).on(p, late);
        p.yaw -= 2.45 * smooth(TIMER - 0.42, TIMER - 0.12, t);
        p.wing.iter_mut().enumerate().for_each(|(i, w)| w.raise += (1.4 + 0.5 * osc(t + 0.1 * i as f32, 5.0)) * late);
        p.lean.x += 0.20 * late;
        if late > 0.0 {
            p.foot[0].at.z -= 0.22 * back;
            p.foot[0].at.y += 0.10 * back;
            p.foot[0].pitch -= 0.7 * back;
        }
        for (k, at) in [1.05, 1.45, 1.85].into_iter().enumerate() {
            if self.now(at) {
                c.sound(Sound::Peep, 1.0 + 0.12 * k as f32, 0.6);
            }
        }
        if self.now(TIMER - 0.45) {
            c.sound(Sound::Gagaga, 1.2, 0.8);
        }
        if self.now(TIMER) {
            self.shoots(c, BACK + 100);
            self.both.earn(c, 5.0 + 3.0 * self.cards.len() as f32);
        }
        if t > TIMER + FREEZE + 0.15 {
            self.next(c);
        }
    }

    /// All the air is out, and nobody looks. So it laughs.
    #[optimize(size)]
    fn laughs(&mut self, c: &mut Ctx) {
        let t = self.u;
        let p = &mut *c.pose;
        mien::SPEECHLESS.on(p, hold(t, 0.50, 0.10, 0.15));
        p.squash *= 1.0 - 0.07 * hold(t, 0.55, 0.12, 0.2);
        looks::lovely(p, smooth(0.45, 0.70, t) * smooth(CLICKS + 0.75, CLICKS + 0.62, t), t);
        let after = t - CLICKS - 0.65;
        mien::STARTLED.looking(0.0, 0.0).on(p, hold(after, 0.75, 0.05, 0.15));
        if self.now(0.05) {
            c.sound(Sound::Sigh, 1.0, 0.6);
            c.bubble.hush();
        }
        if self.now(0.60) {
            c.sound(Sound::Chuckle, 1.1, 0.7);
        }
        if self.now(CLICKS) {
            if self.end.is_empty() {
                self.both.ending(c);
            }
            self.end = "nice";
            self.shoots(c, GOOD);
            c.sound(Sound::Ding, 1.3, 0.5);
        }
        if self.now(CLICKS + 0.70) {
            c.sound(Sound::Surprise, 1.2, 0.8);
        }
        if t > CLICKS + 1.25 {
            self.go(At::Picks);
        }
    }

    /// Which of them is it? The worst, or it is much too good.
    #[optimize(size)]
    fn picks(&mut self, c: &mut Ctx) {
        let t = self.u;
        let nice = self.end == "nice" && self.cards.last().is_some_and(|k| k.look == GOOD);
        let takes = if nice { 0.05 } else { 1.70 };
        if self.now(takes) {
            let rank = |k: usize| [half::FEET, FLAT, 0, CLOSE, SNEEZE, FLIES, BACK].iter().position(|q| *q == k).unwrap_or(9);
            let k = if nice { self.cards.len() - 1 } else { (0..self.cards.len()).min_by_key(|k| rank(self.cards[*k].look)).unwrap_or(0) };
            self.held = Some((k, 0.0));
            c.sound(Sound::Whoosh, 1.3, 0.5);
            c.sound(Sound::Pop, 1.2, 0.6);
        }
        let hold_ = self.held.map_or(0.0, |h| smooth(0.0, 0.30, h.1));
        let told = takes + 0.55;
        if self.now(told) {
            self.both.say(c, if nice { "nice" } else { "best" });
            c.sound(if nice { Sound::Wronged } else { Sound::Proud }, 1.1, 0.7);
            self.both.earn(c, 20.0);
        }
        let hit = |s: &Self, q: Vec2| q.distance(s.spot()) < 0.55 || (q - s.line()).abs().cmplt(vec2(0.75, 0.17)).all() || !s.phone && q.x < -1.0;
        let down = c.touches.iter().any(|q| matches!(q, Touch::Down(q) if hit(self, *q)));
        if nice && self.bare == 0.0 && (t > SHOWN || down && t > told) {
            self.bare = 1e-3;
            c.sound(Sound::Squeak, 1.3, 0.5);
        } else if self.bare > 0.0 || !nice {
            if down && t > told && self.copied.is_none_or(|k| k > 1.0) {
                self.copied = Some(0.0);
                c.asks.push(Ask::Copy);
                c.sound(Sound::Tick, 1.6, 0.6);
            }
        }
        if self.bare > 0.0 {
            self.bare += self.dt;
        }
        let shows = if nice { smooth(0.0, 0.25, self.bare) } else { 1.0 };
        let p = &mut *c.pose;
        // Along the strip: no; no; no; that one!
        let looks_ = if nice { 0.0 } else { hold(t, takes, 0.15, 0.10) };
        let row = (0.5 - 0.5 * (t * 2.0 * PI / 1.7).cos()) * 2.0 - 1.0;
        let to = if self.phone { vec2(0.8 * row, -0.9) } else { vec2(-0.95, 0.7 * row) };
        mien::CURIOUS.looking(to.x, to.y).on(p, looks_);
        p.head.y += if self.phone { 0.35 * row } else { -0.55 } * looks_;
        p.head.x += 0.20 * to.y * looks_;
        p.at.x += if self.phone { 0.0 } else { -0.22 * looks_ };
        let step = osc(t, 3.4) * hold(t, 0.4, 0.05, 0.05);
        p.foot[0].at.y += 0.08 * step.max(0.0);
        p.foot[1].at.y += 0.08 * (-step).max(0.0);
        // And here it is.
        mien::SMUG.looking(-0.1, 0.05).on(p, hold_ * shows);
        mien::SHY.on(p, hold_ * (1.0 - shows));
        p.flush = 0.45 * hold_ * (1.0 - shows);
        p.yaw -= 0.12 * hold_ * shows;
        p.head.z += 0.10 * hold_ * shows;
        p.head.x += 0.10 * hold_ * shows;
        p.squash *= 1.0 + 0.05 * bump(part(0.0, 0.4, t - takes));
        p.curious = 0.0;
        if let Some(k) = &mut self.copied {
            *k += self.dt;
            mien::HAPPY.on(p, hold(*k, 1.4, 0.10, 0.30));
        }
        let stays = if nice { self.bare > 4.5 } else { t > takes + 5.5 };
        if stays && self.copied.is_none_or(|k| k > 2.2) {
            self.go(At::Bye);
        }
    }
    #[optimize(size)]
    fn leaves(&mut self, c: &mut Ctx) -> bool {
        if self.now(0.02) || self.u == 0.0 {
            c.sound(Sound::Whoosh, 1.1, 0.4);
            self.both.earn(c, 22.0);
            let bad = self.cards.iter().filter(|k| k.look != GOOD).count() as u32;
            self.both.done(c, bad);
        }
        if self.now(0.38) {
            if let Some((print, look)) = self.held.and_then(|h| self.cards.get(h.0)).map(|k| (k.print.clone(), k.look)) {
                *c.keeps = Some(Rc::new(after::Kept { print, look }));
            }
            self.both.mark(c);
            c.sound(Sound::Pop, 1.5, 0.5);
        }
        let p = &mut *c.pose;
        mien::SMUG.looking(0.0, -0.6).on(p, hold(self.u, 1.0, 0.1, 0.2));
        p.head.x -= 0.12 * hold(self.u, 0.9, 0.2, 0.3);
        self.u > 1.0
    }

    /// Where the one in its wing is: before its belly, where nobody is to see it, or up beside its face.
    fn spot(&self) -> Vec2 {
        let nice = self.end == "nice";
        let up = if nice { back_out(part(0.0, 0.30, self.bare)) } else { 1.0 };
        let x = if self.phone { 0.76 } else { 0.90 };
        vec2(0.36, 0.66).lerp(vec2(x, 1.30), up)
    }
    fn line(&self) -> Vec2 {
        if self.phone { vec2(0.0, 2.32) } else { vec2(0.0, -0.13) }
    }
    /// Where this one is just now: on the stage, how large, how it leans, how near.
    #[optimize(size)]
    fn lies(&self, k: usize) -> (Vec3, f32, f32, bool) {
        let card = &self.cards[k];
        // Out of the slot below the picture, a breath, and over to the others.
        let (slides, goes) = (back_out(part(0.0, 0.30, card.age)), smooth(0.50, 0.85, card.age));
        let out = vec2(0.28, lerp(0.36, 0.17, slides));
        let home = if self.phone { vec2(-0.78 + 0.40 * k as f32, -0.13) } else { vec2(-1.30, 1.84 - 0.50 * k as f32) };
        let lean = [0.05, -0.06, 0.03, -0.04][k % 4];
        let at = out.lerp(home, goes) + Vec2::Y * 0.30 * bump(goes);
        let size = lerp(1.10 * slides, if self.phone { 0.78 } else { 0.94 }, goes);
        let mut o = (at.extend(1.7), size, lean + 0.10 * osc(card.age, 3.0) * hold(card.age, 0.5, 0.05, 0.3), false);
        if let Some((_, since)) = self.held.filter(|h| h.0 == k) {
            let f = smooth(0.0, 0.32, since);
            let covers = self.end == "nice" && self.bare < 0.12;
            let to = self.spot().extend(if covers { 0.80 } else { 1.05 });
            o.0 = o.0.lerp(to, f) + Vec3::Y * 0.25 * bump(f);
            o.1 = lerp(o.1, if self.end == "nice" && self.bare == 0.0 { 1.0 } else if self.phone { 1.4 } else { 1.80 }, f);
            o.2 = lerp(o.2, -0.08, f);
            o.3 = true;
        }
        o
    }
    fn there(&self) -> f32 {
        match self.at {
            At::Comes => part(0.05, 0.40, self.u),
            At::Picks if self.end != "nice" => 1.0 - smooth(0.0, 0.25, self.u),
            At::Picks => 1.0 - smooth(0.2, 0.5, self.u),
            At::Bye => 0.0,
            _ => 1.0,
        }
    }
}

impl Act for Photo {
    fn name(&self) -> &'static str {
        "photo"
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
            self.pose = c.plain;
            self.old = Some(c.plain);
            self.half = (c.memory.grow.stage() == Stage::Lanky).then_some(0.0);
            self.phone = c.free(1.0) + c.free(-1.0) < 3.3;
        }
        self.still.set(false);
        let x = 1.32f32.min(c.free(1.0) - 0.22).max(0.30);
        let stop = self.both.step(c, vec2(x, 2.30), 2.7);
        self.dt = self.both.dt(c);
        if self.both.tired() {
            self.all = TIRED;
        }
        self.u += self.dt;
        self.t += self.dt;
        self.pressed += c.dt;
        self.flash += self.dt;
        self.flies += self.dt;
        self.near = 0.24f32.max(24.0 * c.area.scale / c.unit);
        self.small = 13.0 * c.area.scale.max(c.letters);
        if let Some(q) = c.hand.pointer.filter(|_| c.means != Means::Touch) {
            self.hand = vec2(q.x - c.spot.x, c.spot.y - q.y) / c.unit;
        }
        self.both.stays(c, if self.phone { [1.0; 2] } else { [1.75, 1.60] });
        // What was drawn last is the photograph.
        if let Some(print) = self.taken.borrow_mut().take() {
            if let Some(k) = self.cards.last_mut() {
                k.print = Some(Rc::new(print));
            }
        }
        let dt = self.dt;
        self.cards.iter_mut().for_each(|k| k.age += dt);
        if self.cards.last().is_some_and(|k| k.age >= 0.0 && k.age - dt < 0.0) {
            c.sound(Sound::Slide, 1.6, 0.5);
        }
        if let Some(h) = &mut self.held {
            h.1 += dt;
        }
        let mut over = false;
        match self.at {
            At::Comes => self.comes(c),
            At::Posed => self.poses(c),
            At::Snap(k) => self.snaps(c, k),
            At::Mine => self.itself(c),
            At::Laughs => self.laughs(c),
            At::Picks => self.picks(c),
            At::Bye => over = self.leaves(c),
        }
        // (The button has just been pressed: that is seen at once.)
        if let (At::Snap(k), true) = (self.at, self.u == 0.0) {
            *c.pose = Pose::default();
            self.snaps(c, k);
        }
        if let Some(up) = &mut self.half {
            glide(up, half::aims(matches!(self.at, At::Posed | At::Snap(half::TUFT)), self.cards.len() - usize::from(self.at == At::Snap(half::TUFT)), self.all), 0.10, self.dt);
        }
        glide(&mut self.chicks, if matches!(self.at, At::Mine) && self.u < TIMER + 0.4 { 1.0 } else { 0.0 }, 0.12, self.dt);
        if let Some(old) = &self.old {
            let k = smooth(0.0, 0.32, self.u);
            if k < 1.0 {
                *c.pose = old.mix(c.pose, k);
            } else {
                self.old = None;
            }
        }
        c.pose.life *= 0.3;
        self.pose = *c.pose;
        self.both.wear(c.pose);
        self.reach = [Reach::default(); 2];
        if let (Some((k, since)), At::Picks) = (self.held, self.at) {
            let (at, size, ..) = self.lies(k);
            let grip = smooth(0.12, 0.35, since);
            if self.end == "nice" && self.bare < 0.12 {
                // A wing over it, right across.
                self.reach[0] = Reach { to: at + vec3(-0.10, 0.04, 0.24), along: vec3(-0.9, 0.35, 0.10), out: vec3(0.1, 0.0, 1.0), round: 0.35, grip };
            } else {
                self.reach[0] = Reach { to: at + vec3(-0.02, -0.5 * TALL * size + 0.05, 0.04), along: vec3(0.35, 0.85, 0.35), out: vec3(0.6, -0.3, 0.7), round: 0.0, grip };
            }
        }
        if stop || over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.both.packs(dt) | (self.gone < 0.25)
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.both.wants(at)
            || matches!(self.at, At::Posed | At::Snap(_) | At::Comes) && at.distance(self.button()) < self.near
            || self.at == At::Picks && (self.held.is_some() && at.distance(self.spot()) < 0.55 || (at - self.line()).abs().cmplt(vec2(0.75, 0.17)).all() || !self.phone && at.x < -1.0)
    }
    fn hides(&self, at: Vec2, of: Option<Region>) -> bool {
        self.wants(at, of)
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn furnished(&self) -> bool {
        // (Only who takes a picture of it asks that: portrait.rs.)
        self.still.set(true);
        true
    }
    fn room(&self) -> Room {
        Room { left: 1.75, right: 2.30, up: if self.half.is_some() { 3.75 } else { 2.95 }, down: 0.48 }
    }
    fn crown(&self, p: &Pose) -> f32 {
        2.30 + p.at.y
    }
    fn pace(&self) -> f32 {
        60.0
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.22, self.gone);
        if left <= 0.0 {
            return;
        }
        if self.half.is_some() {
            half::legs(rig, &self.pose, cam);
        }
        let still = self.still.get();
        for k in 0..self.cards.len() {
            let (at, mut size, lean, held) = self.lies(k);
            if still && !held || self.cards[k].age <= 0.0 {
                continue;
            }
            let mut to = cam.place(vec2(cam.x + at.x * cam.unit, cam.y - at.y * cam.unit), cam.near + at.z);
            if held {
                // (Out of the strip, which hangs on the glass, over to where it stands.)
                to = to.lerp(at, self.held.map_or(1.0, |h| smooth(0.0, 0.32, h.1)));
            }
            if self.at == At::Bye {
                if held {
                    // It goes on its chest.
                    let f = smooth(0.0, 0.40, self.u);
                    to = to.lerp(Rig::place(&self.pose, look::JAW) + vec3(0.0, -0.40, 0.15), f);
                    size *= lerp(1.0, 0.35, f) * f32::from(u8::from(self.u < 0.40));
                } else {
                    size *= 1.0 - smooth(0.06 * k as f32, 0.25 + 0.06 * k as f32, self.u);
                }
            }
            if size * left > 0.02 {
                let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size * left), Quat::from_rotation_z(lean), to);
                print::card(rig, self.cards[k].print.as_deref(), &place, cam);
            }
        }
        if still {
            return;
        }
        for i in 0..2 {
            let k = self.chicks * left;
            if k > 0.03 {
                let s = [-1.0, 1.0][i];
                let home = vec3(-0.46 + 0.28 * s, 0.0, -0.80);
                let mut q = Chick { at: vec3(0.0, 0.0, -1.1).lerp(home, k), ..Chick::new(i) };
                if k < 0.97 {
                    q.yaw = s * (1.0 - k);
                    q = q.run(self.t, 2.4);
                }
                if self.at == At::Mine {
                    // Three, two, one; and they know how to stand for a photograph.
                    for at in [1.05, 1.45, 1.85] {
                        q.at.y += 0.24 * left * bump((self.u - at) / 0.30);
                        q.wing.iter_mut().for_each(|w| *w += 1.3 * left * bump((self.u - at) / 0.30));
                    }
                    let posed = left * smooth(TIMER - 0.25, TIMER - 0.10, self.u);
                    q.wing[usize::from(i == 0)] += 1.7 * posed;
                    q.head.z += 0.16 * s * posed;
                    q.beak = 0.4 * posed;
                }
                q.draw(rig, cam);
            }
        }
        // Right through the picture.
        let x = if self.flies < FREEZE { 0.05 + 0.25 * self.flies } else { 0.16 + 4.2 * (self.flies - FREEZE) };
        if x < 2.5 && left == 1.0 {
            let mut q = Chick { at: vec3(x, 1.02 + 0.03 * osc(self.flies, 6.0), 1.25), yaw: 0.95, roll: -0.35, pitch: 0.5, air: 1.0, wing: [1.35 + 0.4 * osc(self.flies, 9.0), 1.35 - 0.4 * osc(self.flies, 9.0)], beak: 0.9, wide: 1.0, stride: 0.6, ..Chick::new(1) };
            q.flap = vec2(-1.0, 0.2);
            q.draw(rig, cam);
        }
    }
    #[optimize(size)]
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.still.get() {
            return;
        }
        let u = cam.unit;
        let on = |p: Vec2| vec2(cam.x + p.x * u, cam.y - p.y * u);
        if let Some((mid, half, smears)) = self.take.take() {
            *self.taken.borrow_mut() = Some(Print::of(c, on(mid), half * u, if smears { 0.17 * u } else { 0.0 }, on(vec2(0.0, 0.95)).y));
        }
        let left = 1.0 - smooth(0.0, 0.22, self.gone);
        let there = self.there() * left;
        if there > 0.01 {
            // Four corners, white with a brown line around: they are seen on any wallpaper.
            let lit = smooth(0.16, 0.05, self.flash);
            let half = HALF + 0.05 + 0.30 * (1.0 - back_out(there)) + 0.02 * lit;
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let at = on(MID + Vec2::Y * self.half.unwrap_or(0.0) + half * vec2(sx, sy));
                let (r, long) = (0.022 * u * (1.0 + 0.8 * lit), 0.24 * u);
                let line = |q: Vec2| capsule(q, Vec2::ZERO, vec2(-sx * long, 0.0), r).min(capsule(q, Vec2::ZERO, vec2(0.0, sy * long), r));
                c.wash(at, 0.34 * u, |q| (SHADE, there * 0.55 * (1.0 - (line(q) / (0.035 * u)).clamp(0.0, 1.0)).powi(2)));
                if lit > 0.0 {
                    c.wash(at, 0.34 * u, |q| (0xFFF6C8, 0.8 * lit * (1.0 - (line(q) / (0.10 * u)).clamp(0.0, 1.0))));
                }
                c.shape(at, 0.34 * u, ink(0xFFFFFF, there), line);
            }
            // The button. Nobody touches it: it goes down a little by itself, look.
            let hint = if self.at == At::Posed { bump((self.idle % 3.0 - 2.5) / 0.4) } else { 0.0 };
            let down = hold(self.pressed, 0.22, 0.02, 0.12).max(0.6 * hint);
            let mid = on(self.button());
            let r = (if self.phone { 0.21 } else { 0.17 }) * u * back_out(there);
            hud::catches(c, mid, Vec2::splat(self.near * u), hud::round);
            c.wash(mid + Vec2::Y * 0.03 * u, r * 1.6, |q| (SHADE, 0.35 * there * (1.0 - (q.length() - r).max(0.0) / (0.4 * r)).clamp(0.0, 1.0)));
            c.shape(mid, r + 2.0, ink(0x8A5A30, there), |q| circle(q, r));
            c.shape(mid, r + 2.0, ink(0xFFFFFF, there), |q| circle(q, r - 0.018 * u));
            let red = r * lerp(0.74, 0.60, down);
            c.wash(mid, r, |q| {
                let shine = 1.0 - ((q - vec2(-0.3, -0.35) * red).length() / (0.45 * red)).clamp(0.0, 1.0);
                (text::tint(0xE5483C, 0.45 * shine - 0.18 * down), there * (0.5 - circle(q, red)).clamp(0.0, 1.0))
            });
        }
        if let (At::Picks, Some((_, since))) = (self.at, self.held) {
            let a = smooth(0.6, 0.9, since) * if self.end == "nice" { smooth(0.1, 0.4, self.bare) } else { 1.0 } * left;
            if a > 0.0 && self.copied.is_none() {
                let mid = on(self.line());
                hud::catches(c, mid, vec2(0.70, 0.10) * u, |_| 1.0);
                text::write_rimmed(c, mid, self.small, ink(0x6B4426, a), ink(0xFFFBF0, a), "点一下，复制");
            }
        }
        self.both.front(c, cam);
    }
}
const _: () = assert!(WIDE < TALL);

#[cfg(test)]
mod tests {
    use super::super::scene::Scene;
    use super::*;

    /// Four times the button, then a press on the one it holds up: what is copied is the duck with that photograph, and nothing else.
    #[test]
    fn people_can_copy_the_one_it_keeps() {
        let mut s = Scene::new(Box::new(Photo::new("best")));
        s.go(1.5);
        for _ in 0..3 {
            s.down(vec2(1.1, 0.02));
            s.go(0.1);
            s.up(vec2(1.1, 0.02));
            s.go(1.6);
        }
        s.go(5.5);
        s.p.asks.clear();
        s.down(vec2(0.9, 1.3));
        s.go(0.1);
        s.up(vec2(0.9, 1.3));
        assert!(s.p.asks.contains(&Ask::Copy), "{:?}", s.p.asks);
        let c = s.p.portrait(1.0);
        if let Ok(f) = std::env::var("PHOTO_PPM") {
            let rgb: Vec<u8> = c.px.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
            std::fs::write(f, [format!("P6 {} {} 255\n", c.w, c.h).as_bytes(), &rgb].concat()).unwrap();
        }
        // (No button: that is the only thing here that is so red, and no frame.)
        assert!(c.w > 400 && !c.px.iter().any(|p| p[3] == 255 && *p == [0xE5, 0x48, 0x3C, 255]));
        s.go(12.0);
        assert_eq!(s.p.memory.deeds[super::super::find("photo").unwrap()].times, 1);
    }
}

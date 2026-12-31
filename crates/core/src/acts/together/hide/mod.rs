//! Hide and seek. Wherever it hides, all of it is there to be seen, and it is so sure of itself that it shakes with laughter: it has its
//! wings before its eyes, so nobody sees it; it is an icon among icons, so nobody sees it. And when it is people's turn to hide, it looks
//! for their pointer everywhere but where that is: on its own belly.
//!
//! Here is what goes on between the two of them. How it ends is in ends.rs, what there is to hide in in things.rs, the icon in icon.rs,
//! and what it does before and after, and when nobody looks, in aside.rs. All of it goes by its own clock (`Hide::u`). Nobody has to be
//! quick, and nobody can lose: what is not found gives itself away, and when it cannot find them it says that it has won.
use super::{makes_room, Both, Deed, NONE};
use crate::acts::keys::{osc, wig, wings};
use crate::acts::{Act, Ctx, Flow, Reach, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::grow::Stage;
use crate::mien::{self, Mien};
use crate::pace::{QUICK, USUAL};
use crate::pet::Means;
use crate::pose::Pose;
use crate::props::chick::Chick;
use crate::props::crate_box::Peep;
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{self, bump, glide, hold, lerp};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

mod aside;
mod ends;
mod icon;
mod small;
mod things;
use icon::{Icon, Tip};
use things::{blind, giggles, hush, spot, visor, Hand, Things, HEM};

pub const DEED: Deed = Deed {
    name: "hide",
    menu: "捉迷藏",
    far: |p| if p.times > 0 { format!("（藏过{}回）", p.far) } else { "（它说没人找得到）".into() },
    feels: ["藏得很好，别问在哪", "不在家，你没看见"],
    says: &[
        ("hide.nudge", &["我在哪？", "近一点看看。", "找到了就点一下。", "指着我试试。"]),
        ("hide.face", &["你看不见我。", "这里没有鸭。", "闭着眼，就是藏好了。", "我没在这儿。"]),
        ("hide.foot", &["不算，脚没藏好。", "重来，我没准备好。", "你找到的是影子。", "刚才那个不是我。"]),
        ("hide.count", &["一，二，九十九。", "一，二，跳过，一百。", "数完了。中间省了。", "一，三，五，来了。"]),
        ("hide.seek", &["你藏得真好，在哪？", "不在左边。那在哪？", "脚底下也没有。", "我快找到了，真的。"]),
        ("hide.cross", &["找到了！……是块木头。", "就是你。……不对。", "抓到一个不动的。", "这个不说话，不算。"]),
        ("hide.box", &["怕你找不着，帮了一下。", "空箱子，已经满了。", "箱子自己走的。", "里面没有鸭，有点挤。"]),
        ("hide.chicks", &["那两位，我不认识。", "他们先来的。", "这是空箱子，真的。", "这箱子，借出去了。"]),
        ("hide.early", &["我在这儿呢。", "太会藏了，我都急。", "算了，我自己出来。", "藏得太好，没意思。"]),
        ("hide.screen", &["找到了！……是屏幕。", "这里有块玻璃。", "脸凉凉的。", "你在玻璃那边。"]),
        ("hide.solo", &["找到我了，我真厉害。", "我和我，打平。", "自己找自己，最快。", "第一名，也是我。"]),
        ("hide.already", &["我已经藏好了。", "找吧，我不动。", "藏完了，就这儿。", "看不见吧？"]),
        ("hide.first", &["我先数。你藏。", "我当找的那个。", "你藏，我闭眼。", "我数到二就来。"]),
        ("hide.no", &["不玩。……我藏了。", "找不着可别急。", "我只藏一次。", "脚不想藏。"]),
        ("hide.next", &["昨天我笑得太早了。", "昨天藏得好，我都忘了。", "昨天的地方，还热着。", "我今天哪儿都没藏。"]),
        // (While it is small: small.rs. The second one when nobody comes.)
        ("hide.small", &["壳里没有鸭。", "蛋壳自己会走。", "路过的壳，别看。", "风吹的。……没有风？"]),
        ("hide.shell", &["还没找到？", "提示：不在壳里。", "壳里很黑，我不怕。", "喂，壳要走远了。"]),
        ("hide.behind", &["借鼠标挡一下。", "这个箭头，够大了。", "它细了点，没关系。", "有它挡着，放心了。"]),
    ],
    ends: &["box", "early", "screen"],
    rare: &["chicks"],
    low: 0.29,
    balks: &[
        ("hide.already", || Box::new(aside::Balks::new(aside::Way::Already))),
        ("hide.first", || Box::new(aside::Balks::new(aside::Way::First))),
        ("hide.spot", || Box::new(aside::Balks::new(aside::Way::Spot))),
    ],
    seen: aside::seen,
    mark: Some((1200.0, || Box::<Tip>::default())),
    next: Some(|| Box::new(aside::Behind::default())),
    alone: Some(|| Box::new(icon::Still::new(true))),
    along: Some(|| Box::new(icon::Still::new(false))),
    new: |with| Box::new(Hide::new(with)),
    ..NONE
};

/// What may happen half way through (`Both::pick`): it does not own up to having been found; its laugh leaks out of it; it peeps while it
/// counts; it goes for a walk in a crate.
const SLIPS: [&str; 4] = ["foot", "leak", "peek", "walk"];
/// So long it can hide before it gives itself away; and people who have been found out about that once, or are tired of it, wait less.
const LONG: f32 = 9.0;
const SHORT: f32 = 6.0;

// What acting is full of: as in util.rs, but there is one copy of each. Whoever opens the page waits until all of it is there; for the same
// reason most of this is built for size. (A picture costs what is drawn on it, and not what is thought about it.)
#[inline(never)]
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    util::smooth(a, b, x)
}
#[inline(never)]
fn part(a: f32, b: f32, x: f32) -> f32 {
    util::part(a, b, x)
}
/// It makes this face, `k` of the way, and looks there: right and up, -1 to 1.
#[inline(never)]
fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}

/// The cross, on the side where the flower pot is.
const CROSS: Vec2 = Vec2::new(1.30, 1.95);
/// So far all of this reaches on that side, and on the other one.
const REACHES: [f32; 2] = [1.70, 1.08];
/// So much of the screen the crate needs on either side of its middle, when it is turned a little; and the pot, with the crate beside it
/// that has run into it: so near to the duck it can stand at least, and at most.
const ROOM: f32 = 1.05;
const POT: f32 = 0.36;
const NEXT: [f32; 2] = [0.85, 1.35];
/// So close to the edge of the screen it goes on tiptoe.
const NEAREST: f32 = 1.02;
/// So far its laugh pushes it along when it leaks out.
const PUSHED: f32 = 0.30;
/// So far off is what is "near it" (duck units): 120 pixels at the usual size; and so far off it still notices somebody when it seeks.
const NEAR: f32 = 1.2;
const NOTICES: f32 = 2.4;
/// It seeks for so long at most.
const SEEKS: f32 = 10.4;
/// Seconds without a move of theirs, and it thinks that nobody looks: then the crate goes on.
const STOPS: f32 = 1.0;
/// So long everybody gets to see the icon, however fast they click; and so long it waits for a second click when it has had one.
const LEAST: f32 = 1.3;
const WAITS: f32 = 2.4;

/// What it is at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// It turns round and round: where is a good place? And hush.
    Looks,
    /// Its wings are before its eyes, and it stands where it has always stood.
    Face,
    /// It is found, and jumps for joy.
    Found,
    /// It was not found at all: its feet were not ready.
    Foot,
    /// Nobody has found it, and it cannot hold its laugh any longer.
    Bursts,
    /// It goes for a walk in a crate.
    Crated,
    /// It is an icon.
    Icon,
    /// Now it is their turn: it turns its back, and counts.
    Yours,
    Seek,
    /// There is somebody, not far away: it goes there on tiptoe and pecks at them.
    Tiptoe,
    /// Nobody is there but a small wooden cross.
    Wood,
    Wins,
    /// Nobody has come: it finds itself.
    Solo,
    End(&'static str),
}

pub struct Hide {
    both: Both,
    at: At,
    /// Seconds since that has begun, and since the step before.
    u: f32,
    dt: f32,
    /// How it stood when that began, and how fast it glides over from there.
    old: Option<(Pose, [Reach; 2])>,
    glides: f32,
    begun: bool,
    over: bool,

    /// On which side the pot and the cross are (1: the right of the picture), and where the pot stands.
    side: f32,
    stands: f32,
    /// So far it hops aside at first, where there is no room for all of it; and so much of that it has done.
    aside: f32,
    /// So far it can stray in its crate on the side where the flower pot is not, before that leaves the screen.
    room: f32,
    went: f32,
    /// So far beside its place it is.
    x: f32,

    hand: Hand,
    things: Things,
    icon: Icon,
    chicks: Vec<Chick>,
    reach: [Reach; 2],

    /// Which one of `SLIPS` it is this time; it has come already.
    slip: &'static str,
    slipped: bool,
    /// It has been found so often, and has hidden so often.
    found: u32,
    hides: u32,
    /// It was the icon that has been found, or has burst out laughing.
    small: bool,
    /// People have tapped it once: on glass that means that they stop there. The icon has been pressed once, and so many seconds ago.
    tapped: bool,
    asked: f32,
    /// They have let go of it since they have found it.
    freed: bool,
    /// It holds back so much of a laugh.
    shakes: f32,
    /// Seconds since one of its wings came down, because somebody has stopped on it; and which one that was.
    peeks: f32,
    which: usize,
    /// Nobody is near: 1.
    lonely: f32,
    /// Seconds since its laugh has begun to leak; and which way that pushes it.
    leaks: f32,
    push: f32,
    /// It seeks: seconds that they have been on it, not on it but near, and nowhere; since they gave it a start, and which way it
    /// looks after that.
    on: f32,
    near: f32,
    gone: f32,
    start: f32,
    flip: f32,
    /// It goes there, and has come so far; and seconds since it has pecked at them.
    goal: Vec2,
    way: f32,
    pecks: f32,
    /// The steps it has taken in the crate. It takes none while somebody stirs.
    walks: f32,
    /// There is glass before its face: how much one sees of that. And how large it can be there.
    glass: f32,
    large: f32,
    /// Where it breathes at it, and how much one sees of that.
    breath: (Vec2, f32),
    cut: bool,
}

/// Sideways in so many steps, with its feet on the ground as in life: one of them stands, and the other one goes. `s`: how far it is, 0
/// to 1; `way`: so far it goes in all (duck units). Gives how far it has come. (It has to be turned already.)
#[optimize(size)]
fn strides(p: &mut Pose, s: f32, n: usize, way: f32) -> f32 {
    let (n, s) = (n.max(1) as f32, s.clamp(0.0, 1.0) * (n.max(1) as f32 + 1.0));
    let body = part(0.5, n + 0.5, s);
    let plant = |k: i32| ((k + 1) as f32 / n).clamp(0.0, 1.0);
    let (now, along) = (s.floor() as i32, s.fract());
    let first = usize::from(way < 0.0);
    for (i, f) in p.foot.iter_mut().enumerate() {
        let own = ((i + first) % 2) as i32;
        let k = now - (now - own).rem_euclid(2);
        let (at, up) = if k == now { (lerp(plant(k - 2), plant(k), smooth(0.05, 0.95, along)), 0.10 * bump(along)) } else { (plant(k), 0.0) };
        let far = (at - body) * way / p.size.max(0.1);
        f.at += Rig::just(vec3(far * p.yaw.cos(), up, far * p.yaw.sin()));
        f.pitch += 2.2 * up;
    }
    p.roll += 0.05 * (s * PI).sin() * way.signum();
    p.at.y += 0.02 * (s * PI).sin().abs();
    way * body
}

impl Hide {
    #[optimize(size)]
    pub fn new(with: &str) -> Self {
        Hide {
            both: Both::new("hide", with),
            at: At::Looks,
            u: 0.0,
            dt: 0.0,
            old: None,
            glides: 0.1,
            begun: false,
            over: false,
            side: 1.0,
            stands: 1.35,
            aside: 0.0,
            room: 0.0,
            went: 0.0,
            x: 0.0,
            hand: Hand::default(),
            things: Things::default(),
            icon: Icon::default(),
            chicks: Vec::new(),
            reach: Default::default(),
            slip: "",
            slipped: false,
            found: 0,
            hides: 0,
            small: false,
            tapped: false,
            asked: 0.0,
            freed: true,
            shakes: 0.0,
            peeks: 9.0,
            which: 0,
            lonely: 1.0,
            leaks: 9.0,
            push: 1.0,
            on: 0.0,
            near: 0.0,
            gone: 0.0,
            start: 9.0,
            flip: 1.0,
            goal: Vec2::ZERO,
            way: 0.0,
            pecks: 0.0,
            walks: 0.0,
            glass: 0.0,
            large: 1.0,
            breath: (Vec2::ZERO, 0.0),
            cut: false,
        }
    }
    /// The one step in which that moment of its clock comes.
    #[inline(never)]
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    /// From here on it is at that, and glides over within so many seconds.
    #[inline(never)]
    #[optimize(size)]
    fn go(&mut self, at: At, glides: f32, pose: &Pose) {
        (self.at, self.u, self.glides) = (at, 0.0, glides);
        self.old = Some((*pose, self.reach));
        (self.peeks, self.leaks, self.tapped) = (9.0, 9.0, false);
        if matches!(at, At::Face | At::Icon | At::Crated) {
            self.hides += 1;
            self.hand.forgets();
        }
    }
    #[optimize(size)]
    fn begin(&mut self, c: &mut Ctx) {
        self.side = c.side(REACHES[0], REACHES[1]);
        self.settles(c);
        self.flip = -self.side;
        // Whoever is tired plays it straight.
        self.slip = if self.both.tired() { "" } else { SLIPS[self.both.pick(c, "hide.slip", &SLIPS)] };
        self.which = usize::from(self.side > 0.0);
        self.icon.step = Some(self.both.past(c)).filter(|p| p.times > 0).map(|p| p.step);
        // To look at one half of it only: "hide,icon", "hide,yours".
        if let Some(k) = self.both.asked(&["icon", "yours"]) {
            self.hand.came = true;
            // (By then it has hopped to where there is room.)
            (c.walk.x, self.went) = (c.walk.x + self.aside, 1.0);
            self.go([At::Icon, At::Yours][k], 0.10, c.pose);
        }
    }
    /// Where there is no room for all of it, it takes a hop to where there is; on a telephone it stands in the middle. (Afterwards it walks
    /// home, as after everything.) And the pot has its place on that side.
    #[inline(never)]
    fn settles(&mut self, c: &Ctx) {
        let s = self.side;
        self.aside = makes_room(c, self.reaches());
        self.stands = (c.free(s) - s * self.aside - POT).clamp(NEXT[0], NEXT[1]) * s;
        self.went = 0.0;
    }
    /// So much it needs on its right and on its left.
    fn reaches(&self) -> [f32; 2] {
        if self.side > 0.0 { REACHES } else { [REACHES[1], REACHES[0]] }
    }
    /// So long it hides at most.
    fn lasts(&self) -> f32 {
        if self.both.tired() || self.slipped && self.slip == "foot" { SHORT } else { LONG }
    }
    /// Which way they are from there: right and up, 1 at most.
    fn towards(&self, from: Vec2) -> Vec2 {
        self.hand.at.map_or(Vec2::ZERO, |p| ((p - from) * 0.9).clamp_length_max(1.0))
    }

    /// Where is a good place? Left, right. Then: hush.
    #[optimize(size)]
    #[inline(never)]
    fn looks(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u * if self.both.past(c).times >= 2 { 1.3 } else { 1.0 }, self.side);
        let was = t - self.dt * t / self.u.max(1e-3);
        let hops = [(0.14, 0.40), (0.56, 0.86), (0.98, 1.20)].map(|(a, b)| part(a, b, t));
        let turned = smooth(0.0, 1.0, hops[0]) - 2.0 * smooth(0.0, 1.0, hops[1]) + smooth(0.0, 1.0, hops[2]);
        let hushes = hold(t - 1.10, 0.62, 0.12, 0.10);
        {
            let p = &mut *c.pose;
            // It has had an idea.
            let idea = hold(t, 0.24, 0.05, 0.12);
            p.squash += 0.08 * idea;
            p.tuft.y -= 0.35 * idea;
            p.yaw = 0.85 * s * turned;
            p.at.y += 0.13 * bump(hops[0]) + 0.17 * bump(hops[1]) + 0.09 * bump(hops[2]);
            for lands in [0.40, 0.86, 1.20] {
                p.squash -= 0.09 * bump(part(lands - 0.03, lands + 0.13, t));
            }
            let far = turned.abs().min(1.0);
            mien::CURIOUS.looking(0.95 * s * turned.clamp(-1.0, 1.0), 0.25 * far).put(p);
            p.head += vec3(0.10 * far, 0.30 * s * turned, -0.06 * s * turned);
            wings(p, 0.35 * far, 0.10);
            face(p, &mien::SMUG, 0.0, 0.05, smooth(1.02, 1.14, t));
            p.head.x += 0.05 * hushes;
            p.lean.x -= 0.05 * hushes;
            p.beak = p.beak.max(0.16 * hushes);
            p.face.purse = p.face.purse.max(0.9 * hushes);
        }
        self.reach = hush(c, hushes, s);
        // Close to the edge of the screen it is these hops that take it away from there.
        let way = 0.4 * smooth(0.0, 1.0, hops[0]) + 0.6 * smooth(0.0, 1.0, hops[1]);
        c.walk.x += self.aside * (way - self.went);
        self.went = way;
        let passes = |at: f32| t >= at && was < at;
        c.score(was, t, &[(0.38, Sound::Step, 1.25, 0.5), (0.84, Sound::Step, 1.1, 0.5), (1.18, Sound::Step, 1.3, 0.4), (1.22, Sound::Whisper, 1.15, 0.6)]);
        if passes(1.24) || passes(1.40) {
            c.fx.pop(Bit::Breath, vec2(-0.96 * s, 1.08), c.rng);
        }
        if t > 1.70 {
            self.go(At::Face, 0.10, c.pose);
            self.hand.came = false;
        }
    }

    /// It sees nothing, so there is nothing to be seen.
    #[optimize(size)]
    #[inline(never)]
    fn faces(&mut self, c: &mut Ctx) {
        let (t, dt, last) = (self.u, self.dt, self.lasts());
        let touch = c.means == Means::Touch;
        if self.now(0.55) {
            self.both.say(c, "face");
            c.sound(Sound::Muffled, 1.15, 0.35);
        }
        let mut found = self.hand.hit && t > 0.25;
        // On glass there is no resting: whoever taps it for the first time has stopped there.
        if found && touch && !self.tapped {
            (self.tapped, self.peeks, found) = (true, 0.0, false);
            c.sound(Sound::Squeak, 1.3, 0.4);
        }
        let near = self.hand.near(self.x, 1.0, NEAR);
        glide(&mut self.shakes, if t > 0.4 { near } else { 0.0 }, 0.10, dt);
        glide(&mut self.lonely, (near < 0.15) as u8 as f32, 0.10, dt);
        self.peeks += dt;
        self.leaks += dt;
        // Somebody has stopped on it. Who? And then both of them stand there and do not move.
        if self.hand.on(self.x, 1.0) && self.hand.still > 0.6 && t > 1.0 && self.peeks > 3.6 && self.leaks > 2.2 {
            self.peeks = 0.0;
            self.which = usize::from(self.hand.at.is_some_and(|p| p.x < self.x));
        }
        if self.peeks <= dt && self.peeks > 0.0 {
            c.sound(Sound::Surprise, 1.25, 0.35);
        }
        if self.peeks >= 0.40 && self.peeks - dt < 0.40 {
            c.fx.pop(Bit::Sweat, vec2(self.x + 0.62 * [1.0, -1.0][1 - self.which], 1.55), c.rng);
        }
        // Too much of a laugh for one duck.
        if self.slip == "leak" && !self.slipped && self.peeks > 1.6 && (self.shakes > 0.5 && t > 1.7 || t > 3.3) {
            (self.slipped, self.leaks) = (true, 0.0);
            // Away from where the pot is going to stand; but if it would leave the screen there, to that side.
            self.push = if c.free(-self.side) > NEAREST + PUSHED { -self.side } else { self.side };
            c.sound(Sound::Stretch, 1.2, 0.5);
        }
        let caught = hold(self.peeks, 1.40, 0.08, 0.16);
        // And if nobody comes at all it has to know whether they are still looking for it; its tail tells them where it is.
        let asks = (hold(t - 2.5, 0.85, 0.14, 0.16) + hold(t - 4.9, 0.95, 0.14, 0.16)) * self.lonely * (1.0 - caught);
        if (self.now(2.5) || self.now(4.9)) && self.lonely > 0.6 {
            c.sound(Sound::Flap, 1.3, 0.3);
        }
        if self.now(6.6) && !self.hand.came && self.both.past(c).times < 2 && !self.both.tired() {
            self.both.recite(c, "nudge");
        }
        // It has been standing here for far too long.
        let out = smooth(last - 1.35, last - 1.0, t);
        let (sits, slides) = self.leaked(c);
        let s = self.side;
        {
            let p = &mut *c.pose;
            let k = smooth(0.0, 0.22, t);
            covers(p, k);
            p.tail.x += 1.0 * osc(t, 3.4) * (hold(t, 0.85, 0.05, 0.25) + 0.8 * asks + out).min(1.0);
            p.yaw -= 1.25 * s * out + 0.20 * s * asks;
            p.hips.x += 0.05 * osc(t, 3.4) * out;
            giggles(p, t, (0.12 + 0.88 * self.shakes.max(out)) * k * (1.0 - caught) * (1.0 - sits));
            let low = caught.max(0.9 * asks);
            let open = self.which;
            // One eye of it, as large as it gets.
            p.face.eye[open] = p.face.eye[open].mix(mien::STARTLED.face.eye[open], low);
            for (i, e) in p.face.eye.iter_mut().enumerate() {
                e.size -= 0.55 * smooth(0.6, 0.9, k) * if i == open { 1.0 - low } else { 1.0 };
            }
            p.face.pupil = lerp(p.face.pupil, 0.62, caught);
            p.squash += 0.05 * caught;
            p.at.x += self.x;
            if self.slipped && self.slip == "foot" {
                tucks(p, 1.0);
            }
            // It holds its breath, and whatever it feels like: nothing else moves its face from behind its wings.
            p.life = lerp(p.life, 0.2, k);
        }
        let look = self.towards(vec2(self.x, 1.35)) * caught;
        c.pose.face.look = [look.x + 0.5 * s * asks, look.y];
        self.sits(c.pose, sits);
        let mut low = [0.0; 2];
        low[self.which] = caught.max(0.9 * asks);
        self.reach = blind(c, smooth(0.0, 0.24, t), low);
        self.x += slides;
        // (Only here: it leaps from the way it stands in this picture, on its side and with its wings before its eyes.)
        if found {
            self.finds(c, false);
        } else if t > last {
            self.small = false;
            self.go(At::Bursts, 0.08, c.pose);
        }
    }
    /// How much of it sits there because its laugh has leaked out, and how far that pushes it in this step.
    #[optimize(size)]
    #[inline(never)]
    fn leaked(&mut self, c: &mut Ctx) -> (f32, f32) {
        let (q, was) = (self.leaks, self.leaks - self.dt);
        if q > 2.6 {
            return (0.0, 0.0);
        }
        // Its cheeks fill; then out it comes on both sides, on one of them more, and pushes it along.
        let full = smooth(0.0, 0.40, q) * smooth(1.85, 0.55, q);
        let blows = hold(q - 0.50, 1.35, 0.08, 0.25);
        {
            let p = &mut *c.pose;
            p.cheek = p.cheek.map(|k| k.max(1.7 * full));
            p.squash += 0.07 * full;
        }
        for i in 0..9 {
            let at = 0.52 + 0.14 * i as f32;
            if q >= at && was < at {
                c.fx.pop(Bit::Breath, vec2(self.x + if i % 3 == 2 { 0.98 } else { -0.98 } * self.push, 1.02), c.rng);
                c.soft.kick(Node::CheekL, vec3(0.5, 0.0, 0.0));
                c.soft.kick(Node::CheekR, vec3(-0.5, 0.0, 0.0));
            }
        }
        c.score(was, q, &[(0.50, Sound::Burst, 0.72, 0.5), (0.86, Sound::Puff, 0.8, 0.5), (1.2, Sound::Puff, 0.7, 0.4), (1.5, Sound::Squeak, 1.4, 0.3)]);
        let sits = hold(q - 0.40, 1.75, 0.10, 0.22);
        c.pose.roll += 0.02 * osc(q, 15.0) * blows;
        let far = |q: f32| PUSHED * self.push * smooth(0.55, 1.80, q);
        (sits, far(q) - far(was))
    }
    /// Down on its behind, its feet before it.
    #[optimize(size)]
    #[inline(never)]
    fn sits(&self, p: &mut Pose, k: f32) {
        p.hips.y -= 0.10 * k;
        p.squash -= 0.05 * k;
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at += vec3(0.05 * m, 0.03, 0.34) * k;
            f.pitch += 0.95 * k;
            f.yaw += 0.25 * k;
        }
    }

    /// Somebody has put a finger on it. That is what it has been waiting for.
    #[optimize(size)]
    #[inline(never)]
    fn finds(&mut self, c: &mut Ctx, small: bool) {
        (self.small, self.gone, self.freed) = (small, 0.0, false);
        self.found += 1;
        // Every time is worth something at once, whatever comes in between.
        self.both.earn(c, (3 * self.found).min(6) as f32);
        c.bubble.hush();
        self.go(At::Found, if small { 0.10 } else { 0.07 }, c.pose);
        c.sound(if small { Sound::Quack } else { Sound::Ga }, if small { 1.0 } else { 1.1 }, 0.9);
        c.soft.bounce(-1.4);
        if small {
            self.things.puffs(vec2(self.x, 0.62), 0.95);
            c.sound(Sound::Pop, 0.8, 0.6);
        }
    }
    #[optimize(size)]
    #[inline(never)]
    fn jumps(&mut self, c: &mut Ctx) {
        // (As long as they hold it, it waits for them to let go: then up it shoots. If they press it again on its way it is only soft.)
        self.freed |= !self.hand.held();
        if !self.freed && self.u > 0.06 && self.gone < 0.9 {
            self.gone += self.dt;
            self.u = 0.06;
        }
        let t = self.u;
        let (up, land) = (part(0.06, 0.46, t), 0.46);
        if self.now(0.10) {
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Star, vec2(self.x + 0.55 * m, 1.75), c.rng);
            }
        }
        if self.now(land) {
            c.soft.bounce(-1.2);
            c.sound(Sound::DuangBelly, 1.15, 0.45);
        }
        let p = &mut *c.pose;
        mien::HAPPY.put(p);
        let k = hold(t, 0.98, 0.07, 0.24);
        p.size = lerp(1.0, 1.08, k);
        p.at = vec2(self.x, 0.30 * bump(up));
        p.squash += 0.10 * bump(up) - 0.12 * bump(part(land - 0.02, land + 0.18, t)) - 0.10 * smooth(0.06, 0.0, t);
        p.head.x += 0.14 * k;
        wings(p, 1.55 * k + 0.30 * osc(t, 5.0) * k, 0.20 * k);
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at.x += 0.08 * m * bump(up);
            f.pitch -= 0.5 * bump(up);
        }
        self.reach = Default::default();
        if t > 0.98 {
            self.after(c);
        }
    }
    /// Out it comes, and all of its laugh with it.
    #[optimize(size)]
    #[inline(never)]
    fn bursts(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.now(0.02) {
            c.sound(Sound::Burst, 1.05, 0.8);
            c.soft.bounce(1.3);
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Breath, vec2(self.x + 0.98 * m, 1.15), c.rng);
            }
        }
        if self.now(0.50) {
            c.sound(Sound::Chuckle, 1.15, 0.6);
        }
        let p = &mut *c.pose;
        let k = hold(t, 1.25, 0.05, 0.22);
        mien::laughing(t).on(p, k);
        p.at.x = self.x;
        p.at.y += 0.05 * osc(t, 3.0).abs() * k;
        p.squash += 0.055 * osc(t, 6.0) * k;
        p.head.x += 0.18 * k;
        p.lean.x += 0.07 * k;
        wings(p, (0.75 + 0.22 * osc(t, 6.0)) * k, 0.15 * k);
        p.tail.x += 0.8 * osc(t, 4.0) * k;
        self.reach = Default::default();
        if t > 1.20 {
            self.after(c);
        }
    }
    /// That one is over, however it has ended: what is next?
    #[optimize(size)]
    #[inline(never)]
    fn after(&mut self, c: &mut Ctx) {
        let pose = *c.pose;
        self.gone = 0.0;
        if self.small {
            self.go(At::Yours, 0.16, &pose);
        } else if self.slip == "foot" && !self.slipped && self.found > 0 {
            self.slipped = true;
            self.go(At::Foot, 0.12, &pose);
        } else if self.both.tired() || !self.hand.came {
            self.closes(c);
        } else if self.slip == "walk" && !self.slipped {
            self.slipped = true;
            self.walks = 0.0;
            self.go(At::Crated, 0.12, &pose);
        } else {
            self.go(At::Icon, 0.06, &pose);
        }
    }

    /// Found? It? No. It was its feet, and they had not been ready. It puts them away, and all of it begins once more.
    #[optimize(size)]
    #[inline(never)]
    fn denies(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.now(0.34) {
            self.both.say(c, "foot");
            c.sound(Sound::Ga, 0.85, 0.5);
        }
        if self.now(0.36) || self.now(0.66) {
            c.sound(Sound::Shake, 1.3, 0.25);
        }
        if self.now(1.42) || self.now(1.78) {
            c.sound(Sound::Step, 1.5, 0.5);
        }
        let p = &mut *c.pose;
        p.at.x = self.x;
        // No, no, no.
        face(p, &mien::HUFFY, 0.0, 0.0, hold(t, 1.20, 0.10, 0.14));
        p.head.y += 0.42 * wig(t, 2.8, 0.24, 1.10);
        wings(p, 0.35 * hold(t, 1.2, 0.1, 0.2), 0.0);
        // Down there: that is where it went wrong.
        let down = hold(t - 1.10, 1.10, 0.14, 0.16);
        face(p, &mien::CURIOUS, 0.0, -1.0, down);
        p.head.x -= 0.42 * down;
        p.lean.x -= 0.10 * down;
        let steps = [part(1.30, 1.46, t), part(1.66, 1.82, t)];
        for (i, k) in steps.into_iter().enumerate() {
            tuck(p, i, smooth(0.0, 1.0, k));
            p.at.y += 0.045 * bump(steps[i]);
            p.roll += 0.06 * [-1.0, 1.0][i] * bump(steps[i]);
        }
        face(p, &mien::SMUG, 0.0, 0.0, smooth(2.14, 2.26, t));
        self.reach = Default::default();
        if t > 2.45 {
            self.go(At::Face, 0.12, c.pose);
        }
    }

    /// Which way it goes in its crate, 1 is towards the side of the flower pot: where there is enough room for that. (On a telephone
    /// there is none on the other side.) It is found out when a scene with a crate begins, and stays like that.
    fn strays(&mut self, c: &Ctx) -> f32 {
        if self.now(1e-4) {
            self.room = (c.free(-self.side) - ROOM).clamp(0.0, 0.36);
        }
        if self.room < 0.26 { 1.0 } else { -1.0 }
    }
    /// In the crate it takes a walk, right before their eyes; as long as nobody stirs. Whoever does sees a crate that stands there.
    #[optimize(size)]
    #[inline(never)]
    fn strolls(&mut self, c: &mut Ctx) {
        const STEP: f32 = 0.52;
        let (t, dt, s) = (self.u, self.dt, self.side);
        if self.now(1e-4) {
            // As far as it is wide, to where there is more room; and then back again: it has not been going anywhere.
            let [own, other] = [s, -s].map(|s| (c.free(s) - ROOM).clamp(0.26, 0.96));
            self.way = if own > other { own } else { -other } * s;
        }
        let (way, n) = (self.way, if self.way.abs() > 0.5 { 2 } else { 1 });
        let out = n as f32;
        self.both.huff.still = true;
        self.falls(c, 0.02, t);
        let on = t > 1.30;
        let freezes = on && self.hand.near(self.x, 1.0, NEAR) > 0.35 && self.hand.still < STOPS;
        glide(&mut self.shakes, freezes as u8 as f32, 0.05, dt);
        // One leg stays in the air if that is where it was.
        let before = self.walks;
        self.walks += if on && !freezes { dt / STEP } else { 0.0 };
        if freezes && self.shakes < 0.5 {
            c.soft.bounce(0.3);
        }
        for k in 0..2 * n {
            let down = k as f32 + if k < n { 0.8 } else { 1.0 };
            if self.walks >= down && before < down {
                c.sound(Sound::Step, 1.1 + 0.1 * (k % 2) as f32, 0.5);
                c.fx.pop(Bit::Puff, vec2(self.x, 0.05), c.rng);
            }
        }
        let (one, two) = (part(0.0, out, self.walks), part(out + 0.2, 2.0 * out + 0.2, self.walks));
        let still = self.shakes;
        {
            let p = &mut *c.pose;
            p.yaw = way.signum() * 0.42 * (hold(self.walks, out, 0.3, 0.3) - hold(self.walks - out - 0.1, out, 0.3, 0.3)) * if on { 1.0 } else { 0.0 };
            let x = if two > 0.0 { way + strides(p, two, n, -way) } else if on { strides(p, one, n, way) } else { 0.0 };
            self.x = x;
            p.at.x = x;
            p.life = 0.0;
        }
        if t > 0.02 + things::DOWN {
            self.wears(c.pose);
        }
        // It looks out: straight ahead while it goes, and at them out of the corner of its eye when it stands.
        let look = self.towards(vec2(self.x, 0.9)).x;
        let blinks = hold((t * 0.45).fract() - 0.8, 0.12, 0.04, 0.04);
        self.things.crate_.peep = Peep { there: smooth(0.72, 0.92, t), open: (1.0 - blinks) * lerp(1.0, 0.45, still), look: vec2(lerp(0.7 * way.signum() * (1.0 - 2.0 * smooth(out, out + 0.2, self.walks)), look, still), 0.0) };
        self.reach = Default::default();
        if self.hand.hit && t > 0.6 {
            // Somebody knocks at it. All right.
            c.sound(Sound::Bonk, 1.2, 0.5);
            self.found += 1;
            self.uncrates(c);
        } else if self.walks >= 2.0 * out + 0.45 || t > 7.0 {
            self.uncrates(c);
        }
    }
    /// A cloud, and it is an icon instead.
    fn uncrates(&mut self, c: &mut Ctx) {
        self.go(At::Icon, 0.06, c.pose);
        self.x = 0.0;
    }
    /// The crate comes down over it, `t` seconds after it has begun to do so; and what is heard of that. `at`: when that was.
    #[optimize(size)]
    fn falls(&mut self, c: &mut Ctx, at: f32, t: f32) {
        let down = things::DOWN;
        if self.now(at) {
            c.sound(Sound::Pop, 0.8, 0.6);
        }
        if self.now(at + down) {
            c.sound(Sound::Thud, 0.9, 0.7);
            c.sound(Sound::Rustle, 0.8, 0.3);
            c.soft.bounce(-1.5);
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Puff, vec2(self.x + 0.85 * m, 0.08), c.rng);
            }
        }
        self.things.falls(c.pose, t - at);
    }
    /// The crate goes where the duck goes that is in it.
    fn wears(&mut self, p: &Pose) {
        let b = &mut self.things.crate_;
        if b.worn {
            b.at = vec3(p.at.x, p.at.y + HEM, 0.0);
            (b.yaw, b.roll) = (p.yaw, p.roll);
        }
    }

    /// Small, on its behind, both its soles to us, and a name under it: an icon like all the others. It only has to blink now and then.
    #[optimize(size)]
    #[inline(never)]
    fn icons(&mut self, c: &mut Ctx) {
        let (t, dt, last) = (self.u, self.dt, LONG);
        if self.now(0.02) {
            self.things.puffs(vec2(c.pose.at.x, 0.62), 0.95);
            c.sound(Sound::Puff, 1.2, 0.6);
            c.sound(Sound::Squeak, 1.5, 0.3);
        }
        // What it had on is gone when nobody can see through the cloud.
        if t > things::THICK {
            self.things.crate_.size = 0.0;
            self.things.crate_.worn = false;
        }
        self.x *= 1.0 - smooth(0.0, 0.12, t);
        self.icon.step(c, dt, t, None, &self.hand, 2.0);
        if self.icon.told(dt) {
            c.sound(Sound::Pop, 1.5, 0.35);
        }
        let near = self.hand.near(0.0, icon::SMALL, 0.8);
        glide(&mut self.shakes, if t > 0.5 { near } else { 0.0 }, 0.12, dt);
        let bursts = smooth(last - 1.5, last - 0.2, t);
        if self.hand.hit && t > 0.15 {
            let first = !std::mem::replace(&mut self.tapped, true);
            if first {
                self.asked = 0.0;
            } else if t > LEAST {
                self.asked = self.asked.max(WAITS);
            }
            c.sound(if first { Sound::Ga } else { Sound::Squeak }, 1.6, 0.4);
            c.fx.pop(if first { Bit::Sweat } else { Bit::Puff }, vec2(0.36 * -self.side, 0.55), c.rng);
        }
        // Pressed for the first time it says once more what it is not, and holds its breath for that; pressed again, or when it has had
        // enough of it, it gives in.
        let (mut denies, mut gives) = (0.0, false);
        if self.tapped {
            let was = self.asked;
            self.asked += dt;
            gives = self.asked >= WAITS;
            denies = smooth(0.0, 0.05, self.asked) * smooth(WAITS + 0.06, WAITS, self.asked);
            // (On glass that was the tap that brings up the hint, after what it has to say.)
            if c.means == Means::Touch && self.asked > 0.5 && !gives {
                self.hand.rests();
            }
            if gives && was < WAITS {
                c.sound(Sound::Sigh, 1.5, 0.4);
            }
        }
        self.icon.calls(if gives { 4 } else if self.tapped { 3 } else { (t / 3.0) as usize }, dt);
        let p = &mut *c.pose;
        p.at.x = self.x;
        // It holds its breath, and that is a lot of work.
        p.squash += 0.022 * osc(t, 3.2) * self.shakes.max(bursts) + 0.03 * osc(t, 9.0) * bursts.max(0.6 * denies);
        mien::TICKLED.on(p, denies);
        p.beak = lerp(p.beak, 0.0, denies);
        p.cheek = p.cheek.map(|k| k.max(1.2 * bursts).max(1.35 * denies));
        p.flush = 0.5 * bursts.max(denies);
        p.head.y += 0.50 * denies * osc(self.asked, 2.6) * smooth(1.2, 0.8, self.asked);
        if gives {
            face(p, &mien::SPEECHLESS, 0.0, 0.0, 1.0);
        }
        self.reach = Default::default();
        if gives && self.asked > WAITS + 0.38 {
            self.finds(c, true);
        } else if t > last && !self.tapped {
            self.small = true;
            self.things.puffs(vec2(0.0, 0.62), 0.95);
            c.sound(Sound::Pop, 0.8, 0.5);
            self.go(At::Bursts, 0.10, c.pose);
        }
    }

    /// Now you. It points at them, turns its back, and counts; what it counts is its own affair.
    #[optimize(size)]
    #[inline(never)]
    fn yours(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        const TURNS: [(f32, f32); 2] = [(0.76, 1.10), (2.78, 3.14)];
        let turns = TURNS.map(|(a, b)| part(a, b, t));
        let back = smooth(0.0, 1.0, turns[0]) + smooth(0.0, 1.0, turns[1]);
        if self.now(0.10) {
            c.sound(Sound::Ga, 1.2, 0.6);
        }
        if self.now(1.14) {
            self.both.recite(c, "count");
        }
        // While it counts it has to know what they are at. Whoever moves makes it look away again, and count much louder.
        let peeks = if self.slip == "peek" { hold(t - 1.66, 0.95, 0.12, 0.10) } else { 0.0 };
        if self.slip == "peek" && (1.8..2.5).contains(&t) && self.hand.still < 0.06 && self.pecks == 0.0 {
            self.pecks = t;
            c.sound(Sound::Muffled, 1.3, 0.4);
        }
        let sees = if self.pecks > 0.0 { smooth(self.pecks, self.pecks + 0.09, t) } else { 0.0 };
        let harder = 1.0 + 1.2 * sees;
        let beats: [f32; 5] = [1.15, 1.45, 1.75, 2.05, 2.35];
        for (i, at) in beats.into_iter().enumerate() {
            if self.now(at) {
                c.sound(Sound::Tick, 0.95 + 0.06 * i as f32, (0.35 * harder).min(0.8));
            }
        }
        if self.now(TURNS[0].1) || self.now(TURNS[1].1) {
            c.sound(Sound::Step, 1.2, 0.5);
        }
        // One wing goes to them, as far as it can: you. And then both of them go before its eyes.
        let (points, shuts) = (hold(t - 0.03, 0.50, 0.09, 0.10), hold(t - 0.50, 0.64, 0.12, 0.08));
        let m = self.hand.at.map_or(s, |p| if p.x.abs() < 0.3 { s } else { p.x.signum() });
        let there = self.hand.at.map_or(vec2(0.8, 0.5), |p| vec2(((p.x * m) - 0.6).max(0.5), p.y - 0.9)).normalize_or(Vec2::X);
        {
            let p = &mut *c.pose;
            face(p, &mien::HAPPY, 0.8 * m * there.x, 0.8 * there.y, points);
            p.head += vec3(0.08, 0.16 * m, -0.10 * m) * points;
            p.roll -= 0.05 * m * points;
            covers(p, shuts);
            p.face.eye.iter_mut().for_each(|e| e.size -= 0.55 * smooth(0.6, 0.9, shuts));
            p.life *= 1.0 - 0.8 * shuts;
            p.at.y += 0.13 * (bump(turns[0]) + bump(turns[1]));
            p.squash -= 0.08 * (bump(part(TURNS[0].1 - 0.02, TURNS[0].1 + 0.14, t)) + bump(part(TURNS[1].1 - 0.02, TURNS[1].1 + 0.14, t)));
            p.yaw = s * (PI * back + -1.15 * peeks * (1.0 - 0.75 * sees));
            // Its wings are before its eyes, or as good as that.
            let counts = hold(t - 1.0, 1.85, 0.14, 0.14);
            mien::ASLEEP.on(p, counts);
            wings(p, 0.95 * counts * (1.0 - peeks), 0.85 * counts);
            for at in beats {
                let nod = bump(part(at - 0.10, at + 0.16, t));
                p.head.x -= 0.15 * harder * nod;
                p.tuft.y += 0.45 * harder * nod;
                p.squash -= 0.02 * harder * nod;
            }
            let looks = peeks * (1.0 - sees);
            face(p, &mien::CURIOUS, -0.9 * s, 0.05, looks);
            p.head.y -= 0.40 * s * looks;
            p.tail.x += 0.5 * osc(t, 2.4) * counts;
        }
        self.reach = blind(c, shuts, [0.0; 2]);
        if points > 0.0 && shuts <= 0.0 {
            let way = vec3(there.x * m, there.y, 0.45).normalize();
            self.reach[usize::from(m < 0.0)] = Reach { to: spot(c, vec3(0.63 * m, 0.80, 0.10)) + way * 0.72, along: way, out: Vec3::Z, round: 0.0, grip: points };
        }
        if t > 3.24 {
            self.pecks = 0.0;
            (self.on, self.near, self.gone, self.start) = (0.0, 0.0, 0.0, 9.0);
            c.pose.yaw = 0.0;
            self.go(At::Seek, 0.12, c.pose);
        }
    }

    /// It seeks them. They may be anywhere: left, right, under its foot, behind it. Something itches where they are.
    #[optimize(size)]
    #[inline(never)]
    fn seeks(&mut self, c: &mut Ctx) {
        let (t, dt) = (self.u, self.dt);
        let on = self.hand.near(0.0, 1.0, 0.45) > 0.5;
        let away = self.hand.at.map_or(9.0, |p| p.distance(vec2(0.0, 0.9)));
        if on {
            self.on += dt;
            (self.near, self.gone) = (0.0, 0.0);
        } else if away < NOTICES {
            self.near += if self.hand.still > 0.15 { dt } else { 0.0 };
            self.gone = 0.0;
        } else {
            self.near = 0.0;
            self.gone += dt;
        }
        // Something has moved! There. Or there.
        self.start += dt;
        if on && t > 0.7 && (self.hand.still < dt * 1.5 || self.hand.hit) && self.start > 1.25 {
            (self.start, self.flip) = (0.0, -self.flip);
            c.sound(Sound::Surprise, 1.2, 0.35);
            c.soft.bounce(0.8);
        }
        if self.now(3.7) && self.on > 1.0 {
            self.both.say(c, "seek");
        }
        const ROUND: f32 = 6.9;
        // (When there is nobody on it, it looks to both sides, and that is all.)
        let q = (self.on.max(0.0) + (t - self.on).clamp(0.0, 2.2)) % ROUND;
        let was = q - dt;
        let f = self.flip;
        let far = [hold(q - 0.10, 1.05, 0.16, 0.14), hold(q - 1.15, 1.05, 0.16, 0.14)];
        let under = hold(q - 2.25, 1.30, 0.18, 0.16);
        let round = smooth(3.72, 5.12, q);
        let itches = hold(q - 5.30, 1.45, 0.16, 0.16);
        c.score(was, q, &[(2.30, Sound::Step, 1.3, 0.4), (3.50, Sound::Step, 1.1, 0.4), (3.95, Sound::Step, 1.2, 0.3), (4.3, Sound::Step, 1.3, 0.3), (4.65, Sound::Step, 1.2, 0.3), (5.0, Sound::Step, 1.3, 0.3), (5.5, Sound::Rustle, 1.4, 0.3), (5.9, Sound::Rustle, 1.5, 0.3), (6.3, Sound::Rustle, 1.4, 0.3)]);
        let start = hold(self.start, 0.50, 0.04, 0.18);
        {
            let p = &mut *c.pose;
            let side = f * (far[0] - far[1]);
            face(p, &mien::KEEN, 1.0 * side, 0.10, smooth(0.0, 0.15, t));
            p.yaw = 0.55 * side + 0.50 * under + TAU * round * f;
            p.head.y += 0.36 * side;
            p.head.x += 0.05 * (far[0] + far[1]);
            p.lean.x -= 0.05 * (far[0] + far[1]);
            p.squash += 0.03 * (far[0] + far[1]);
            // Not under this foot either.
            face(p, &mien::CURIOUS, -0.6, -0.8, under);
            p.head += vec3(-0.50, -0.50, 0.10) * under;
            p.roll -= 0.06 * under;
            p.lean.x -= 0.10 * under;
            p.foot[0].at += vec3(0.0, 0.16, 0.16) * under;
            p.foot[0].pitch += 0.4 * under;
            // Once round itself, in small steps.
            let turning = bump(part(3.72, 5.12, q)).min(1.0);
            let step = (part(3.72, 5.12, q) * 4.0 * PI).sin();
            p.at.y += 0.05 * step.abs() * turning;
            p.roll += 0.05 * step * turning;
            face(p, &mien::CURIOUS, 0.8 * f, 0.0, turning);
            // Something tickles it there. It does not think anything of that.
            mien::BLISS.on(p, itches);
            p.head.z += 0.12 * itches * self.hand.at.map_or(1.0, |a| -a.x.signum());
            p.squash += 0.018 * osc(q, 7.0) * itches;
            // And the start they give it.
            face(p, &mien::STARTLED, 0.9 * f, 0.2, start);
            p.squash += 0.08 * start;
            p.at.y += 0.07 * bump(part(0.0, 0.2, self.start));
            p.head.y += 0.30 * f * start;
            wings(p, 0.8 * start, 0.0);
            p.life *= 0.6;
        }
        // (The wing that is on our side.)
        self.reach = visor(c, (far[0].max(far[1])) * (1.0 - start), if far[0] > far[1] { -f } else { f });
        if itches > 0.0 {
            self.scratches(c, q, itches * (1.0 - start));
        }
        if self.near > 0.40 && t > 0.9 {
            self.goal = self.hand.at.unwrap_or(vec2(1.4 * self.side, 1.0));
            (self.way, self.pecks) = (0.0, 0.0);
            self.go(At::Tiptoe, 0.14, c.pose);
        } else if self.gone > 2.6 {
            self.go(At::Wood, 0.16, c.pose);
        } else if t > SEEKS {
            self.go(At::Wins, 0.14, c.pose);
        }
    }
    /// A wing goes to just where they are.
    #[optimize(size)]
    #[inline(never)]
    fn scratches(&mut self, c: &Ctx, q: f32, k: f32) {
        let Some(p) = self.hand.at else { return };
        let Some(d) = c.skin.dot(p) else { return };
        let at = c.skin.stands(&d);
        let i = usize::from(p.x < 0.0);
        let m = [1.0, -1.0][i];
        let to = vec3(at.x + 0.05 * osc(q, 6.0), at.y.min(1.36) + 0.035 * osc(q + 0.05, 6.0), at.z + 0.05);
        self.reach[i] = Reach { to, along: vec3(-0.75 * m, 0.55, 0.1), out: Vec3::Z, round: 0.15, grip: k };
    }

    /// There! On tiptoe, so that they do not hear it.
    #[optimize(size)]
    #[inline(never)]
    fn tiptoes(&mut self, c: &mut Ctx) {
        const FROM: f32 = 0.42;
        let (t, dt) = (self.u, self.dt);
        // (Where they were last, when they have gone.)
        if let Some(p) = self.hand.at.filter(|p| p.length() < 4.0 && self.pecks == 0.0) {
            self.goal = p;
        }
        let d = if self.goal.x < 0.0 { -1.0 } else { 1.0 };
        let left = (self.goal.x * d - 0.86).min(c.free(d) - NEAREST).min(2.0 - self.way);
        if self.now(0.03) {
            c.sound(Sound::Whisper, 1.3, 0.5);
        }
        let goes = t > FROM && left > 0.03 && self.pecks == 0.0;
        if goes {
            let by = (1.15 * dt).min(left);
            c.walk.x += d * by;
            self.way += by;
            self.goal.x -= d * by;
            if (self.way / 0.24).floor() > ((self.way - by) / 0.24).floor() {
                c.sound(Sound::Step, 1.6, 0.25);
            }
        } else if t > FROM + 0.2 && self.pecks == 0.0 {
            self.pecks = 1e-3;
        }
        let q = self.pecks;
        if q > 0.0 {
            self.pecks += dt;
            if q < 0.24 && self.pecks >= 0.24 {
                c.sound(Sound::Nibble, 1.1, 0.7);
                c.soft.kick(Node::Head, vec3(0.6 * d, -0.4, 0.0));
                for _ in 0..2 {
                    c.fx.pop(Bit::Star, self.goal, c.rng);
                }
            }
        }
        let high = self.goal.y.clamp(0.1, 2.1);
        let p = &mut *c.pose;
        let step = (self.way / 0.24 * PI).sin();
        let walks = if goes { 1.0 } else { 0.0 };
        self.walks += (walks - self.walks) * (1.0 - (-dt * 14.0).exp());
        let k = smooth(0.0, 0.14, t);
        // Its neck is long, its belly is in, and only its tips touch the ground.
        face(p, &mien::KEEN, 0.9 * d, (high - 1.3).clamp(-0.8, 0.8), k);
        p.yaw = 0.80 * d * k;
        p.squash += 0.07 * k;
        p.at.y += (0.03 + 0.05 * step.abs() * self.walks) * k;
        p.roll += 0.07 * step * self.walks;
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at += Rig::just(vec3(0.0, 0.10 * (step * m).max(0.0) * self.walks, 0.0));
            f.pitch -= 0.35 * k;
        }
        wings(p, 0.45 * k, -0.30 * k);
        // One peck, and it has got them.
        let (winds, pecks) = (hold(q, 0.20, 0.10, 0.06), hold(q - 0.18, 0.30, 0.05, 0.14));
        let low = ((1.45 - high) * 0.55).clamp(-0.35, 0.62);
        p.lean.x += 0.10 * winds - (0.12 + 0.35 * low.max(0.0)) * pecks;
        p.hips += vec3(-0.05 * winds, 0.0, 0.10 * pecks);
        p.head.x += 0.18 * winds - low * pecks;
        p.crane += vec3(0.0, 0.06 * pecks * (high - 1.2).clamp(0.0, 1.0), 0.10 * pecks - 0.05 * winds);
        p.at.y += 0.22 * (high - 1.75).max(0.0) * pecks;
        p.beak = lerp(p.beak, 0.75, hold(q - 0.10, 0.14, 0.05, 0.04)).max(0.0);
        // It has them. It knew all the time.
        let proud = smooth(0.52, 0.66, q);
        face(p, &mien::SMUG, 0.0, 0.05, proud);
        p.yaw = lerp(p.yaw, 0.35 * d, proud);
        p.squash += 0.03 * proud;
        p.tail.x += 0.8 * osc(q, 3.5) * proud;
        self.reach = Default::default();
        if q > 1.15 || t > 4.2 {
            self.pecks = 0.0;
            self.go(At::Wins, 0.12, c.pose);
        }
    }

    /// Nobody anywhere. But there is somebody made of wood, and that one keeps very still.
    #[optimize(size)]
    #[inline(never)]
    fn woods(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        let hops = [part(0.62, 0.86, t), part(0.94, 1.18, t)];
        if self.now(0.30) {
            c.sound(Sound::Surprise, 1.1, 0.5);
        }
        if self.now(0.86) || self.now(1.18) {
            c.sound(Sound::Step, 1.2, 0.5);
            c.soft.bounce(-0.6);
        }
        if self.now(1.30) {
            self.both.say(c, "cross");
            c.sound(Sound::Quack, 1.1, 0.7);
        }
        if self.now(1.34) {
            c.fx.pop(Bit::Star, vec2(CROSS.x * s, CROSS.y + 0.1), c.rng);
        }
        let points = hold(t - 1.18, 1.10, 0.10, 0.16);
        {
            let p = &mut *c.pose;
            let k = smooth(0.10, 0.26, t);
            mien::KEEN.looking(0.0, 0.0).put(p);
            face(p, &mien::STARTLED, 0.95 * s, 0.75, k);
            face(p, &mien::HAPPY, 0.95 * s, 0.75, smooth(0.52, 0.66, t));
            p.yaw = 0.62 * s * k * smooth(2.62, 2.42, t);
            p.head += vec3(0.26, 0.18 * s, 0.05 * s) * k * smooth(2.62, 2.42, t);
            p.at.y += 0.17 * bump(hops[0]) + 0.24 * bump(hops[1]);
            p.squash -= 0.07 * (bump(part(0.84, 0.96, t)) + bump(part(1.16, 1.30, t))) - 0.05 * points;
            // It does not say a word. It does not move. It is a cross.
            let sees = smooth(2.10, 2.24, t);
            face(p, &mien::SPEECHLESS, 0.9 * s, 0.6, sees);
            face(p, &mien::SPEECHLESS, 0.0, 0.0, smooth(2.50, 2.62, t));
            p.face.look = [0.9 * s * smooth(2.62, 2.50, t), 0.6 * smooth(2.62, 2.50, t)];
            p.life = 0.3;
        }
        let i = usize::from(s < 0.0);
        self.reach = Default::default();
        let to = vec3(0.98 * s, 1.60, 0.35);
        self.reach[i] = Reach { to, along: vec3(0.75 * s, 0.7, 0.0), out: vec3(0.0, 0.3, 1.0), round: 0.0, grip: points };
        if t > 3.35 {
            self.go(At::Wins, 0.14, c.pose);
        }
    }

    /// It has won. That was clear from the beginning.
    #[optimize(size)]
    #[inline(never)]
    fn wins(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.now(0.08) {
            c.sound(Sound::Proud, 1.05, 0.7);
        }
        if self.now(0.42) {
            c.soft.bounce(-1.0);
        }
        if self.now(0.12) {
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Star, vec2(0.6 * m, 1.8), c.rng);
            }
        }
        // (What it has said is over by the time it may be somewhere else.)
        if self.now(0.72) {
            c.bubble.hush();
        }
        let p = &mut *c.pose;
        let k = hold(t, 1.05, 0.08, 0.18);
        mien::HAPPY.put(p);
        p.at.y += 0.20 * bump(part(0.06, 0.42, t));
        p.squash -= 0.09 * bump(part(0.40, 0.58, t));
        p.head.x += 0.22 * k;
        p.lean.x += 0.05 * k;
        wings(p, (1.35 + 0.18 * osc(t, 4.0)) * k, 0.10);
        self.reach = Default::default();
        if t > 0.95 {
            self.closes(c);
        }
    }
    /// All that hiding is over: it is worth something, more if they have found it. And how does it end?
    #[optimize(size)]
    #[inline(never)]
    fn closes(&mut self, c: &mut Ctx) {
        self.both.earn(c, 9.0 + (3 * self.found).min(6) as f32);
        self.both.done(c, self.hides);
        // (It may have gone somewhere else by now, and the screen may have been turned.)
        let lacks = |s: f32| (REACHES[0] - c.free(s)).max(0.0) + (REACHES[1] - c.free(-s)).max(0.0);
        if lacks(self.side) > lacks(-self.side) + 0.02 {
            self.side = -self.side;
        }
        self.settles(c);
        let named = self.both.asked(DEED.ends).or(self.both.asked(DEED.rare)).is_some();
        let at = if !self.hand.came && !named {
            self.both.closes = true;
            At::Solo
        } else {
            At::End(self.both.ending(c))
        };
        self.go(at, 0.12, c.pose);
    }
    /// It is over: what stays behind is the hint that comes up when they rest on it.
    fn leaves(&mut self, c: &mut Ctx) {
        self.both.mark(c);
        self.over = true;
    }
    /// Half of the picture that it needs. What goes further than that has it drawn once more, and it stays that large until all of this is
    /// over: so there has to be room before the crate hangs above its head, and when that has come down there need not be any.
    #[optimize(size)]
    fn space(&self) -> Room {
        let (mut wide, mut down) = ([1.75f32; 2], 0.45);
        // (The clouds in which the two chicks are gone, and all of their things.)
        let clouds = self.at == At::End("chicks") && self.u > 7.4;
        if clouds {
            (wide, down) = ([1.95; 2], 0.65);
        } else if self.at == At::End("screen") {
            wide = [2.0; 2];
        }
        if clouds || self.things.pot.size > 0.0 {
            // The pot, and what flies up beside it.
            let i = usize::from(self.side < 0.0);
            wide[i] = wide[i].max(self.stands.abs() + 0.80);
        }
        Room { left: wide[1], right: wide[0], up: self.sky(), down }
    }
}

/// What its face does behind its wings: it shuts its eyes and pulls in its neck, and it is very pleased.
fn covers(p: &mut Pose, k: f32) {
    mien::BLISS.on(p, k);
    p.cheek = p.cheek.map(|q| q.max(0.6 * k));
    p.squash -= 0.06 * k;
    p.head.x -= 0.30 * k;
    p.crane += vec3(0.0, -0.08, -0.08) * k;
}
/// One foot goes in under its belly, where nobody finds it.
fn tuck(p: &mut Pose, i: usize, k: f32) {
    let m = [1.0, -1.0][i];
    p.foot[i].at += vec3(-0.15 * m, 0.0, -0.10) * k;
    p.foot[i].yaw -= 0.35 * k;
}
fn tucks(p: &mut Pose, k: f32) {
    tuck(p, 0, k);
    tuck(p, 1, k);
}

impl Act for Hide {
    fn name(&self) -> &'static str {
        "hide"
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
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.begun && c.memory.grow.stage() == Stage::Fluff {
            return Flow::Then(Box::new(small::Small::new(&self.both.with)));
        }
        // To be found is what a press means here; only when that is over it is a poke like any other.
        let plays = !matches!(self.at, At::End(_) | At::Solo);
        self.hand.step(c, plays);
        if self.at == At::Icon {
            self.hand.hit |= c.touches.iter().any(|t| matches!(t, Touch::Down(p) if !self.both.wants(*p)));
        }
        for t in c.touches {
            if let Touch::Down(p) = t {
                if self.things.pot.holds(*p) && !self.both.wants(*p) {
                    self.things.pot.rocks.v += if p.x > self.things.pot.x { 3.4 } else { -3.4 };
                    c.fx.pop(Bit::Puff, *p, c.rng);
                    c.sound(Sound::Bonk, 1.5, 0.3);
                }
            }
        }
        // While they are the ones who hide there is one more who does not move: the cross.
        // (And when it leaps out of the pot it needs that place for its face.)
        let near = match self.at {
            At::Seek | At::Tiptoe | At::Wood => f32::INFINITY,
            At::End("early") if ends::leaps(self.u) => 0.0,
            _ => 2.5,
        };
        let room = (c.free(self.side) - 0.25).max(1.0);
        let stop = self.both.step(c, vec2(CROSS.x.min(room) * self.side, CROSS.y), near);
        if !std::mem::replace(&mut self.begun, true) {
            self.begin(c);
        }
        self.dt = self.both.dt(c);
        self.u += self.dt;
        c.pose.curious = 0.0;
        self.both.huff.still = false;
        let at = self.at;
        match at {
            // (On its way, or the pot sees to it: ends.rs.)
            At::Looks | At::Solo | At::End(_) => {}
            // It has gone to them, and may stand closer to the edge.
            At::Tiptoe | At::Wood | At::Wins => self.both.stays(c, [NEAREST; 2]),
            _ => self.both.stays(c, self.reaches()),
        }
        match at {
            At::Looks => self.looks(c),
            At::Face => self.faces(c),
            At::Found => self.jumps(c),
            At::Foot => self.denies(c),
            At::Bursts => self.bursts(c),
            At::Crated => self.strolls(c),
            At::Icon => self.icons(c),
            At::Yours => self.yours(c),
            At::Seek => self.seeks(c),
            At::Tiptoe => self.tiptoes(c),
            At::Wood => self.woods(c),
            At::Wins => self.wins(c),
            At::Solo | At::End(_) if self.hops(c) => {}
            At::Solo => self.solo(c),
            At::End(how) => self.ends(c, how),
        }
        self.things.step(self.dt);
        if let Some((pose, reach)) = &self.old {
            let k = smooth(0.0, self.glides, self.u);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
                self.reach = things::mix(reach, &self.reach, k);
            } else {
                self.old = None;
            }
        }
        self.both.wear(c.pose);
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        let (cross, shows) = (self.both.packs(dt), self.things.pack(dt) | self.icon.pack(dt) | (self.glass > 0.0));
        // (The two whom nobody has asked are gone in a cloud, like everything that is gone at once.)
        if !std::mem::replace(&mut self.cut, true) && !self.chicks.is_empty() {
            self.things.puffs(vec2(self.things.crate_.at.x, 0.50), 1.10);
        }
        if self.things.left() < 0.6 {
            self.chicks.clear();
        }
        cross || shows && self.things.left() > 0.0
    }
    fn comes(&self, from: &mut Pose) {
        self.things.comes(from);
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        if self.both.wants(at) {
            return true;
        }
        // An icon is a small thing: a little beside it is on it.
        let icon = self.at == At::Icon && self.u > 0.35 && on.is_none() && icon::holds(at, self.icon.px());
        icon || on.is_none() && self.things.pot.holds(at)
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn room(&self) -> Room {
        self.space()
    }
    fn crown(&self, p: &Pose) -> f32 {
        // (Pressed against the glass it is larger than by itself, and what it says there stands above that.)
        let size = if self.glass > 0.0 { p.size.max(self.large) } else { p.size };
        let own = 0.15 + 1.90 * size + p.at.y;
        if self.things.crate_.worn { own.max(1.80) } else { own }
    }
    fn voice(&self) -> f32 {
        if self.things.planted { self.things.pot.x } else { 0.0 }
    }
    fn casts(&self) -> bool {
        !self.things.planted && !self.things.crate_.worn
    }
    fn pace(&self) -> f32 {
        let quick = self.u < 0.6 || self.things.moves() || matches!(self.at, At::Looks | At::Found | At::Bursts | At::Wins | At::Tiptoe) || self.start < 0.5;
        if quick { QUICK } else { USUAL }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.props(rig, cam);
        // (Every crate comes after one of these.)
        if matches!(self.at, At::Found | At::Bursts | At::Yours) && self.u > 0.6 {
            self.things.warms(cam);
        }
        if self.at == At::Icon {
            self.icon.props(rig, cam);
        }
        for k in &self.chicks {
            k.draw(rig, cam);
        }
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        self.things.behind(c, cam);
    }
    #[optimize(size)]
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.at == At::Icon {
            self.icon.front(c, cam);
        }
        if self.at == At::Icon && !self.cut {
            icon::pad(c, cam, self.icon.px());
        }
        self.both.front(c, cam);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.things.air(c, cam);
        self.gleams(c, cam);
    }
}

//! Tug of war. The rope is in its beak, the ring is in people's hand. It leans back, digs in its heels and takes a breath every two
//! seconds: that is the moment to pull. It cannot lose: before that it sits down on the rope, and two whom it does not know help it. And
//! it cannot win either, for whoever wants to say so has to open his beak.
use super::nudge::{Nudge, Wait};
use super::{says, Both, Deed, NONE};
use crate::acts::keys::{osc, wings};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::grow::Stage;
use crate::mien::{self, Mien};
use crate::pace::QUICK;
use crate::pose::{Pose, LIMP};
use crate::props::chick::{Chick, Eyes};
use crate::rig::{Cam, Hook, Region, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{bump, glide, lerp, part, smooth};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

mod balks;
mod cord;
mod small;
use balks::{Balk, How};
use cord::{Champion, Cord, LONG, RING};

pub const DEED: Deed = Deed {
    name: "tug",
    menu: "拔河",
    far: |p| if p.times > 0 { format!("（它说赢了{}回）", p.far) } else { "（它说没输过）".into() },
    feels: ["咬着绳子，说不清", "唔唔，唔"],
    says: &[
        ("tug.ready", &["你拉那头，我让你。", "拔河。输了别哭。", "这头归我，咬住了。", "来，我只用一张嘴。"]),
        ("tug.nudge", &["拉那个环。", "环是给你的。", "抓住环，往外拉。", "你那头，没人。"]),
        ("tug.grunt", &["唔！唔唔！", "唔唔唔——", "唔。没使劲。", "哼唔！"]),
        ("tug.fall", &["这是战术后退。", "我自己想坐的。", "你松手，算你输。", "地板先动的手。"]),
        ("tug.sit", &["我在赢，方向不太对。", "我坐会儿，不算输。", "这叫重心低。", "绳子是我的椅子。"]),
        ("tug.chicks", &["唔唔！不认识他们。", "唔。路过的。", "唔唔。他们自己来的。", "唔！这叫公平。"]),
        ("tug.win", &WIN),
        ("tug.won", &WON),
        ("tug.alone", &["唔。嘴对脚，决赛。", "唔唔。脚快输了。", "唔。自己拔，公平。", "唔！两边都是我。"]),
        ("tug.champ", &["第一名：我。第二：也是我。", "奖是我发的，很公平。", "谢谢大家，主要谢我。", "赢了。过程不重要。"]),
        ("tug.noodle", &["这面条有点硬。", "没煮熟，还带个环。", "吸溜——嗯，麻绳味。", "一根，够吃一年。"]),
        ("tug.award", &["先发奖，再比赛。", "第一是我，比完了。", "奖牌先戴，省时间。", "不用比，我都赢了。"]),
        ("tug.no", &["不拔。……绳子我先拿着。", "不拔，嘴很忙。", "怕你输，算了。", "我今天不想赢。"]),
        ("tug.small", &["我在擦地。", "地上有灰，顺便。", "别停，那边还有灰。", "你拉绳子，我拉风。"]),
        ("tug.next", &["昨天那场，我又赢了一遍。", "嘴还是酸的，赢酸的。", "昨天是绳子先松的。", "第一名今天也在。"]),
    ],
    ends: &["row", "won"],
    balks: &[
        ("tug.noodle", || Box::new(Balk::new(How::Noodle))),
        ("tug.award", || Box::new(Balk::new(How::Award))),
    ],
    mark: Some((1200.0, || Box::<Champion>::default())),
    low: 0.36,
    new: |with| Box::new(Tug::new(with)),
    ..NONE
};
/// What it says when it has won, and what is left to say once its beak is open: line by line.
const WIN: [&str; 4] = ["我赢——", "第一名就是——", "我绝不松嘴——", "看好了——"];
const WON: [&str; 4] = ["……了。", "……躺着的这位。", "……松了。", "……这是故意的。"];

const CROSS: Vec2 = vec2(1.15, 1.95);
/// So far all of this reaches on the side of the ring, and behind it; and once there are three of them.
const REACHES: [f32; 2] = [1.75, 0.95];
const THREE: [f32; 2] = [1.45, 1.70];
/// It takes a breath every so often, and so long that is.
const EVERY: f32 = 2.2;
const BREATH: f32 = 0.55;
/// It slides so far at most.
const SLIDES: f32 = 0.55;
/// So far they get before it sits down, and so long it goes on at most.
const SITS: f32 = 0.74;
const MOST: f32 = 26.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// It has the rope, and shakes the ring at them.
    Takes,
    Pulls,
    /// They have let go: it sits, or rolls over so many times.
    Falls(u32),
    /// On the rope.
    Sits,
    /// All together now.
    Heaves,
    /// Nobody has come: its own foot is on the other side.
    Alone,
    Wins,
    Champ,
}

pub struct Tug {
    both: Both,
    at: At,
    u: f32,
    dt: f32,
    t: f32,
    old: Option<Pose>,
    begun: bool,
    /// Where the ring is: 1 on the right of the picture.
    side: f32,
    cord: Cord,
    /// The hand: where it is, and how far beside the middle of the ring; since when.
    hand: Option<(Vec2, Vec2)>,
    since: f32,
    from: Vec2,
    /// A click is a tug, too: seconds that are left of it.
    tap: f32,
    /// How hard they pull, 0 to 1; how far they have got, and since when there is something to pull at.
    force: f32,
    ahead: f32,
    round: f32,
    grunts: u32,
    x: f32,
    dust: f32,
    creak: f32,
    wait: Wait,
    sat: bool,
    /// It has asked for a hand; and nobody has come (then it does not talk that much).
    nudged: bool,
    solo: bool,
    end: &'static str,
    line: usize,
    chicks: Vec<Chick>,
    came: f32,
    packs: f32,
}

fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}
/// Leans that far away from the ring, its feet where they are.
fn back(p: &mut Pose, side: f32, a: f32) {
    p.lean.x += a * p.yaw.abs().sin();
    p.lean.z += side * a * p.yaw.cos();
}
/// Rolled over sideways that far, it lies on the ground and not in it.
fn rolls(p: &mut Pose, a: f32) {
    p.pivot = 0.85;
    p.roll += a;
    let root = Rig::root(p, 0.0);
    let low = [(vec3(0.0, 0.66, 0.0), 0.68f32), (vec3(0.0, 1.22, 0.0), 0.62)].iter().map(|(q, r)| root.transform_point3(*q).y - r).fold(f32::MAX, f32::min);
    let over = (0.5 * a).sin().abs();
    p.at.y -= low * smooth(0.25, 1.0, over * 1.6);
    // On its head it stands on its curl.
    p.at.y += 0.11 * smooth(0.7, 1.0, over);
    p.tuft += LIMP * smooth(0.6, 1.0, (0.5 * a).sin().abs());
}
/// Sits, its feet to us.
fn sits(p: &mut Pose, k: f32) {
    p.hips.y -= 0.09 * k;
    p.squash *= 1.0 - 0.08 * k;
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at += vec3(0.07 * m, 0.03, 0.40) * k;
        f.pitch += 1.05 * k;
        f.yaw += 0.22 * k;
    }
}

impl Tug {
    #[optimize(size)]
    pub fn new(with: &str) -> Self {
        Tug {
            both: Both::new("tug", with),
            at: At::Takes,
            u: 0.0,
            dt: 0.0,
            t: 0.0,
            old: None,
            begun: false,
            side: 1.0,
            cord: Cord::default(),
            hand: None,
            since: 0.0,
            from: Vec2::ZERO,
            tap: 0.0,
            force: 0.0,
            ahead: 0.0,
            round: 0.0,
            grunts: 0,
            x: 0.0,
            dust: 0.0,
            creak: 0.0,
            wait: Wait::default(),
            sat: false,
            nudged: false,
            solo: false,
            end: "",
            line: 0,
            chicks: Vec::new(),
            came: 0.0,
            packs: 0.0,
        }
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    fn go(&mut self, at: At, pose: &Pose) {
        (self.at, self.u) = (at, 0.0);
        // (Twice round is where it was.)
        // (And where it stands is not in its pose yet.)
        self.old = Some(Pose { at: pose.at + vec2(self.x, 0.0), roll: (pose.roll + PI).rem_euclid(TAU) - PI, ..*pose });
    }
    /// It has not much breath left just now.
    fn breathes(&self) -> f32 {
        let r = self.round.rem_euclid(EVERY) - (EVERY - BREATH);
        smooth(0.0, 0.10, r) * smooth(BREATH, BREATH - 0.12, r)
    }
    #[optimize(size)]
    fn touches(&mut self, c: &mut Ctx) {
        self.since += self.dt;
        for t in c.touches {
            match *t {
                Touch::Down(p) if self.wants(p, None) && !self.both.wants(p) => {
                    self.hand = Some((p, self.cord.ring.truncate() - p));
                    (self.since, self.from) = (0.0, p);
                    c.sound(Sound::Tick, 0.9, 0.35);
                }
                Touch::Move(p) => {
                    if let Some(h) = &mut self.hand {
                        h.0 = p;
                    }
                }
                Touch::Up(p) => {
                    if self.hand.take().is_some() && self.since < 0.30 && p.distance(self.from) < 0.15 {
                        self.tap = 0.42;
                    }
                }
                Touch::Lost => self.hand = None,
                _ => {}
            }
        }
        // Fingers want a moment to get hold of it properly.
        if let Some(h) = &mut self.hand {
            h.1 *= 1.0 - (6.0 * self.dt).min(1.0);
        }
        self.tap = (self.tap - self.dt).max(0.0);
    }
    fn pulled(&self) -> bool {
        self.hand.is_some() || self.tap > 0.0
    }
    /// The ring goes where the hand is, as far as the rope goes; what is beyond that is strength.
    #[optimize(size)]
    fn strains(&mut self, c: &Ctx, beak: Vec3) -> Option<Vec3> {
        let to = match self.hand {
            Some((p, off)) => p + off,
            None if self.tap > 0.0 => beak.truncate() + vec2(self.side * 1.9, -0.20),
            None => {
                glide(&mut self.force, 0.0, 0.05, self.dt);
                return None;
            }
        };
        let off = to - beak.truncate();
        let far = off.length().max(1e-3);
        // (It comes along, and that does not make them any weaker.)
        let over = (far - LONG).max(0.0);
        let pull = (to.distance(beak.truncate() - vec2(self.x, 0.0)) - LONG).max(0.0);
        // (Down into the ground there is nothing to win.)
        let way = (off.x * self.side / far).max(0.45);
        glide(&mut self.force, way.min(1.0) * (1.0 - (-(pull - 0.10).max(0.0) / 0.50).exp()), 0.05, self.dt);
        let mut p = beak.truncate() + off / far * if over > 0.0 { LONG + 0.28 * (1.0 - (-over / 0.5).exp()) } else { far };
        p.y = p.y.max(RING);
        let edge = (c.free(self.side) - RING - 0.02).max(0.8);
        p.x = self.side * (p.x * self.side).min(edge);
        let z = lerp(self.cord.ring.z, 0.95, (10.0 * self.dt).min(1.0));
        // From where it hangs into the hand, not at once.
        let was = self.cord.ring;
        Some(was.lerp(p.extend(z), smooth(0.0, 0.14, self.since.max(0.42 - self.tap)).max(0.25)))
    }
    /// It stands there with the rope in its beak, and does what it can.
    #[optimize(size)]
    fn braces(&self, c: &mut Ctx, power: f32, ahead: f32) {
        let (s, t, p) = (self.side, self.t, &mut *c.pose);
        let breath = self.breathes() * power;
        let k = power * (1.0 - 0.75 * breath);
        p.yaw += s * 0.50;
        back(p, s, 0.05 + 0.45 * k - 0.16 * breath);
        p.hips.x -= 0.10 * k;
        p.hips.y -= 0.05 * k;
        p.squash += 0.07 * k - 0.05 * breath;
        // Its neck is drawn out by the rope.
        p.crane += vec3(0.05 * s, 0.02, 0.10) * (0.5 * power + breath);
        p.head.y += s * 0.18;
        p.head.x += 0.10 * k - 0.10 * breath;
        let shake = k * osc(t, 13.0);
        p.head.z += 0.018 * shake;
        p.hips.x += 0.006 * shake;
        // One foot is before the other one, its heel in the ground; when it is losing they paddle.
        let slips = smooth(0.10, 0.6, ahead) * power;
        for (i, f) in p.foot.iter_mut().enumerate() {
            let near = (i == 0) == (s > 0.0);
            let step = osc(t + if near { 0.0 } else { 0.11 }, 4.5).max(0.0) * slips;
            f.at += vec3(if near { 0.16 * s } else { -0.05 * s }, 0.10 * step, 0.06) * power.max(0.2);
            f.pitch += (if near { 0.42 } else { 0.10 }) * k + 0.5 * step;
        }
        let flap = 0.22 * osc(t, 5.0) * (slips + 0.3 * k);
        wings(p, 0.20 + 0.75 * k + 0.35 * breath + flap, -0.35 * k);
        p.tail.x += 0.5 * osc(t, 3.0) * k;
        p.tail.y += 0.3 * k;
        let (right, up) = (0.65 * s, -0.05);
        face(p, &mien::KEEN, right, up, 1.0);
        p.face.tongue = 0.0;
        if ahead > 0.45 {
            face(p, &mien::WRONGED, right, up, 0.65 * smooth(0.45, 0.65, ahead) * power);
        } else {
            face(p, &mien::HUFFY, right, up, smooth(0.10, 0.35, k));
        }
        // With all its might its eyes are shut.
        let shut = smooth(0.45, 0.7, k) * smooth(-0.3, 0.0, osc(t, 0.8));
        face(p, &mien::TICKLED, 0.0, 0.0, shut);
        p.face.smile = lerp(p.face.smile, -0.5, shut);
        face(p, &mien::SURPRISED, right, up, 0.9 * breath);
        p.beak = 0.10 + 0.05 * breath;
        p.cheek = [lerp(0.55 * k, 1.0, breath); 2];
        p.curious = 0.0;
        p.life = 0.4;
    }
    /// So it goes on from here, and somebody has to win.
    fn closes(&mut self, c: &mut Ctx) {
        if self.end.is_empty() {
            self.end = self.both.ending(c);
        }
    }

    #[optimize(size)]
    fn pulls(&mut self, c: &mut Ctx) {
        let held = self.pulled();
        if held && self.force > 0.12 {
            self.round += self.dt;
        } else if !held {
            self.round = 0.0;
        }
        let breath = self.breathes();
        // (The closer it comes to the hand the less that has to do.)
        let gains = self.force.sqrt() * lerp(0.16, 0.62, breath) - 0.07 * (1.0 - self.force.sqrt());
        self.ahead = (self.ahead + gains * self.dt).clamp(-0.25, 1.0);
        self.braces(c, self.force.sqrt(), self.ahead);
        if !held {
            // It would like to begin.
            let (s, p) = (self.side, &mut *c.pose);
            p.hips.y += 0.03 * bump((self.u * 1.4).fract());
            p.head.z += 0.07 * s * osc(self.u, 0.7);
            p.tail.x += 0.5 * osc(self.u, 2.6);
        }
        if held && self.force > 0.5 && self.round > 0.9 + 4.4 * self.grunts as f32 && self.grunts < 3 {
            self.grunts += 1;
            self.both.recite(c, "grunt");
            c.sound(Sound::Muffled, 0.95 + 0.06 * self.grunts as f32, 0.7);
        }
        if self.round > 0.2 && (self.round + self.dt).rem_euclid(EVERY) < self.dt * 1.01 + 0.0 {
            c.sound(Sound::Sniff, 1.1, 0.4);
        }
        match self.wait.step(self.dt, held) {
            Some(Nudge::Shows) => {
                self.cord.v += vec3(2.3 * self.side, 1.8, 0.0);
                c.soft.kick(Node::Head, vec3(1.0 * self.side, 0.8, 0.0));
                c.sound(Sound::Muffled, 1.25, 0.5);
            }
            Some(Nudge::Says) => {
                self.nudged = true;
                self.both.say(c, "nudge");
            }
            Some(Nudge::Alone) => return self.go(At::Alone, c.pose),
            None => {}
        }
        // They have let go.
        if self.hand.is_none() && self.tap == 0.0 && self.force > 0.16 && self.since > 0.30 {
            let n = if self.force < 0.45 { 0 } else if self.force < 0.74 { 1 } else { 2 };
            return self.go(At::Falls(n), c.pose);
        }
        let late = self.t > if self.both.tired() { 12.0 } else { MOST };
        if self.ahead > SITS && !self.sat || late && held {
            self.go(At::Sits, c.pose);
        } else if late {
            self.go(At::Alone, c.pose);
        }
    }
    #[optimize(size)]
    fn falls(&mut self, c: &mut Ctx, n: u32) {
        let (s, u) = (self.side, self.u);
        let rolls_for = 0.42 * n as f32;
        let lands = 0.16 + rolls_for;
        if self.now(self.dt.max(1e-3)) || u <= self.dt {
            c.sound(Sound::Whoosh, 1.2, 0.5);
            self.cord.v = vec3(-4.5 * s, 2.6, 0.0);
        }
        self.ahead = (self.ahead - 0.5 * self.dt).max(0.0);
        let goal = -s * (0.10 + 0.20 * n as f32);
        glide(&mut self.x, if u < lands + 0.9 { goal } else { 0.0 }, 0.12, self.dt);
        let p = &mut *c.pose;
        let up = smooth(lands + 1.05, lands + 1.45, u);
        let a = part(0.0, lands, u);
        if n > 0 && a < 1.0 {
            p.yaw += 0.35 * s * (1.0 - a);
            rolls(p, s * TAU * n as f32 * smooth(-0.15, 1.05, a).clamp(0.0, 1.0));
            p.foot.iter_mut().for_each(|f| f.pitch += 0.6);
            wings(p, 0.9, 0.2);
            face(p, &mien::STARTLED, 0.0, 0.0, 1.0);
        } else {
            let sat = smooth(0.0, 0.14, u - (lands - 0.14).max(0.0)) * (1.0 - up);
            p.yaw += 0.20 * s;
            sits(p, sat);
            back(p, s, 0.12 * sat);
            p.squash -= 0.10 * bump(part(lands, lands + 0.22, u));
            wings(p, 0.35 * sat, 0.0);
            if n > 0 {
                mien::dizzy(u).on(p, sat);
                p.head.z += 0.13 * osc(u, 1.3) * sat;
            } else {
                face(p, &mien::SURPRISED, 0.5 * s, 0.0, sat);
                face(p, &mien::SPEECHLESS, 0.7 * s, 0.0, smooth(lands + 0.35, lands + 0.5, u));
            }
        }
        if self.now(lands) {
            c.sound(Sound::Thud, 1.0 - 0.08 * n as f32, 0.7);
            c.fx.pop(Bit::Puff, vec2(self.x - 0.55 * s, 0.05), c.rng);
            c.fx.pop(Bit::Puff, vec2(self.x + 0.45 * s, 0.05), c.rng);
            if n > 1 {
                c.fx.pop(Bit::Star, vec2(self.x, 1.9), c.rng);
                c.fx.pop(Bit::Star, vec2(self.x, 1.9), c.rng);
            }
        }
        if self.now(lands + 0.35) {
            self.both.recite(c, "fall");
        }
        if u > lands + 1.5 {
            self.wait = Wait::new(true);
            self.round = 0.0;
            self.go(At::Pulls, c.pose);
        }
    }
    /// It does not lose. It has only sat down.
    #[optimize(size)]
    fn sits_down(&mut self, c: &mut Ctx) {
        let (s, u) = (self.side, self.u);
        self.sat = true;
        self.closes(c);
        let p = &mut *c.pose;
        let k = smooth(0.0, 0.18, u);
        p.yaw += 0.12 * s;
        sits(p, k);
        p.squash -= 0.10 * bump(part(0.14, 0.40, u));
        p.at.x += 0.015 * osc(u, 7.0) * self.force;
        wings(p, -0.05, 0.7 * k);
        face(p, &mien::SMUG, -0.6 * s, 0.25, 1.0);
        let looks = smooth(1.35, 1.5, u) * smooth(2.1, 1.95, u);
        face(p, &mien::SPEECHLESS, 0.9 * s, -0.4, looks);
        p.head.y += s * (0.35 * looks - 0.15);
        p.head.x += 0.08;
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.pitch += 0.22 * osc(u + 0.25 * i as f32, 1.6);
        }
        p.curious = 0.0;
        if self.now(0.18) {
            c.sound(Sound::Thud, 0.8, 0.8);
            c.fx.pop(Bit::Puff, vec2(self.x - 0.5 * s, 0.05), c.rng);
            c.fx.pop(Bit::Puff, vec2(self.x + 0.5 * s, 0.05), c.rng);
        }
        if self.now(0.42) {
            self.both.say(c, "sit");
        }
        if u > 2.5 {
            self.round = 0.3;
            self.go(At::Heaves, c.pose);
        }
    }
    #[optimize(size)]
    fn heaves(&mut self, c: &mut Ctx) {
        let (s, u) = (self.side, self.u);
        let three = self.end == "row";
        let begins = if three { 1.15 } else { 0.35 };
        if three && self.chicks.is_empty() {
            self.chicks = vec![Chick::new(0), Chick::new(1)];
            self.came = 0.0;
            c.sound(Sound::Peep, 1.0, 0.5);
        }
        if self.now(0.55) && three {
            self.both.recite(c, "chicks");
        }
        if self.now(begins) {
            c.sound(Sound::Muffled, 0.8, 0.8);
        }
        // Heave - ho - heave.
        let beat = (u - begins).max(0.0) / 0.52;
        let ho = if u > begins { bump(beat.fract()) } else { 0.0 };
        let on = smooth(begins, begins + 0.2, u);
        self.round = 0.3;
        self.braces(c, (0.45 + 0.55 * on).min(1.0), 0.25 * (1.0 - on));
        back(c.pose, s, 0.04 * ho);
        if u > begins && beat.fract() < self.dt / 0.52 {
            c.sound(Sound::Step, 0.8, 0.5);
            c.fx.pop(Bit::Sweat, vec2(self.x - 0.3 * s, 1.6), c.rng);
        }
        let goal = lerp(self.ahead, -0.35, on);
        glide(&mut self.ahead, goal, 0.45, self.dt);
        // Nobody is there to pull at any more: down they all go at once.
        let gone = u > begins + 0.3 && self.hand.is_none() && self.tap == 0.0;
        if u > begins + 1.75 || gone {
            self.wins(c);
        }
    }
    #[optimize(size)]
    fn wins(&mut self, c: &mut Ctx) {
        self.closes(c);
        self.line = if self.both.past(c).times == 0 { 0 } else { c.bags.draw("tug.win", WIN.len(), c.rng) };
        self.go(At::Wins, c.pose);
    }
    /// Its own foot has the ring now, and the match is even.
    #[optimize(size)]
    fn alone(&mut self, c: &mut Ctx) {
        let (s, u) = (self.side, self.u);
        self.closes(c);
        let k = smooth(0.45, 0.8, u);
        self.round = 0.3;
        self.braces(c, 0.75 * k, 0.0);
        let p = &mut *c.pose;
        let i = usize::from(s < 0.0);
        let to = smooth(0.0, 0.4, u);
        let pull = 0.5 + 0.5 * osc(u, 1.1);
        p.foot[i].at += vec3(0.30 * s, 0.22 + 0.16 * pull * k, 0.38) * to;
        p.foot[i].pitch += 0.7 * to;
        p.roll += 0.05 * s * osc(u, 1.1) * k;
        p.at.x += 0.02 * osc(u, 2.2) * k;
        if self.now(0.45) {
            c.sound(Sound::Tick, 1.0, 0.5);
        }
        self.solo = true;
        if self.now(0.9) && !self.nudged {
            self.both.say(c, "alone");
        }
        if u > 3.2 {
            self.wins(c);
        }
    }
    /// "I have w-" And there goes the rope.
    #[optimize(size)]
    fn won(&mut self, c: &mut Ctx) {
        let (s, u) = (self.side, self.u);
        const OPENS: f32 = 0.45;
        const LANDS: f32 = 1.22;
        const TIPS: f32 = 2.25;
        if self.now(OPENS) {
            c.say(WIN[self.line]);
            c.sound(Sound::Quack, 1.08, 0.9);
            self.cord.flies(vec3(3.6 * s, 3.2, 0.0));
            self.hand = None;
            self.cord.v = vec3(0.6 * s, 2.0, 0.0);
        }
        if self.now(OPENS + 0.10) {
            c.sound(Sound::Whoosh, 1.0, 0.7);
        }
        let falls = part(OPENS + 0.12, LANDS, u);
        let x = self.x;
        glide(&mut self.x, if u < OPENS { x } else { -0.05 * s }, 0.10, self.dt);
        let p = &mut *c.pose;
        // It is so sure of it.
        let mut sure = *p;
        sure.yaw += 0.42 * s;
        back(&mut sure, s, 0.36);
        wings(&mut sure, 0.9, -0.2);
        face(&mut sure, &mien::SMUG, 0.4 * s, 0.1, 1.0);
        sure.beak = 0.10;
        face(&mut sure, &mien::HAPPY, 0.2 * s, 0.1, smooth(OPENS - 0.08, OPENS, u));
        sure.beak = sure.beak.max(0.9 * smooth(OPENS - 0.03, OPENS + 0.05, u));
        if u < OPENS + 0.12 {
            *p = sure;
        } else {
            let tips = smooth(TIPS, TIPS + 0.42, u);
            p.yaw += 0.42 * s * (1.0 - smooth(0.0, 0.4, falls));
            // One and a half times round, and there it stays for a moment.
            rolls(p, s * (0.36 * (1.0 - falls) + 3.0 * PI * smooth(-0.1, 1.05, falls).min(1.0) + PI * tips));
            p.at.y += 0.42 * bump(falls);
            p.squash -= 0.13 * bump(part(LANDS, LANDS + 0.25, u));
            p.squash -= 0.10 * bump(part(TIPS + 0.36, TIPS + 0.62, u));
            let up = smooth(LANDS - 0.1, LANDS + 0.05, u) * (1.0 - tips);
            for (i, f) in p.foot.iter_mut().enumerate() {
                f.at += vec3(0.0, -0.10, 0.10) * up;
                f.pitch += 0.4 * up + 0.35 * osc(u + 0.2 * i as f32, 2.2) * up;
            }
            wings(p, 1.25 * (1.0 - tips), 0.2);
            face(p, &mien::STARTLED, 0.0, 0.0, 1.0);
            face(p, &mien::SPEECHLESS, 0.0, 0.0, smooth(LANDS + 0.18, LANDS + 0.30, u));
            p.life = 0.3;
            *p = sure.mix(p, smooth(0.0, 0.14, u - OPENS - 0.12));
        }
        p.curious = 0.0;
        if self.now(LANDS) {
            c.sound(Sound::Thud, 0.8, 0.9);
            for x in [-0.6, 0.6] {
                c.fx.pop(Bit::Puff, vec2(self.x + x, 0.05), c.rng);
            }
            c.fx.pop(Bit::Star, vec2(self.x, 1.7), c.rng);
        }
        if self.now(LANDS + 0.42) {
            c.say(WON[self.line]);
        }
        if self.now(TIPS + 0.40) {
            c.sound(Sound::Thud, 1.3, 0.5);
        }
        if u > TIPS + 0.75 {
            self.go(At::Champ, c.pose);
        }
    }
    #[optimize(size)]
    fn champ(&mut self, c: &mut Ctx) -> bool {
        let (s, u) = (self.side, self.u);
        const HANGS: f32 = 0.48;
        glide(&mut self.x, 0.0, 0.15, self.dt);
        if u < HANGS {
            self.cord.size = 1.0 - smooth(0.10, HANGS, u);
        }
        if self.now(0.05) {
            c.sound(Sound::Whoosh, 1.4, 0.4);
        }
        if self.now(HANGS) {
            self.cord.size = 0.0;
            self.both.mark(c);
            self.both.earn(c, 20.0);
            self.both.done(c, 1);
            c.sound(Sound::Fanfare, 1.0, 0.6);
            for side in [1.0, -1.0] {
                c.fx.paper(&[0xE4574A, 0xFFD04A, 0x6FB7E9, 0x8CCB6E], vec2(0.5 * side, 1.3), side, c.rng);
            }
        }
        if self.now(HANGS + 0.35) && !self.solo {
            self.both.say(c, "champ");
        }
        let p = &mut *c.pose;
        let k = smooth(HANGS - 0.1, HANGS + 0.15, u);
        p.yaw += 0.16 * s * osc(u, 0.35) * k;
        p.hips.y += 0.05 * bump(part(HANGS, HANGS + 0.4, u));
        p.squash += 0.05 * k;
        p.lean.x += 0.10 * k;
        p.head.x += 0.12 * k;
        wings(p, 0.55 * k, 0.35 * k);
        face(p, &mien::SMUG, 0.2 * s, 0.1, 1.0);
        // Down there: is it on straight?
        let looks = smooth(2.3, 2.45, u) * smooth(3.0, 2.85, u);
        face(p, &mien::HAPPY, 0.0, -0.8, looks);
        p.head.x -= 0.25 * looks;
        p.curious = 0.0;
        if u > 3.0 {
            c.bubble.hush_read();
        }
        u > 3.7
    }

    /// Two whom nobody has asked: they have its tail in their beaks.
    #[optimize(size)]
    fn helps(&mut self, c: &mut Ctx) {
        self.came += self.dt;
        let (s, t, u, at) = (self.side, self.came, self.u, self.at);
        let (x, dt) = (self.x, self.dt);
        for (i, k) in self.chicks.iter_mut().enumerate() {
            let n = i as f32;
            let place = vec3(x - s * (0.88 + 0.46 * n), 0.0, 0.10 + 0.16 * n);
            let mut q = Chick::new(i);
            q.yaw = 1.15 * s;
            match at {
                At::Heaves => {
                    let runs = part(0.10 * n, 0.95 + 0.10 * n, t);
                    let from = -s * (1.70 + 0.30 * n);
                    q.at = place.lerp(vec3(from, 0.0, 0.5), 1.0 - runs);
                    if runs < 1.0 {
                        q = q.run(t, 1.4);
                    } else {
                        let ho = bump(((u - 1.15).max(0.0) / 0.52).fract());
                        q.beak = 0.25;
                        q.roll = s * (0.26 + 0.20 * ho);
                        q.squash = 1.0 + 0.08 * ho;
                        q.wing = [0.7 + 0.5 * ho; 2];
                        q.eyes = Eyes::Squeezed;
                        q.at.x -= 0.03 * s * ho;
                    }
                }
                At::Wins => {
                    // One falls onto the next one, and that one has nobody.
                    let falls = part(0.78 + 0.24 * n, 1.12 + 0.24 * n, u);
                    q.at = k.at;
                    let lies = vec3(-s * (1.02 + 0.44 * n), 0.0, 0.25 + 0.16 * n);
                    glide(&mut q.at.x, if falls > 0.0 { lies.x } else { k.at.x }, 0.06, dt);
                    glide(&mut q.at.z, if falls > 0.0 { lies.z } else { k.at.z }, 0.06, dt);
                    q.at.y = 0.22 * bump(falls);
                    q.yaw = lerp(1.15, 0.25, falls) * s;
                    q.roll = s * lerp(0.26, 1.45, smooth(0.0, 1.0, falls));
                    q.wing = [lerp(0.7, 1.3, falls); 2];
                    q.eyes = if falls >= 1.0 { Eyes::Dizzy(5.0 * u) } else { Eyes::Open };
                    q.wide = 1.0;
                    q.beak = if u > 0.45 { 0.6 } else { 0.25 };
                    if falls >= 1.0 && u - dt < 1.12 + 0.24 * n {
                        c.cues.push(Cue { pan: -0.5 * s, ..Cue::new(Sound::Thud, 1.7 + 0.2 * n, 0.5) });
                        c.cues.push(Cue { pan: -0.5 * s, ..Cue::new(Sound::Peep, 0.9 + 0.1 * n, 0.4) });
                        c.fx.pop(Bit::Puff, vec2(q.at.x - 0.15 * s, 0.05), c.rng);
                    }
                }
                _ => {
                    let up = smooth(0.15 + 0.12 * n, 0.5 + 0.12 * n, u);
                    q.at = vec3(k.at.x, 0.0, k.at.z);
                    q.yaw = 0.4 * s;
                    if up >= 1.0 && u < 2.6 {
                        q = q.cheer(u + 0.21 * n);
                    }
                    q.roll += s * 1.45 * (1.0 - up);
                    q.eyes = if up > 0.6 { Eyes::Laughing } else { Eyes::Dizzy(5.0 * u) };
                    if u > 2.7 {
                        q.yaw = -1.2 * s;
                        q.at.x = -s * (1.02 + 0.44 * n + 0.75 * (u - 2.7));
                        q = q.run(u, 0.9);
                    }
                }
            }
            *k = q;
        }
    }
}

impl Act for Tug {
    fn name(&self) -> &'static str {
        "tug"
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
    fn pace(&self) -> f32 {
        QUICK
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.begun && c.memory.grow.stage() == Stage::Fluff {
            return Flow::Then(Box::new(small::Small::new(&self.both.with)));
        }
        if !std::mem::replace(&mut self.begun, true) {
            self.side = c.side(REACHES[0], REACHES[1]);
        }
        let s = self.side;
        let stop = self.both.step(c, vec2(-CROSS.x.min((c.free(-s) - 0.25).max(0.9)) * s, CROSS.y), 2.5);
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        self.both.stays(c, if self.chicks.is_empty() { REACHES } else { THREE });
        self.touches(c);
        // Its beak, as in the last picture. On the rope it has nothing in its beak.
        let beak: Vec3 = if self.at == At::Sits {
            vec3(self.x + 0.40 * s, 0.05, 0.80)
        } else {
            c.skin.rig.hook(Hook::Beak).transform_point3(vec3(0.0, 0.0, -0.05))
        };
        self.cord.duck = self.x;
        let hand = match self.at {
            At::Alone if self.u > 0.05 => {
                let foot = c.skin.rig.hook(if s > 0.0 { Hook::FootL } else { Hook::FootR }).translation;
                Some(self.cord.ring.lerp(Vec3::from(foot) + vec3(0.02 * s, 0.09, 0.10), (9.0 * self.dt).min(1.0)))
            }
            At::Wins | At::Champ if self.cord.free => None,
            At::Wins => Some(self.cord.ring),
            _ => self.strains(c, beak),
        };
        self.cord.taut = match self.at {
            At::Alone => smooth(0.6, 0.9, self.u) * 0.5,
            At::Sits | At::Wins | At::Champ => 0.0,
            _ => self.force,
        };
        self.cord.step(self.dt, beak, hand);
        glide(&mut self.cord.bow, 0.5 + 0.20 * self.ahead.clamp(-0.6, 1.0), 0.10, self.dt);
        if self.force > self.creak + 0.16 {
            c.cues.push(Cue { pull: self.force, ..Cue::new(Sound::Stretch, 0.8, 0.6) });
            self.creak = self.force;
        }
        self.creak = self.creak.min(self.force + 0.08);

        // Towards them it slides, whether it likes that or not.
        if matches!(self.at, At::Pulls | At::Sits | At::Heaves) {
            let was = self.x;
            // (Where the screen ends soon there is no room for that.)
            let slides = (c.free(s) - 1.50).clamp(0.12, SLIDES);
            glide(&mut self.x, s * slides * self.ahead.clamp(-0.4, 1.0), 0.10, self.dt);
            self.dust += (self.x - was).abs();
            if self.dust > 0.16 {
                self.dust = 0.0;
                c.fx.pop(Bit::Puff, vec2(self.x + 0.35 * s, 0.03), c.rng);
                c.sound(Sound::Slide, 1.2, 0.35);
            }
        }
        let mut over = false;
        match self.at {
            At::Takes => {
                let u = self.u;
                self.cord.size = smooth(0.12, 0.40, u);
                self.braces(c, 0.0, 0.0);
                let p = &mut *c.pose;
                // Out of nowhere: a toss of its head, and there it hangs.
                p.head.x += 0.30 * bump(part(0.05, 0.45, u));
                p.squash += 0.06 * bump(part(0.10, 0.50, u)) - 0.05 * bump(part(0.0, 0.15, u));
                if self.now(0.20) {
                    c.sound(Sound::Whoosh, 1.3, 0.5);
                    self.cord.v = vec3(2.4 * s, 1.5, 0.0);
                }
                if self.now(0.55) {
                    self.both.say(c, "ready");
                    self.wait = Wait::new(self.both.past(c).times > 0);
                }
                if u > 0.9 || self.hand.is_some() && u > 0.4 {
                    self.cord.size = 1.0;
                    self.go(At::Pulls, c.pose);
                }
            }
            At::Pulls => self.pulls(c),
            At::Falls(n) => self.falls(c, n),
            At::Sits => self.sits_down(c),
            At::Heaves => self.heaves(c),
            At::Alone => self.alone(c),
            At::Wins => self.won(c),
            At::Champ => over = self.champ(c),
        }
        if self.at == At::Sits && self.now(0.5) {
            self.both.earn(c, 10.0);
        }
        self.helps(c);
        c.pose.at.x += self.x;
        if let Some(old) = &self.old {
            let k = smooth(0.0, 0.14, self.u);
            // (What rolls does not wait for that.)
            if k < 1.0 && !matches!(self.at, At::Falls(1..)) {
                *c.pose = old.mix(c.pose, k);
            } else {
                self.old = None;
            }
        }
        self.both.wear(c.pose);
        if stop || over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        let cross = self.both.packs(dt);
        cross || self.packs < 0.28 && (self.cord.size > 0.0 || !self.chicks.is_empty())
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        if self.both.wants(at) {
            return true;
        }
        let [ring, rope] = self.cord.near(at);
        self.cord.size > 0.5 && !matches!(self.at, At::Wins | At::Champ | At::Alone) && (ring < 0.30 || rope < 0.09)
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn room(&self) -> Room {
        Room { left: 2.3, right: 2.3, up: 2.85, down: 0.45 }
    }
    fn crown(&self, _p: &Pose) -> f32 {
        2.05
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.26, self.packs);
        self.cord.draw(rig, cam, left);
        if left > 0.45 {
            for k in &self.chicks {
                let mut k = *k;
                k.squash *= smooth(0.3, 1.0, left).max(0.35);
                k.draw(rig, cam);
            }
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.packs == 0.0 {
            self.cord.pad(c, cam);
        }
        self.both.front(c, cam);
    }
}

/// One of its lines, for the ways it lets people wait.
fn tells(c: &mut Ctx, occasion: &str) {
    if let Some(k) = super::find("tug") {
        says(c, k, occasion, 0);
    }
}

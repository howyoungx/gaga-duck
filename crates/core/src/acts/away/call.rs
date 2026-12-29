//! People call it while it is away. Every call gets an answer, and five in a row are all different.
use super::camp::{roomy, Camp};
use crate::acts::{Ctx, Room};
use crate::canvas::{ink, Canvas, SHADE};
use crate::lines::{lines, Say};
use crate::mien;
use crate::props::bundle;
use crate::rig::{Cam, Rig};
use crate::synth::{Cue, Sound};
use crate::text;
use crate::util::{back_out, lerp, smooth};
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    /// A ring runs over the ground as if it was water.
    Ripple,
    /// Reeds look in at the edge of the screen, and sway.
    Reeds,
    /// A quack from very far away.
    Voice,
    /// It looks out of the reeds, and is gone again.
    Peek,
    /// Nothing but the prints of wet feet: they lead to the water.
    Print,
    /// Here it comes: big waves in the reeds, a clear quack.
    Comes,
}
const FIVE: [Scene; 5] = [Scene::Ripple, Scene::Reeds, Scene::Voice, Scene::Peek, Scene::Print];

impl Scene {
    /// Words that tell of just this scene: lines with them do not go with the others.
    fn signs(self) -> &'static [&'static str] {
        match self {
            Scene::Ripple => &["波纹", "水面"],
            Scene::Reeds => &["芦苇"],
            Scene::Voice => &["嘎了", "声音"],
            Scene::Peek => &["它听见"],
            Scene::Print => &["脚印"],
            Scene::Comes => &[],
        }
    }
    /// Seconds until the words come, and until all is over.
    fn times(self) -> (f32, f32) {
        match self {
            Scene::Ripple => (1.0, 3.6),
            Scene::Reeds => (1.2, 3.6),
            Scene::Voice => (0.9, 2.6),
            Scene::Peek => (1.7, 4.0),
            Scene::Print => (1.4, 2.2),
            Scene::Comes => (1.9, 5.0),
        }
    }
    fn reeds(self) -> bool {
        matches!(self, Scene::Reeds | Scene::Peek | Scene::Comes)
    }
}

pub struct Call {
    scene: Scene,
    t: f32,
    /// When it is over: not before it has said everything.
    end: f32,
    /// The words of the storyteller, or what it calls back itself: then they stand in a bubble.
    pub words: &'static str,
    speaks: bool,
    /// The edge of the screen it went off to (1 right, -1 left), and how far away that is from its spot.
    side: f32,
    x: f32,
    /// Where its voice comes from: the bubble must fit onto the screen, too.
    voice: f32,
    /// They call again: nothing new comes of this one, and what is to be seen of it goes.
    left: bool,
}

/// The reeds stand so far towards us on the ground of the camp; the duck stands so far behind.
const BANK: f32 = 0.25;
/// So fast they go down again.
const SINK: f32 = 0.45;
const DEEP: f32 = -1.1;
/// Its belly in the reeds: so much lower in the middle than where the ground cuts it off. The line around it; and nothing as
/// bright as its down is anything else (blue, 0 to 255).
const ROUND: f32 = 0.06;
const LINE: [f32; 3] = [201.0, 146.0, 99.0];
const LIGHT: u8 = 150;

/// The side the edge of the screen is nearer on, if there is room for the reeds; and how far away it is.
pub fn side(c: &Ctx, camp: &Camp) -> (f32, f32) {
    let left = (c.spot.x - c.area.x) / c.unit + camp.shift.x;
    let right = (c.area.x + c.area.w - c.spot.x) / c.unit - camp.shift.x;
    if (right <= left && right > 2.7) || left < 2.7 { (1.0, right) } else { (-1.0, left) }
}

impl Call {
    /// `last`: the words of the last call, that must not come again at once.
    pub fn new(say: Say, last: &str, c: &mut Ctx, camp: &Camp) -> Self {
        let scene = if say == Say::Comes { Scene::Comes } else { FIVE[c.bags.draw("call", FIVE.len(), c.rng)] };
        let all = lines(say);
        // Best is a line that tells of what is to be seen; else one that tells of nothing else.
        let tells = |s: Scene, w: &str| s.signs().iter().any(|k| w.contains(k));
        let fits = |own: bool| all.iter().map(|l| l.0).filter(|w| *w != last && if own { tells(scene, w) } else { !FIVE.iter().any(|s| tells(*s, w)) }).collect::<Vec<_>>();
        let mut may = fits(true);
        if may.is_empty() {
            may = fits(false);
        }
        let words = if may.is_empty() { all[c.rng.below(all.len())].0 } else { may[c.rng.below(may.len())] };
        let (side, far) = side(c, camp);
        // Two lines of a bubble are about 1.05 inches to each side of its middle.
        let half = 110.0 * camp.inch;
        Call {
            scene,
            t: 0.0,
            end: scene.times().1,
            words,
            speaks: matches!(say, Say::CallFar | Say::CallNear | Say::Comes),
            side,
            x: camp.shift.x + side * (far - 0.3).clamp(2.35, 3.0),
            voice: camp.shift.x + side * (far - half).min(2.8),
            left: false,
        }
    }
    /// Another one takes its place.
    pub fn leaves(&mut self) {
        self.left = true;
        self.end = self.end.min(self.t + SINK);
    }
    /// So much of it is still there.
    fn stays(&self) -> f32 {
        if self.left { smooth(self.end, self.end - SINK, self.t) } else { 1.0 }
    }

    /// Goes on; false: it is over.
    pub fn step(&mut self, c: &mut Ctx, camp: &mut Camp) -> bool {
        let before = self.t;
        self.t += c.dt;
        let (t, side) = (self.t, self.side);
        let at = |s: f32| before < s && t >= s && !self.left;
        let hush = c.world.hush;
        let mut sound = |s: Sound, pitch: f32, gain: f32| {
            if !hush {
                c.cues.push(Cue { pan: side * 0.8, ..Cue::new(s, pitch, gain) });
            }
        };
        match self.scene {
            Scene::Reeds | Scene::Peek if at(0.15) => sound(Sound::Rustle, 1.15, 0.16),
            Scene::Peek if at(2.62) => sound(Sound::Rustle, 1.3, 0.22),
            Scene::Comes if at(0.15) => sound(Sound::Rustle, 1.0, 0.34),
            Scene::Comes if at(1.7) => sound(Sound::Quack, 1.0, 0.6),
            Scene::Voice if at(0.35) => sound(Sound::Whisper, 1.0, 0.22),
            _ => {}
        }
        // Wherever it calls back from, it is far away.
        if self.speaks && !matches!(self.scene, Scene::Voice | Scene::Comes) && at(self.scene.times().0 - 0.2) {
            sound(Sound::Whisper, 1.05, 0.2);
        }
        for k in 0..4 {
            if self.scene == Scene::Print && at(0.25 + 0.28 * k as f32) {
                // Left, right: its toes point a little outwards. The further it has gone, the drier its feet.
                let foot = if k % 2 == 0 { -1.0 } else { 1.0 };
                camp.print(Vec2::new(side * (1.0 + 0.33 * k as f32), 0.36 + 0.09 * foot), side * 1.55 - 0.16 * foot, 1.0 - 0.17 * k as f32);
                sound(Sound::Step, 1.15, 0.10);
            }
        }
        if self.scene == Scene::Peek {
            // First only its eyes; it looks around, comes up a little, sees you, and is gone.
            // (Called again, it goes down before the reeds do.)
            let up = (0.80 * smooth(0.55, 0.85, t) + 0.20 * smooth(1.65, 1.95, t) - smooth(2.55, 2.78, t)) * if self.left { smooth(self.end - 0.15, self.end - SINK, t) } else { 1.0 };
            c.pose.at = Vec2::new(self.stands(camp), self.foot(camp).y + lerp(-2.15, -0.27, up));
            c.pose.yaw = -side * 0.30;
            // Behind the reeds: its own axes are turned.
            let deep = Vec3::new(-DEEP * c.pose.yaw.sin(), 0.0, DEEP * c.pose.yaw.cos());
            c.pose.hips = deep;
            c.pose.foot.iter_mut().for_each(|f| f.at = deep);
            let look = smooth(1.0, 1.15, t) - smooth(1.45, 1.6, t);
            c.pose.head = Vec3::new(0.10 - 0.12 * look, side * 0.35 * look, side * 0.10 * smooth(1.7, 2.0, t));
            mien::CURIOUS.strong(0.8).looking(side * 0.7 * look, 0.0).mix(&mien::SMILE, smooth(1.7, 2.0, t)).put(c.pose);
        }
        if at(self.scene.times().0) && self.speaks {
            if self.scene == Scene::Comes { c.tell(Say::Comes) } else { c.say(self.words) }
        }
        if self.speaks && !self.left && c.bubble.words().is_some() {
            self.end = self.end.max(t + SINK);
        }
        t < self.end
    }

    /// What the storyteller says now.
    pub fn tale(&self) -> Option<&'static str> {
        (!self.speaks && self.t >= self.scene.times().0).then_some(self.words)
    }
    /// A duck is to be seen.
    pub fn duck(&self) -> bool {
        self.scene == Scene::Peek && (0.5..2.85).contains(&self.t)
    }
    /// It was caught looking: down it goes.
    pub fn caught(&mut self) {
        if self.scene == Scene::Peek && (1.0..2.5).contains(&self.t) {
            self.t = 2.5;
        }
    }
    /// Where the reeds are, and the duck in them.
    pub fn bank(&self) -> f32 {
        self.x
    }
    fn foot(&self, camp: &Camp) -> Vec3 {
        camp.ground(Vec2::new(self.x - camp.shift.x, BANK))
    }
    /// Where the duck comes up. It looks inwards: its face is to be where the reeds are parted. It is further away than they
    /// are, and so far from the middle of the stage that is seen further inwards: so it stands further out, as long as both
    /// its eyes stay on the screen.
    fn stands(&self, camp: &Camp) -> f32 {
        let far = (self.x - camp.shift.x).abs();
        self.x + self.side * (0.13 + (far - 2.65).clamp(0.0, 0.08 * far))
    }
    pub fn voice(&self) -> f32 {
        if self.speaks { self.voice } else { 0.0 }
    }
    pub fn crown(&self, camp: &Camp) -> f32 {
        camp.shift.y + if self.scene.reeds() { 1.95 } else { 1.0 }
    }
    pub fn lively(&self) -> bool {
        self.t < self.scene.times().1 || self.end - self.t < SINK
    }
    pub fn room(&self, camp: &Camp) -> Room {
        let r = camp.room();
        let reach = |here: bool, far: f32| if here { far } else { 0.0 };
        let far = reach(self.scene.reeds(), self.x * self.side + 1.45).max(reach(self.speaks, self.voice * self.side + 118.0 * camp.inch)).max(reach(self.scene == Scene::Voice, 2.45 + camp.shift.x * self.side + 24.0 * camp.inch));
        // Two lines, a button under them, and the tail.
        let up = if self.speaks { self.crown(camp) + 92.0 * camp.inch } else { 0.0 }.max(if self.scene.reeds() { 2.45 + camp.shift.y } else { 0.0 });
        let down = if self.scene.reeds() { 0.75 } else { 0.0 };
        roomy(if self.side > 0.0 { Room { right: r.right.max(far), up: r.up.max(up), down: r.down.max(down), ..r } } else { Room { left: r.left.max(far), up: r.up.max(up), down: r.down.max(down), ..r } })
    }

    /// How far the reeds are up, how they sway, how far they are parted.
    fn grass(&self) -> (f32, f32, f32) {
        let t = self.t;
        let up = back_out(t / 0.45) * smooth(self.end, self.end - SINK, t);
        match self.scene {
            // Three great waves.
            Scene::Comes => (up, 0.34 * (t * 5.4).sin() * smooth(0.2, 0.6, t) * smooth(2.9, 1.5, t) + 0.05 * (t * 2.2).sin(), 0.0),
            Scene::Peek => {
                let parted = 0.80 * smooth(0.5, 0.9, t) - 0.80 * smooth(2.6, 2.8, t);
                (up, 0.05 * (t * 2.6).sin() + 0.16 * ((t - 2.65).max(0.0) * 13.0).sin() * (-3.5 * (t - 2.65).max(0.0)).exp(), parted)
            }
            _ => (up, 0.20 * (t * 5.0).sin() * smooth(0.3, 0.7, t) * smooth(3.1, 2.0, t) + 0.04 * (t * 2.0).sin(), 0.0),
        }
    }
    pub fn props(&self, camp: &Camp, rig: &mut Rig, cam: &Cam) {
        if !self.scene.reeds() {
            return;
        }
        let (up, sway, open) = self.grass();
        if up <= 0.01 {
            return;
        }
        bundle::stand(rig, self.foot(camp), up, sway, open, cam);
    }
    /// Takes away what of the duck is still under the ground.
    pub fn front(&self, camp: &Camp, c: &mut Canvas, cam: &Cam) {
        if !self.duck() {
            return;
        }
        // Between the feet of the reeds behind and those in front, whatever is not green is the duck. A blade goes on from the
        // row above it: what does not is the foot of one behind the duck, and would be left lying there.
        let at = |z: f32| cam.at(self.foot(camp) + Vec3::Z * z);
        let (from, to, half) = (at(-0.42), at(0.33), 1.02 * cam.unit);
        let (x0, x1) = ((from.x - half).max(0.0) as usize, ((from.x + half).max(0.0) as usize).min(c.w));
        let green = |p: &[u8; 4]| p[0] < p[1];
        // It is as round below as everywhere, with the same line around it.
        let mid = cam.at(Vec3::new(self.stands(camp), self.foot(camp).y, DEEP)).x;
        let low = |x: usize| from.y + ROUND * cam.unit * (1.0 - ((x as f32 + 0.5 - mid) / (0.62 * cam.unit)).powi(2)).max(-0.6);
        let rim = 0.017 * cam.unit;
        for y in (from.y - 0.08 * cam.unit).max(1.0) as usize..c.h {
            let (above, row) = c.px[(y - 1) * c.w..(y + 1) * c.w].split_at_mut(c.w);
            let mut x = x0;
            while x < x1 {
                let n = row[x..x1].iter().take_while(|p| green(p)).count();
                if n == 0 {
                    // How much of this pixel is still duck, and how much of it is the line.
                    let (deep, p) = (low(x) - y as f32, &mut row[x]);
                    let (duck, line) = (deep.clamp(0.0, 1.0), (rim - deep + 1.0).clamp(0.0, 1.0));
                    if duck < 1.0 || line > 0.0 && LIGHT < p[2] {
                        let a = p[3] as f32 / 255.0;
                        *p = [0, 1, 2, 3].map(|i| (duck * if i < 3 { lerp(p[i] as f32, LINE[i] * a, 0.8 * line) } else { p[3] as f32 }).round() as u8);
                    }
                } else if y as f32 >= from.y && (y as f32 > to.y || !above[x.max(1) - 1..(x + n + 1).min(c.w)].iter().any(green)) {
                    row[x..x + n].fill([0; 4]);
                }
                x += n.max(1);
            }
        }
    }
    pub fn air(&self, camp: &Camp, c: &mut Canvas, cam: &Cam) {
        let t = self.t;
        match self.scene {
            Scene::Ripple => {
                for k in 0..4 {
                    let age = t - 0.15 - 0.42 * k as f32;
                    if (0.0..2.2).contains(&age) {
                        let u = age / 2.2;
                        camp.ring(c, cam, Vec2::new(0.05, 0.30), 0.12 + 1.26 * (1.0 - (1.0 - u).powi(2)), lerp(0.028, 0.055, u), 0.85 * smooth(1.0, 0.25, u) * (1.0 - 0.15 * k as f32) * self.stays());
                    }
                }
            }
            Scene::Voice if !self.speaks => {
                // It drifts over the water, no louder than a leaf.
                let age = t - 0.35;
                let a = smooth(0.0, 0.25, age) * smooth(2.1, 1.2, age) * self.stays();
                let at = Vec3::new(self.side * (2.45 - 0.24 * age) + camp.shift.x, camp.shift.y + 0.62 + 0.09 * age + 0.03 * (age * 4.0).sin(), 0.0);
                text::write_rimmed(c, cam.at(at), (14.0 * camp.inch * cam.unit).round(), ink(0x8A6A48, 0.9 * a), ink(0xFFF9EC, 0.9 * a), "嘎…");
            }
            _ => {}
        }
        if self.scene.reeds() {
            let up = smooth(0.0, 1.0, self.grass().0);
            camp.paint(c, cam, Vec2::new(self.x - camp.shift.x, BANK - 0.06), 1.35, &|g| (SHADE, (-2.2 * (g / Vec2::new(0.98, 0.50)).length_squared()).exp() * 0.30 * up));
        }
    }
}

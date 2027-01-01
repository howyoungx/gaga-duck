//! Night: it goes to bed, sleeps, and gets up again. The bed itself is in props/bed.
//!
//! One thing after the other (`Beat`): to its place beside the bed that is about to fall down, the evening (evening.rs),
//! asleep (night.rs, and what people can do to it then: play.rs), the morning (morning.rs). It sleeps in the middle of the
//! bed: its spot moves there and back, the bed stays where it is on the desktop.
//!
//! Numbers that were found by looking at the pictures stand at the top of each file. When the duck or the bed has changed,
//! look again: `studio act sleep with=night secs=18 every=.1`, and `with="morning day"`, `with="groggy night"`.
use super::walk::{Legs, Walk};
use super::{Act, Ctx, Flow, Room, Touch};
use crate::brain;
use crate::canvas::Canvas;
use crate::look;
use crate::memory::Memory;
use crate::pose::Pose;
use crate::props::bed::stage::{self, Cap, Stage};
use crate::props::bed::{self, Kit, Lit, Moment};
use crate::reach::Reach;
use crate::rig::{Cam, Part, Region, Rig, TILT};
use crate::soft::{Soft, Spring, Tone};
use crate::util::{glide, lerp, smooth};
use glam::{Affine3A, Vec2, Vec3};
use std::cell::RefCell;
use std::rc::Rc;

pub(in crate::acts) mod draw;
mod evening;
mod morning;
mod night;
mod play;

/// What it is doing, in the order of the night.
#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Debug)]
enum Beat {
    Come,
    Fall,
    Cap,
    Yawn,
    Go,
    Climb,
    Hop,
    Reach,
    Tuck,
    Nestle,
    Words,
    Doze,
    Asleep,
    Stir,
    Stretch,
    Throw,
    Rise,
    Down,
    Morning,
    Fold,
    Gone,
}

/// Where it stands while the bed falls down: left of the lamp, so that both can be seen; and where it climbs in. From the
/// bed's middle, duck units, to the right and down.
const STAND: Vec2 = Vec2::new(-2.75, 0.37);
/// The same place at the near side, on the floor (bed axes).
const BESIDE: Vec3 = Vec3::new(-1.80, 0.0, 0.44);
/// So far it reaches out to its left while it stands there: its wing when it tosses the cap, and the cap over its eyes.
const SPAN: f32 = 1.22;

/// The clock of some beats runs a little faster than the one on the wall.
fn rate(b: Beat) -> f32 {
    match b {
        Beat::Climb | Beat::Doze => 1.20,
        Beat::Nestle => 1.25,
        Beat::Reach | Beat::Yawn | Beat::Tuck | Beat::Words => 1.14,
        Beat::Stretch => 1.08,
        _ => 1.0,
    }
}

/// The light in the room, on its way from one to another (see `Kit::between`).
struct Light {
    ends: [Lit; 2],
    k: f32,
    moves: bool,
}

impl Light {
    const DAY: Light = Light { ends: [Lit::Day, Lit::Lamp], k: 0.0, moves: false };
    fn lamp(k: f32) -> Light {
        Light { ends: [Lit::Moon, Lit::Lamp], k, moves: false }
    }
    /// Our eyes get used to less light: a lamp that is turned down to a half still makes a warm room.
    fn seen(lamp: f32) -> f32 {
        lamp.powf(0.45)
    }
    /// So much nearer to daylight, or to a lamp that burns so bright. Between the two there is the night, but for the moment
    /// in which the lamp goes on.
    fn step(&mut self, lamp: Option<f32>, by: f32) {
        use Lit::*;
        let (goal, then) = match (self.ends, lamp) {
            ([Day, _], None) => (0.0, self.ends),
            ([Day, _], Some(l)) => (1.0, if l < 1.0 { [Moon, Lamp] } else { self.ends }),
            ([_, Lamp], Some(l)) => (l, self.ends),
            // (Out of a bright room it goes straight into the day.)
            ([_, Lamp], None) if self.k == 1.0 => (1.0, [Day, Lamp]),
            ([_, Lamp], None) => (0.0, [Moon, Day]),
            (_, None) => (1.0, self.ends),
            (_, Some(_)) => (0.0, [Moon, Lamp]),
        };
        self.moves = self.k != goal;
        self.k = if (goal - self.k).abs() <= by { goal } else { self.k + by * (goal - self.k).signum() };
        if self.k == goal { self.ends = then }
    }
    /// The bed is gone in a moment, and its light with it: on the desktop it is as light as ever.
    fn leave(&mut self, by: f32) {
        self.step((self.ends == [Lit::Moon, Lit::Lamp] && (0.5..1.0).contains(&self.k)).then_some(1.0), by);
    }
}

/// How things swing: once a second, and how soon they are still.
const MATTRESS: Tone = Tone { hz: 2.6, damp: 0.22 };
const QUILT: Tone = Tone { hz: 1.8, damp: 0.45 };

pub struct Sleep {
    kit: RefCell<Option<Kit>>,
    /// The bed while it is being made (see `Sleep::makes`).
    making: RefCell<Option<evening::Making>>,
    /// Pixels per duck unit as soon as it has the size it is going to have: on a telephone it becomes smaller for its bed.
    full: f32,
    /// It has taken its place. A picture before that shows the duck as it was, and no bed yet.
    ready: bool,
    /// It is night, or day, whatever the clock says, and it never ends: for looking at it.
    fixed: Option<bool>,
    beat: Beat,
    /// Seconds in this beat, and how many the last step was.
    t: f32,
    dt: f32,
    /// What it looked like when the beat began; it glides over from there within `mix` seconds.
    from: Pose,
    last: Pose,
    mix: f32,
    /// How far its wings stretch out.
    reach: [Reach; 2],
    /// How far the quilt was off then, and whether it is to draw it up in one go.
    pulled: f32,
    once: bool,
    /// Somebody has tapped on it: the short version. People wait for it, with food or a rope: shorter still.
    quick: bool,
    called: bool,
    /// Woken in the middle of the night, or from a nap; else it is morning.
    groggy: bool,
    was_night: bool,
    clock: f64,
    /// Where it stands while the bed falls down, and how far it had to walk there.
    stand: Vec2,
    way: f32,
    legs: Legs,
    stage: Stage,
    now: Moment,
    light: Light,
    /// How far the lamp is to be turned up, and how long it takes from dark to bright; None: it is day. And is it dark outside?
    lamp: Option<f32>,
    fade: f32,
    dusk: bool,
    mattress: Spring,
    /// The quilt: what lies in a pile at the foot, and the air under it.
    pile: Spring,
    puff: Spring,
    /// Seconds since the bed was let go, since the slippers fell down, since the cap came off, and since a tear came.
    fell: Option<f32>,
    slip: Option<f32>,
    capless: Option<f32>,
    tear: Option<f32>,
    /// Where the cap left its hand.
    toss: Vec3,
    /// So many seconds more it may need extra room: somebody pulls at it.
    wide: f32,
    /// How much the quilt is in the way of its chin, 0 to 1.
    chin: f32,
    /// The bed has been put away.
    folded: bool,
    /// Seconds since it was cut short.
    packing: Option<f32>,
    /// The top of its head, at rest.
    crown: Vec3,
    /// Its beak when it sleeps: there its letters rise from. Its nose as it is now: there the bubble sits.
    mouth: Vec3,
    nose: Vec3,
    night: night::Night,
    play: play::Play,
}

impl Sleep {
    /// "": the whole evening. "nap": the same by day. "asleep": in bed already, as if it had been there for long. For looking
    /// at it: with "night" or "day" in it, the clock counts for nothing and it never ends; "tuck": sits in bed, about to
    /// draw the quilt up; "kicks": asleep, and it kicks the quilt off; "morning", "groggy": gets up at once; "short": the
    /// short version.
    pub fn new(with: &str) -> Self {
        let beat = if with.contains("morning") || with.contains("groggy") {
            Beat::Stir
        } else if with.contains("asleep") || with.contains("kicks") {
            Beat::Asleep
        } else if with.contains("tuck") {
            Beat::Tuck
        } else {
            Beat::Come
        };
        let mut top = 2.6;
        while look::skin(Vec3::new(0.0, top, 0.0)) > 0.001 { top -= look::skin(Vec3::new(0.0, top, 0.0)).max(0.0005) }
        Sleep {
            kit: RefCell::default(),
            making: RefCell::default(),
            full: 0.0,
            ready: false,
            fixed: if with.contains("night") { Some(true) } else if with.contains("day") { Some(false) } else { None },
            beat,
            t: 0.0,
            dt: 0.0,
            from: Pose::default(),
            last: Pose::default(),
            mix: 0.0,
            reach: Default::default(),
            pulled: 0.0,
            once: false,
            quick: with.contains("short"),
            called: false,
            groggy: with.contains("groggy"),
            was_night: false,
            clock: 0.0,
            stand: STAND,
            way: 0.0,
            legs: Legs::new(),
            stage: Stage::default(),
            now: Moment::default(),
            light: Light::DAY,
            lamp: None,
            fade: 0.6,
            dusk: false,
            mattress: Spring::default(),
            pile: Spring::default(),
            puff: Spring::default(),
            fell: None,
            slip: None,
            capless: None,
            tear: None,
            toss: Vec3::ZERO,
            wide: 0.0,
            chin: 0.0,
            folded: false,
            packing: None,
            crown: Vec3::new(0.0, top, 0.0),
            mouth: Rig::place(&bed::lying(), Vec3::new(0.0, look::JAW.y, look::JAW.z + 0.4)),
            nose: Vec3::ZERO,
            night: night::Night::new(with.contains("kicks")),
            play: play::Play::default(),
        }
    }

    /// Is it so dark outside that the lamp has to burn? By the clock, whatever its own hours are.
    fn dark(&self, c: &Ctx) -> bool {
        self.fixed.unwrap_or(!(7..18).contains(&c.now.hour))
    }
    fn begin(&mut self, c: &mut Ctx) {
        self.ready = true;
        self.clock = c.now.unix;
        let in_bed = self.beat >= Beat::Hop;
        self.beside(c);
        self.stage.off = if in_bed {
            Vec2::ZERO
        } else if c.memory.knows & Memory::BERTH != 0 {
            // (It may be on a little walk: the bed is not.)
            (*c.home - c.spot) / c.full()
        } else {
            Vec2::new(0.8, 0.0) - self.stand
        };
        self.stage.off += self.strays(c);
        self.way = (self.stage.off + self.stand).length();
        if in_bed {
            self.jump_in(c);
            self.stage.slippers = Some([Affine3A::IDENTITY; 2]);
            self.stage.cap = Cap::On(Affine3A::IDENTITY);
            (self.stage.body, self.stage.head) = (1.0, 1.0);
            if self.beat == Beat::Tuck { self.pulled = 1.0 }
            self.lights(c);
        } else {
            self.stage.tilt = TILT;
        }
    }
    /// Room enough beside the bed? Else it falls down right behind the duck. (Where people have pulled it once it has to come down again,
    /// also near the left edge of the screen.)
    fn beside(&mut self, c: &Ctx) {
        let left = (SPAN - STAND.x) * c.full();
        let there = c.memory.knows & Memory::BERTH == 0 || c.home.x - c.area.x > left;
        let wide = c.area.w > left + stage::reach().right * c.full();
        self.stand = if wide && there { STAND } else { stage::seen_at(BESIDE) };
    }
    /// So far (duck units) the bed would have to move for all of it to be on this screen, and the duck beside it as long as
    /// that stands there. Either may still be growing: it is the size they are going to have that counts.
    fn strays(&self, c: &Ctx) -> Vec2 {
        let (u, left) = (c.full(), if self.beat < Beat::Hop { SPAN - self.stand.x } else { stage::reach().left });
        let middle = c.spot + self.stage.off * u;
        (berth(c, middle, left) - middle) / u
    }
    /// The screen may change on its way to bed, or its own size: coming from a game it is still small, and grows. As long as
    /// the bed is not there yet it just falls down elsewhere; else it glides over, and the duck with it. (Asleep: `keep`.)
    fn stays(&mut self, c: &mut Ctx) {
        if self.beat == Beat::Come {
            // (The camera has gone up a part of the way, and stays there.)
            let left = (self.stage.off + self.stand).length().max(0.01);
            self.beside(c);
            self.stage.off += self.strays(c);
            self.way *= (self.stage.off + self.stand).length() / left;
        } else if self.beat < Beat::Down && self.beat != Beat::Asleep {
            let off = self.strays(c);
            let far = off.length() * c.unit;
            if far < 0.1 { return }
            let step = off * (1.0 - (-c.dt * 7.0).exp()).max(1.0 / far).min(1.0);
            *c.walk += step;
            self.legs.along(step * c.unit);
        }
    }
    /// The light as it is at this hour.
    fn lights(&mut self, c: &Ctx) {
        let bright = if self.beat < Beat::Asleep { 1.0 } else { self.night.lamp };
        self.lamp = self.dark(c).then_some(bright);
        self.light = self.lamp.map_or(Light::DAY, |l| Light::lamp(Light::seen(l)));
    }
    /// To the middle of the bed at once.
    fn jump_in(&mut self, c: &mut Ctx) {
        // It may still be gliding over from whatever it did before.
        self.wide = 0.8;
        let off = std::mem::take(&mut self.stage.off);
        *c.walk += off;
    }
    /// Its spot goes to a place on the floor of the bed's axes, and the bed stays where it is.
    fn go_to(&mut self, c: &mut Ctx, p: Vec3) {
        let off = -stage::seen_at(p);
        *c.walk += self.stage.off - off;
        self.stage.off = off;
    }

    /// Goes over into the next beat; its pose glides over within `mix` seconds.
    fn enter(&mut self, beat: Beat, mix: f32) {
        (self.beat, self.t, self.from, self.mix) = (beat, 0.0, self.last, mix);
        (self.pulled, self.once) = (self.now.pull, self.quick || self.night.again);
    }
    /// True in the one step in which this beat passes `at` seconds.
    fn at(&self, at: f32) -> bool {
        self.t > at && self.t - self.dt <= at
    }

    /// The night is over, somebody wants it up, or nobody can see it go to bed.
    fn turns(&mut self, c: &mut Ctx) {
        let leap = c.now.unix - self.clock - c.dt as f64;
        self.clock = c.now.unix;
        self.was_night |= c.night;
        self.called |= c.called;
        if self.beat < Beat::Asleep && (c.world.hush || leap.abs() > 30.0) && c.night {
            self.jump_in(c);
            self.settle(c);
        }
        if self.fixed.is_some() || c.night { return }
        if self.beat == Beat::Asleep || self.beat < Beat::Asleep && self.was_night {
            if self.beat < Beat::Hop {
                // Not in bed yet: it stands where it is, and the bed is put away, unless it has not even come.
                self.folded = self.beat == Beat::Come;
                self.beat = Beat::Gone;
                return;
            }
            // In the air it has to come down first.
            if self.beat == Beat::Hop { return }
            if self.beat < Beat::Asleep {
                // It has not even fallen asleep: straight out again.
                self.quick = true;
                self.enter(Beat::Down, 0.2);
                return;
            }
            // Woken before its hour, or from a nap: it does not know yet where it is.
            let late = (c.now.minutes() + 1440 - c.settings.wake) % 1440;
            self.groggy = brain::night(c.settings, &c.now) || late > 300;
            self.quick |= self.called;
            self.enter(Beat::Stir, 0.3);
        }
    }
    /// Asleep, as if it had been for long.
    fn settle(&mut self, c: &Ctx) {
        self.enter(Beat::Asleep, 0.0);
        self.fell = None;
        self.stage = Stage { slippers: Some([Affine3A::IDENTITY; 2]), cap: Cap::On(Affine3A::IDENTITY), body: 1.0, head: 1.0, ..Stage::default() };
        self.lights(c);
    }

    /// Whatever swings goes on swinging.
    fn swing(&mut self, dt: f32) {
        self.mattress.step(Vec3::ZERO, MATTRESS, dt);
        self.pile.step(Vec3::ZERO, QUILT, dt);
        self.puff.step(Vec3::ZERO, QUILT, dt);
        for t in [&mut self.fell, &mut self.slip, &mut self.capless, &mut self.tear].into_iter().flatten() { *t += dt }
        self.night.zs = (self.night.zs + if self.beat == Beat::Asleep { dt } else { -dt } / night::FADES).clamp(0.0, 1.0);
        self.light.step(self.lamp.map(Light::seen), dt / self.fade.max(0.01));
    }

    /// The cap sits on the top of its head, and goes where fingers draw that: this is what is left of it for the rest of it.
    fn skull(&self, soft: &Soft) -> Option<Rc<dyn Fn(Vec3) -> Vec3>> {
        if soft.pinches.is_empty() { return None }
        let (crown, head) = (self.crown, soft.on(Part::Skin).bare());
        let all = head.give(crown);
        Some(Rc::new(move |p| head.give(crown + p) * 1.1 - all))
    }

    /// The quilt goes with the flesh under it, wherever fingers draw that; and the belly shakes it.
    fn dents(&mut self, c: &Ctx) {
        let from = bed::place().inverse();
        if !c.soft.pinches.is_empty() {
            let (chest, flesh) = (from * bed::sleeper::affine(c.pose, 0.8 * look::NECK.y), c.soft.on(Part::Skin).bare());
            let rest = chest.inverse();
            // (A little more than the flesh itself: so that stays under it.)
            self.now.flesh = Some(Rc::new(move |p| chest.transform_vector3(flesh.give(rest.transform_point3(p))) * 1.1));
            let pose = *c.pose;
            self.now.loose = c.soft.pinches.iter().all(|p| !p.held);
            self.now.lies = Some(Rc::new(move |p| from.transform_point3(Rig::place(&pose, p))));
            if self.chin > 0.01 {
                // The hem is pressed down by its chin. (Where its beak holds it, it goes with that: see `Kit::sheet`.)
                let (jaw, tip) = (from * bed::sleeper::affine(c.pose, look::JAW.y), look::JAW + Vec3::Z * 0.12);
                let by = jaw.transform_vector3(c.soft.on(Part::BeakTop).give(tip));
                self.now.dents.push((jaw.transform_point3(tip), by * (self.chin * if by.z > 0.0 { 1.3 } else { 0.0 }), 0.55));
            }
        }
        let belly = c.soft.nodes[crate::soft::Node::Belly as usize].x;
        self.now.dents.push((Vec3::new(0.0, bed::TOP + 0.6, 0.25), from.transform_vector3(belly) * 0.8, 0.5));
        self.now.dents.push((Vec3::new(0.0, bed::TOP + 0.55, 0.30), self.puff.x, 0.55));
        self.now.dents.push((Vec3::new(0.0, bed::TOP + 0.25, 0.80), self.pile.x, 0.50));
    }

    /// It lies there, or sits: `Kit::draw` is made for that. While it gets in and out, or sits there with its feet on the
    /// quilt, `Kit::perform`.
    fn plain(&self) -> bool {
        let feet = self.beat == Beat::Tuck && self.now.pull > 0.88 && !self.night.again;
        // (In the picture in which it is called out of bed the quilt still lies all over it.)
        let lies = self.beat >= Beat::Tuck && self.beat < Beat::Rise || self.beat == Beat::Down && self.now.pull <= 0.0;
        lies && !feet && self.slip.is_none_or(|t| t > 0.8)
    }
    /// Is any of the bed to be seen?
    fn there(&self) -> bool {
        self.ready && self.beat > Beat::Come && !self.folded
    }
    fn in_bed(&self) -> bool {
        self.beat >= Beat::Hop && self.beat < Beat::Down
    }
}

/// Where the bed's middle goes (desktop pixels) so that all of it is on this screen, as near to `want` as possible. `left`:
/// so much room it needs on that side. On a screen too narrow for it, pillow and face come first.
fn berth(c: &Ctx, want: Vec2, left: f32) -> Vec2 {
    let (a, u, r) = (c.area, c.full(), stage::reach());
    let [near, far] = stage::FACE;
    let x = if a.w >= (left + r.right) * u {
        want.x.clamp(a.x + left * u, a.x + a.w - r.right * u)
    } else if a.w >= (r.left + far) * u {
        a.x + r.left * u
    } else if a.w >= (near + far) * u {
        a.x + near * u
    } else {
        a.x + (a.w + (near - far) * u) * 0.5
    };
    let (top, low) = (a.y + r.up * u, a.y + a.h - r.down * u);
    // In the middle of a pixel: all that stands still is photographed anew for every other fraction of one.
    Vec2::new(x, if top < low { want.y.clamp(top, low) } else { top }).floor() + 0.5
}

impl Act for Sleep {
    fn name(&self) -> &'static str {
        "sleep"
    }
    fn bare(&self) -> bool {
        true
    }
    fn asleep(&self) -> bool {
        self.beat == Beat::Asleep || self.beat == Beat::Stir
    }
    fn busy(&self) -> bool {
        !self.asleep()
    }
    fn firm(&self) -> bool {
        // On its feet it can be picked up; out of the bed nobody drags it.
        self.in_bed() || !self.play.far
    }
    fn hauls(&self) -> bool {
        self.beat == Beat::Asleep
    }
    fn bedded(&self) -> bool {
        self.beat >= Beat::Reach && self.beat < Beat::Rise
    }
    fn leaves(&self, of: Region, way: Vec3) -> f32 {
        // With the hem of the quilt in its beak there is not much way down for its face.
        if crate::soft::hub(of).y < look::NECK.y { 1.0 } else { 1.0 - 0.7 * self.chin * smooth(0.0, 0.6, -way.y) }
    }
    fn room(&self) -> Room {
        let more = if self.wide > 0.0 { 0.6 } else { 0.0 };
        // Turned away, or with its head off the pillow, its cap stands up higher.
        let cap = if self.play.turned > 0.01 || self.beat != Beat::Asleep { 0.35 } else { 0.0 };
        let [left, right, up, down] = bed::room();
        let around = Room { left: left + more, right: right + more, up: up + more.max(cap), down };
        if self.stage.off == Vec2::ZERO && self.in_bed() && self.beat != Beat::Hop { return around }
        if !self.there() { return Room::default() }
        // Both the duck and the bed, wherever they are; in steps, or the picture would be made anew all the time.
        let o = self.stage.off;
        let up = |v: f32| (v * 2.0).ceil() * 0.5;
        let (bed, duck) = match self.beat {
            Beat::Fall => (3.6, 2.75),
            // The cap flies.
            Beat::Cap => (2.3, 3.5),
            // (In the short version it flies high, and the cap comes down from above.)
            Beat::Hop => (2.3, if self.quick { 4.6 } else { 3.6 }),
            _ => (2.3, 2.75),
        };
        Room { left: up(2.2 - o.x), right: up(1.9 + o.x), up: up(bed - o.y), down: up(0.9 + o.y) }.with(Room { up: duck, ..Room::default() })
    }
    fn tilt(&self) -> f32 {
        if self.ready { self.stage.tilt } else { TILT }
    }
    fn casts(&self) -> bool {
        !self.ready || self.grounded() > 0.0
    }
    fn grounded(&self) -> f32 {
        match self.beat {
            // How far is it on its way into the bed? (Before it leaves the ground it crouches there.)
            Beat::Hop => smooth(0.45, 1.0, self.stage.off.length() / self.night.from.length().max(0.01)),
            _ => !self.in_bed() as u8 as f32,
        }
    }
    fn furnished(&self) -> bool {
        true
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn crown(&self, _p: &Pose) -> f32 {
        // (Its bubble does not jump along.)
        if self.in_bed() { 2.0 } else { 2.05 * self.stage.tilt.cos() + 0.15 }
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.asked(at, on)
    }
    fn hides(&self, at: Vec2, of: Option<Region>) -> bool {
        // (Sprawled out, its near wing hangs over the side of the bed.)
        self.beat == Beat::Asleep && of != Some(Region::WingR) && self.wood(at)
    }
    fn lays(&self, of: Region) -> bool {
        self.beat == Beat::Asleep && of == Region::WingR && self.on_quilt()
    }
    fn pace(&self) -> f32 {
        match self.beat {
            Beat::Asleep => self.night_pace(),
            _ => 60.0,
        }
    }
    fn pack(&mut self, dt: f32) -> bool {
        // (Before all of it has been made nobody has seen anything of it.)
        if !self.there() || self.kit.get_mut().is_none() { return false }
        let t = self.packing.get_or_insert(0.0);
        *t += dt;
        self.night.zs = (self.night.zs - dt / night::FADES).max(0.0);
        self.light.leave(dt / morning::PACK * 1.5);
        if let Some(k) = self.kit.get_mut() {
            k.between(self.light.ends, self.light.k);
            k.goes();
        }
        *t < morning::PACK
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.ready { self.begin(c) }
        self.full = c.full();
        self.stays(c);
        self.turns(c);
        self.taps(c);
        self.dt = c.dt * match self.beat {
            // Half asleep it takes its time; in a hurry it does not.
            Beat::Tuck if self.night.again => 0.85,
            Beat::Tuck if self.quick => 1.25,
            Beat::Down if self.quick => 1.25,
            b => rate(b),
        };
        self.t += self.dt;
        // (Whoever goes leaves the quilt as it is.)
        let pull = if self.beat == Beat::Gone { self.now.pull } else if self.beat < Beat::Tuck { bed::LOOSE } else { 0.0 };
        self.now = Moment { pull, ..Moment::default() };
        self.swing(c.dt);
        // It hops until it stands, whatever the duck does meanwhile. The lamp's glow comes when it is still.
        self.stage.loose = self.fell.filter(|t| *t < evening::STANDS).map(|t| evening::falling(t, self.behind()));
        self.stage.glow = if self.stage.loose.is_some() { 0.0 } else { (self.stage.glow + c.dt / 0.4).min(1.0) };
        for r in &mut self.reach {
            glide(&mut r.grip, 0.0, 0.04, c.dt);
            if r.grip < 0.02 { r.grip = 0.0 }
        }
        glide(&mut self.chin, if self.beat == Beat::Tuck { 1.0 } else { 0.0 }, 0.10, c.dt);
        self.dusk = self.dark(c);
        // It grows dark, or light.
        if self.lamp.is_none() && self.beat == Beat::Asleep && self.dark(c) { (self.lamp, self.fade) = (Some(self.night.lamp), 60.0) }
        if self.beat == Beat::Asleep && self.lamp.is_some() && !self.dark(c) { (self.lamp, self.fade) = (None, 60.0) }
        // The camera looks down on a bed; it goes up there while the duck walks to its place. (Not at once: down at the
        // edge of the screen its feet would be cut off.)
        let up = if self.beat == Beat::Come { 1.0 - (self.stage.off + self.stand).length() / self.way.max(0.01) } else { 1.0 };
        if self.beat != Beat::Fold { glide(&mut self.stage.tilt, lerp(TILT, bed::tilt(), smooth(0.0, 0.9, up)), 0.13, c.dt) }
        let next = match self.beat {
            Beat::Come => self.come(c),
            Beat::Fall => self.fall(c),
            Beat::Cap => self.cap(c),
            Beat::Yawn => self.yawn(c),
            Beat::Go => self.go(c),
            Beat::Climb => self.climb(c),
            Beat::Hop => self.hop(c),
            Beat::Reach => self.reach(c),
            Beat::Tuck => self.tuck(c),
            Beat::Nestle => self.nestle(c),
            Beat::Words => self.words(c),
            Beat::Doze => self.doze(c),
            Beat::Asleep => self.sleep(c),
            Beat::Stir => self.stir(c),
            Beat::Stretch => self.stretch(c),
            Beat::Throw => self.throw(c),
            Beat::Rise => self.rise(c),
            Beat::Down => self.down(c),
            Beat::Morning => self.morning(c),
            Beat::Fold => self.fold(c),
            Beat::Gone => {
                *c.pose = self.last;
                None
            }
        };
        if self.mix > 0.0 && self.t < self.mix { *c.pose = self.from.mix(c.pose, smooth(0.0, self.mix, self.t)) }
        self.last = *c.pose;
        self.now.skull = self.skull(c.soft);
        if self.in_bed() { self.dents(c) }
        let push = self.mattress.x + Vec3::Y * -0.05 * self.stage.body;
        if self.stage.body > 0.0 { self.now.sink.push((Vec3::new(0.0, bed::TOP, 0.10), push, 0.62)) }
        self.wide = if self.beat == Beat::Asleep && c.soft.pinches.iter().any(|q| q.held || q.pull.x.length() > 0.02) { 1.5 } else { (self.wide - c.dt).max(0.0) };
        self.nose = Rig::drawn(c.pose, c.soft, Vec3::new(0.0, look::JAW.y + 0.16, look::JAW.z + 0.12));
        if let Some(k) = self.kit.get_mut() {
            k.between(self.light.ends, self.light.k);
            if self.beat >= Beat::Fold { k.goes() }
        }
        if let Some((b, mix)) = next { self.enter(b, mix) }
        if self.beat != Beat::Gone { return Flow::Stay }
        // Home, if that is not here, nor right below: beside the bed it stands higher than the ground.
        let way = (*c.home - c.spot) / c.unit - *c.walk;
        if way.length() < 0.3 && way.y.abs() < 0.1 || c.world.hush || self.called { Flow::Done } else { Flow::Then(Box::new(Walk::to(*c.home))) }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.makes(rig) || !self.there() { return }
        let (making, mut kit) = (self.making.take(), self.kit.borrow_mut());
        // Whoever is in bed at once, or was on the way there for a moment only, gets all the rest of it in one go. (The light may be
        // another one by now.)
        let kit = kit.get_or_insert_with(|| {
            let mut k = making.and_then(|m| m.work).unwrap_or_else(|| Kit::slowly(rig, self.light.ends, self.light.k)).finish();
            k.between(self.light.ends, self.light.k);
            k
        });
        if let Some(t) = self.packing {
            // Its feet are seen again as soon as the quilt is so small that they are not under it any more.
            let under = t < 0.55 * morning::PACK && (self.now.legs > 0.0 || self.plain());
            let now = Moment { legs: if under { self.now.legs.max(0.001) } else { 0.0 }, ..self.now.clone() };
            kit.perform(rig, cam, &now, &self.away(t));
        } else if self.plain() {
            if self.beat == Beat::Asleep { kit.settle() }
            kit.lies();
            kit.draw(rig, cam, &self.now);
            // When it dozes off, the lamp is turned down. (As long as its wing is under the quilt a picture has enough to do.)
            let soon = self.beat < Beat::Doze && !self.night.again && self.now.pull <= 0.0 && self.now.under < 0.99;
            if soon && self.lamp.is_some() { kit.awaits(Lit::Moon) }
        } else {
            kit.perform(rig, cam, &self.now, &self.stage);
            if matches!(self.beat, Beat::Reach | Beat::Tuck) { kit.poses(cam) }
        }
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        self.still(c, cam, false);
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.still(c, cam, true);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.flat(c, cam);
    }
}

//! What is left of it: the face stays on its belly for a while, and now and then that has something to add. And what comes later: a word
//! about it on another day, and how it tries to draw on its belly when it thinks that nobody looks.
use super::face::{Face, Look, SPEAKS};
use crate::acts::keys::{osc, wings};
use crate::acts::together::ink::CRAYON;
use crate::acts::together::mark::{Mark, Near};
use crate::acts::together::{find, lines, tale};
use crate::acts::{Act, Ctx, Flow, Reach};
use crate::mien;
use crate::pose::Wing;
use crate::props::crayon;
use crate::rig::{Cam, Hook, Region, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Vec3};
use std::cell::{Cell, OnceCell};
use std::rc::Rc;

/// So many times it speaks at most as long as it is there, with so many seconds between two of them. It waits for so long until its beak
/// has done; and what it had to say about something is stale after so long.
const TIMES: u32 = 3;
const APART: f32 = 120.0;
const AFTER: f32 = 0.6;
const STALE: f32 = 8.0;
/// Rubbed for so many seconds it is gone, counted from the press. (That a hand rubs only shows after a stroke or two. These count, too, up
/// to so many seconds; whoever has only held it before has not rubbed.)
const RUBS: f32 = 3.0;
const FIRST: f32 = 0.8;
/// So deep (duck units) under water its eyes are when the duck dives, and not when that only splashes about; and for so long after that they are shut.
const DEEP: f32 = 0.25;
const HOLDS: f32 = 0.70;

/// The face on its belly.
#[derive(Default)]
pub struct Drawn {
    face: OnceCell<Rc<Face>>,
    t: f32,
    /// It was there a moment ago, in the act that has made it: so it does not come now. And like this it was there.
    there: bool,
    from: Look,
    /// What it has to say something about, and how long ago that was; how often it has said something, and how long ago; for how long it
    /// speaks.
    about: Option<(&'static str, f32)>,
    words: u32,
    since: f32,
    speaks: f32,
    /// On that side it wants to say it: the board that is before it goes up for that already.
    side: Option<f32>,
    /// How much of it has been rubbed off, and that was all of it; when it blinks again.
    pale: f32,
    gone: bool,
    blinks: f32,
    /// It has fallen asleep, and nobody has touched it since.
    sleeps: f32,
    wakes: bool,
    /// What people have drawn is gone since the program was closed, and it smiles, whatever that was: it has not owned up to that yet.
    other: bool,
    /// When it was last deep under water.
    dived: Cell<Option<f32>>,
}

impl Drawn {
    /// One of its lines for that, and its mouth moves.
    fn says(&mut self, n: &mut Near, what: &'static str, pitch: f32) {
        if let Some((bag, all)) = find("belly").and_then(|k| lines(k, what)) {
            let words = all[n.bags.draw(bag, all.len(), n.rng)];
            n.mutters = Some((words, self.side.take().unwrap_or_else(|| n.rng.sign())));
            self.speaks = 0.25 + 0.15 * words.chars().count() as f32;
            n.soft.kick(Node::Belly, vec3(0.0, 0.6, 1.2));
            n.cues.push(Cue::new(Sound::Muffled, pitch, 0.6));
        }
    }
}
impl Mark for Drawn {
    fn step(&mut self, n: &mut Near) -> bool {
        if self.t == 0.0 {
            // What people have drawn, if that is still in here.
            self.since = APART;
            if let Some(f) = n.keeps.as_ref().and_then(|k| k.clone().downcast::<Face>().ok()) {
                let was = f.handed.take();
                (self.sleeps, self.there, self.words) = (f32::from(f.asleep.get()), was.is_some(), f.words.get());
                self.from = was.unwrap_or_default();
                // (They have not let it finish.)
                if f.cut.take() && n.hurries {
                    n.brief = true;
                    self.says(n, "cut", 0.95);
                }
                if self.words > 0 {
                    self.since = 0.0;
                }
                let _ = self.face.set(f);
            } else {
                self.other = !n.told;
            }
            self.blinks = 3.0;
        }
        // (After a new start it draws the two dots and the bow by itself. From then on that is what is kept, with all it has said.)
        if let Some(f) = self.face.get() {
            f.words.set(self.words);
            if !n.keeps.as_ref().is_some_and(|k| k.is::<Face>()) {
                *n.keeps = Some(f.clone());
            }
        }
        self.t += n.dt;
        self.since += n.dt;
        self.speaks -= n.dt;
        self.blinks -= n.dt;
        if self.blinks < 0.0 {
            self.blinks = n.rng.range(5.0, 11.0);
        }
        if n.taken.is_some() || n.fed || n.sassed {
            self.wakes = true;
            self.face.get().inspect(|f| f.asleep.set(false));
        }
        if self.wakes {
            self.sleeps = (self.sleeps - n.dt / 0.25).max(0.0);
        }
        // Rubbed, it goes. (Whoever stops half way through gets it back.)
        let rubbed = n.hold.filter(|h| h.region == Region::Belly && h.rubbed > 0.0).map_or(0.0, |h| h.time.min(h.rubbed + FIRST));
        self.pale += (part(0.4, RUBS, rubbed) - self.pale).clamp(-n.dt / 0.8, n.dt / 0.25);
        if self.pale >= 1.0 && !self.gone {
            self.gone = true;
            n.cues.push(Cue::new(Sound::Pop, 0.8, 0.5));
        }
        if self.gone {
            self.pale = 1.0;
            return false;
        }
        // Its beak has spoken, or fingers have: then it is its turn. Whatever was there first is dropped for what is new.
        for (yes, what) in [(n.let_go.is_some() && rubbed == 0.0, "touched"), (n.sassed, "sassed"), (n.fed, "fed")] {
            if yes {
                (self.about, self.side) = (Some((what, 0.0)), None);
            }
        }
        let Some((what, age)) = &mut self.about else { return true };
        // (When the board goes up for it, it is in time.)
        *age += if self.side.is_none() { n.dt } else { 0.0 };
        // (Two brows alone say nothing.)
        if self.face.get().is_some_and(|f| f.dumb) || *age > STALE || self.words >= TIMES || self.since < APART || !n.heard {
            (self.about, self.side) = (None, None);
        } else if *age > AFTER && n.silent >= AFTER && n.hold.is_none() {
            // First of all people have to see who it is.
            if n.covered {
                n.shows = Some(*self.side.get_or_insert_with(|| n.rng.sign()));
                return true;
            }
            let mut what = *what;
            // (Once for every face, the first time that somebody touches it.)
            if what == "touched" && std::mem::take(&mut self.other) {
                (what, n.told) = ("smiled", true);
            }
            self.says(n, what, 0.78);
            (self.words, self.since, self.about) = (self.words + 1, 0.0, None);
        }
        true
    }
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let f = self.face.get_or_init(|| Rc::new(Face::plain(rig))).clone();
        let on = if self.there && self.t < 0.5 { 1.0 } else { on };
        let open = if self.speaks > 0.0 { 0.30 + 0.70 * osc(self.speaks, SPEAKS).abs() } else { 0.0 };
        // It goes with its eyes shut.
        let leaves = smooth(1.0, 0.7, on).max(smooth(0.05, 0.4, self.pale));
        // The duck has dived, and it had to come along: it holds its breath as well, and has been up again for half a second before it believes that.
        // (Where the duck only sits in its tub the water goes up to below its eyes.)
        if f.eye(0).is_some_and(|e| rig.out(&e) < -DEEP) {
            self.dived.set(Some(self.t));
        }
        let holds = self.dived.get().map_or(0.0, |d| smooth(HOLDS + 0.12, HOLDS, self.t - d));
        let shut = hold(self.blinks, 0.20, 0.06, 0.06).max(leaves).max(holds);
        // (It may have been taken over in the middle of a word: its mouth shuts, and goes back to its place.)
        let (was, k) = (&self.from, smooth(0.0, 0.18, self.t));
        f.show(rig, cam, &Look {
            open: lerp(was.open, open, k),
            ring: lerp(was.ring, holds, k),
            slips: was.slips * (1.0 - k),
            pressed: false,
            shut: lerp(was.shut, shut, k),
            sleeps: lerp(was.sleeps, self.sleeps, k),
            stares: was.stares * (1.0 - k),
            glance: was.glance * (1.0 - k),
            fresh: smooth(0.0, 0.8, on) * (1.0 - self.pale),
        });
    }
    fn waits(&self) -> bool {
        self.about.is_some()
    }
    fn pace(&self) -> f32 {
        let holds = self.dived.get().is_some_and(|d| self.t - d < HOLDS + 0.15);
        if self.speaks > -0.1 || self.blinks < 0.25 || self.about.is_some() || self.pale > 0.0 || holds { 30.0 } else { 0.0 }
    }
}

/// They meet again on another day. It looks down at itself and says: hey. Nobody answers. Then it can tell people about yesterday.
pub struct Next;
impl Act for Next {
    fn name(&self) -> &'static str {
        "tale"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        let p = &mut *c.pose;
        let down = smooth(0.05, 0.28, t) * smooth(1.52, 1.30, t);
        mien::CURIOUS.looking(0.0, -1.0).on(p, down);
        p.head.x = -0.42 * down;
        p.lean.x = 0.05 * down;
        // "Hey." It listens, with its head on one side.
        let hey = hold(t - 0.40, 0.22, 0.05, 0.10);
        p.beak = lerp(0.05, 0.60, hey) * down;
        p.squash += 0.04 * hey;
        p.head.z = 0.22 * hold(t - 0.72, 0.62, 0.12, 0.12);
        p.belly += 0.35 * hold(t - 0.72, 0.62, 0.15, 0.2);
        let you = smooth(1.42, 1.62, t) * smooth(3.4, 3.05, t);
        mien::SMUG.looking(0.0, 0.1).on(p, you);
        p.squash += 0.03 * you;
        if c.at(1.55) {
            tale::tell(c, "belly");
        }
        if t > 3.4 { Flow::Done } else { Flow::Stay }
    }
}

/// So long that takes (seconds), and so near they have to come for it to be a toothpick (pixels at 100%).
const SECRET: f32 = 10.6;
const COMES: f32 = 160.0;

/// It has the crayon out, and nobody is looking. Its belly is right there; its wing ends just before that. Not from the right, not from
/// above, not with its belly blown up. And when somebody comes it was never about drawing: it picks its beak with that.
#[derive(Default)]
pub struct Alone {
    /// How much of the crayon there is; how far its wing has gone to where it tries now, and where that is.
    size: f32,
    grip: f32,
    to: Vec3,
    up: Vec3,
    /// Somebody has come: so long ago.
    caught: Option<f32>,
}
impl Act for Alone {
    fn name(&self) -> &'static str {
        "belly.alone"
    }
    fn firm(&self) -> bool {
        false
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        let near = c.hand.pointer.is_some_and(|p| p.distance(c.spot - vec2(0.0, 0.9 * c.unit)) < COMES * c.area.scale + 0.9 * c.unit);
        if near && self.caught.is_none() && t > 0.5 && t < SECRET - 1.6 {
            self.caught = Some(0.0);
        }
        let away = -c.side(0.0, 0.0);
        let p = &mut *c.pose;
        if let Some(b) = &mut self.caught {
            // A toothpick.
            *b += c.dt;
            let b = *b;
            let picks = hold(b - 0.30, 2.0, 0.12, 0.15);
            mien::STARTLED.strong(0.8).on(p, hold(b, 0.32, 0.03, 0.10));
            mien::SMUG.looking(0.9 * away, 0.6).on(p, picks);
            p.beak = 0.34 * picks;
            p.head = vec3(0.12, 0.10, 0.10) * picks;
            p.squash += 0.05 * hold(b, 0.32, 0.03, 0.10);
            self.up = self.up.lerp(vec3(0.75, 0.30, 0.55), smooth(0.05, 0.25, b));
            self.to = self.to.lerp(vec3(0.36 + 0.03 * osc(b, 2.6), 1.16, 1.02), smooth(0.05, 0.25, b));
            self.grip = lerp(self.grip, 1.0, smooth(0.05, 0.2, b)) * smooth(2.65, 2.35, b);
            self.size = self.size.max(smooth(0.05, 0.2, b)) * smooth(2.70, 2.45, b);
            return if b > 2.8 { Flow::Done } else { Flow::Stay };
        }
        // Is anybody there? No. Out with it.
        let look = hold(t, 0.95, 0.15, 0.15);
        mien::KEEN.looking(if t < 0.5 { -1.0 } else { 1.0 }, 0.0).on(p, look);
        p.head.y = lerp(-0.45, 0.45, smooth(0.40, 0.60, t)) * look;
        p.wing[0] = Wing { raise: 0.5 * hold(t - 0.5, 0.6, 0.15, 0.2), swing: -1.2 * hold(t - 0.5, 0.6, 0.15, 0.2), twist: 0.0 };
        self.size = back_out(part(0.92, 1.10, t)) * smooth(SECRET - 0.55, SECRET - 0.80, t);
        self.grip = smooth(1.00, 1.30, t) * smooth(SECRET - 0.65, SECRET - 0.95, t);
        // From the side; from above; and with its belly blown up, to come to meet it. There is always that much missing.
        let tries = [hold(t - 1.3, 2.0, 0.25, 0.2), hold(t - 3.4, 2.2, 0.25, 0.2), hold(t - 5.8, 2.1, 0.25, 0.15)];
        let any: f32 = tries.iter().sum::<f32>().min(1.0);
        let strain = 0.5 + 0.5 * osc(t, 1.4);
        mien::KEEN.looking(0.0, -1.0).on(p, any);
        p.head.x -= 0.30 * any;
        p.head.z += 0.16 * tries[0] - 0.12 * tries[1];
        p.lean.z += 0.08 * tries[0] * strain;
        p.squash += -0.05 * tries[0] * strain + 0.05 * tries[1] * strain;
        p.belly += 1.0 * tries[2] * smooth(5.9, 6.5, t);
        p.cheek = [0.8 * tries[2]; 2];
        p.at.y += 0.05 * bump(part(4.4, 4.6, t)) + 0.05 * bump(part(4.8, 5.0, t));
        self.to = vec3(0.86, 0.62, 0.62) * (1.0 - any) + vec3(0.58, 0.52, 0.88) * tries[0] + vec3(0.55, 0.84, 1.00) * tries[1] + vec3(0.62, 0.50, 0.92) * tries[2]
            + vec3(-0.05, 0.0, 0.03) * strain * any;
        self.up = (vec3(0.5, 1.0, 0.2) * (1.0 - any) + vec3(1.0, 0.25, 0.35) * tries[0] + vec3(0.70, 1.0, 0.30) * tries[1] + vec3(1.0, 0.1, 0.35) * tries[2]).normalize_or(Vec3::Y);
        // Pff. All the air goes out again. It looks at its wing; that is as long as it always was.
        let out = hold(t - 7.95, 1.6, 0.12, 0.2);
        mien::RESIGNED.on(p, out);
        p.squash -= 0.07 * out;
        p.head = p.head.lerp(vec3(-0.12, 0.35, 0.0), out);
        p.tail.x = 0.4 * osc(t, 1.4) * (1.0 - out) * any;
        // Nobody has seen that.
        let all_well = hold(t - 9.55, 0.9, 0.12, 0.2);
        mien::SMUG.looking(0.8, 0.5).on(p, all_well);
        wings(p, p.wing[0].raise, p.wing[0].swing);
        p.wing[1] = Wing { raise: 0.25 * any, swing: 0.1 * any, twist: 0.0 };
        if t > SECRET { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        [Reach { to: self.to, along: vec3(-0.9, -0.2, 0.3), out: vec3(0.4, 0.4, 0.8), round: 0.0, grip: self.grip }, Reach::default()]
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.size > 0.0 {
            // It holds that near its far end.
            let tip = Vec3::from(rig.hook(Hook::WingL).translation) - self.up * 0.24 + vec3(0.0, 0.0, 0.08);
            crayon::draw(rig, &crayon::At { tip, up: self.up, size: self.size, left: 1.0 }, [CRAYON.colour; 2], cam);
        }
    }
}

//! What is left: one foot is still too large, and squeaks. Press it, and it is the other one. And how it lets people wait: a hose is a straw.
use super::super::mark::{Mark, Near};
use super::super::{find, says};
use super::things::Pump;
use super::*;
use crate::synth::Cue;

/// So much larger it stays.
pub const LEFT: f32 = 0.35;

#[derive(Default)]
pub struct Foot {
    which: usize,
    size: [Wob; 2],
    begun: bool,
    up: [bool; 2],
}
impl Mark for Foot {
    fn step(&mut self, n: &mut Near) -> bool {
        if !std::mem::replace(&mut self.begun, true) {
            self.size[0].x = 1.0;
        }
        if n.taken == Some([Region::FootL, Region::FootR][self.which]) {
            self.which = 1 - self.which;
            n.cues.push(Cue::new(Sound::Squeak, 1.1, 0.5));
            n.cues.push(Cue::new(Sound::Pop, 1.2, 0.5));
        }
        for i in 0..2 {
            self.size[i].step(if i == self.which { 1.0 } else { 0.0 }, 3.5, 0.32, n.dt);
            // Down it comes again: rubber.
            let up = n.pose.foot[i].at.y > 0.03;
            if self.up[i] && !up && i == self.which {
                n.cues.push(Cue::new(Sound::Squeak, 1.5, 0.22));
            }
            self.up[i] = up;
        }
        true
    }
    fn wear(&self, p: &mut Pose, on: f32) {
        for (s, w) in p.swell.foot.iter_mut().zip(&self.size) {
            *s = s.max(LEFT * w.x * on);
        }
    }
    fn pace(&self) -> f32 {
        if self.size.iter().any(|w| w.v.abs() > 0.05) { 60.0 } else { 0.0 }
    }
}

thread_local! {
    /// When it last let people wait with that: the pump is still there.
    static STOOD: Cell<Option<f64>> = const { Cell::new(None) };
}
pub fn stood(c: &Ctx) -> bool {
    STOOD.take().is_some_and(|t| (0.0..1.5).contains(&(c.now.unix - t)))
}

/// It drinks. From the wrong end.
#[derive(Default)]
pub struct Sip {
    size: f32,
    t: f32,
    gone: f32,
    end: Vec3,
}
impl Act for Sip {
    fn name(&self) -> &'static str {
        "pump.balk"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        self.t = t;
        self.size = back_out(part(0.0, 0.35, t));
        let p = &mut *c.pose;
        let sips = hold(t - 0.45, 1.05, 0.12, 0.1);
        mien::BLISS.shut().on(p, sips);
        p.face.purse = sips;
        p.head.x -= 0.10 * sips;
        // Something comes. It is no drink.
        let full = smooth(1.05, 1.17, t);
        mien::SURPRISED.shut().on(p, full * (1.0 - smooth(1.75, 1.85, t)));
        mien::SMUG.shut().on(p, smooth(1.75, 1.85, t));
        p.cheek = [1.6 * full * (1.0 + 0.4 * things::rings(t - 1.17, 4.0)), 0.0];
        if c.at(0.05) {
            c.sound(Sound::Thud, 1.2, 0.4);
        }
        for at in [0.55, 0.75, 0.95] {
            if c.at(at) {
                c.sound(Sound::Sniff, 0.9 + 0.3 * at, 0.6);
            }
        }
        if c.at(1.07) {
            c.sound(Sound::Pop, 0.8, 0.8);
        }
        if c.at(1.70) {
            if let Some(k) = find("pump") {
                says(c, k, "sip", 0);
            }
        }
        self.end = mouth(c.pose);
        STOOD.set(Some(c.now.unix));
        if t > 2.9 { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        // (What comes next has taken it over.)
        if STOOD.get().is_none() {
            self.size = 0.0;
            return false;
        }
        self.gone += dt;
        self.size = self.size.min(1.0 - smooth(0.0, 0.18, self.gone));
        self.gone < 0.2
    }
    fn room(&self) -> Room {
        ROOM
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        tub::shade(c, cam, PLACE, 0.24 * self.size, self.size);
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.gone == 0.0 || STOOD.get().is_some() {
            Pump { at: PLACE, size: self.size, down: 0.0, end: self.end, lump: if self.t < 2.5 { 1.0 - (self.t * 2.0).fract() } else { 1.0 } }.draw(rig, cam);
        }
    }
}

//! Cheeks: the one that is drawn, and the wing that draws it.
use super::one::{Part, Pull};
use super::{msg, words, Tang, BOX};
use crate::acts::visit::guest::face;
use crate::mien;
use crate::pose::Pose;
use crate::reach::Reach;
use crate::rig::{Region, Rig};
use crate::soft::{flesh, Soft};
use crate::synth::Sound;
use crate::util::lerp;
use glam::{vec2, vec3, Vec2, Vec3};

const CHEEKS: [Region; 2] = [Region::CheekL, Region::CheekR];
/// Where a cheek is taken hold of, on the right of the picture.
const SPOT: Vec3 = vec3(0.55, 1.07, 0.43);
/// Out of its own middle a wing reaches so far.
const ARM: f32 = 1.02;

/// A wing that has hold of somebody's cheek.
#[derive(Clone, Copy)]
pub struct Hand {
    /// Where that is, on its own stage; and on which side of it that is.
    pub to: Vec3,
    pub way: f32,
    /// How far it is drawn (0 to 1); and how far that draws the one that draws.
    pub far: f32,
    pub lead: Vec2,
}

pub fn reaches(p: &mut Pose, reach: &mut [Reach; 2], h: &Hand, t: f32) {
    let i = (h.way < 0.0) as usize;
    p.yaw = 0.50 * h.way;
    // It hangs on that with all its weight, and that is not enough.
    p.lean.z -= h.way * (0.07 + 0.20 * h.far);
    p.lean.x -= 0.10;
    p.head.z += h.way * 0.10 * h.far;
    p.hips.x += h.way * 0.04 * (t * 9.0).sin() * h.far;
    reach[i] = Reach { to: h.to, along: vec3(h.way, 0.15, 0.0), out: Vec3::Z, round: 0.0, grip: 1.0 };
    p.wing[1 - i].raise += 0.35 + 0.5 * h.far;
    face(p, if h.far > 0.7 { &mien::HAPPY } else { &mien::KEEN }, h.way, 0.1, 1.0);
}

/// The face of whoever is drawn, by how much on each side.
pub fn pulled(p: &mut Pose, far: [f32; 2]) {
    if far[0] > 0.0 && far[1] > 0.0 {
        // Two hands, one face: it has become rather wide.
        let k = far[0].min(far[1]);
        face(p, &mien::SPEECHLESS, 0.0, 0.0, 0.5 + 0.5 * k);
        p.face.eye.iter_mut().for_each(|e| (e.upper, e.lower) = (0.42, 0.70));
        p.beak = 0.10;
        p.squash *= 1.0 - 0.13 * k;
        p.wing.iter_mut().for_each(|w| w.raise += 0.9 * k);
        return;
    }
    for (i, k) in far.into_iter().enumerate().filter(|q| q.1 > 0.0) {
        let m = if i == 0 { mien::pulled(k) } else { mien::pulled(k).flip() };
        m.on(p, 0.5 + 0.5 * k);
        p.lean.z -= [1.0, -1.0][i] * 0.10 * k;
        p.wing.iter_mut().for_each(|w| w.raise += 0.5 * k);
    }
}

/// Fingers come and go, a pinch for each cheek. (`Soft` thinks of one hand only: so it is shown one at a time.)
pub fn cheeks(soft: &mut Soft, pulls: &[Option<Pull>; 2], dt: f32) {
    for (i, region) in CHEEKS.into_iter().enumerate() {
        let mine = soft.pinches.iter().any(|p| p.held && p.region == region);
        let other = soft.pinches.iter().position(|p| p.held && p.region != region);
        let side = vec3([1.0, -1.0][i], 1.0, 1.0);
        if pulls[i].is_some() != mine {
            if let Some(o) = other {
                soft.pinches[o].held = false;
            }
            let was = soft.pinches.len();
            if mine {
                soft.let_go(Vec3::ZERO);
                soft.bounce(-1.2);
            } else {
                soft.grab(region, SPOT * side, vec3(0.78, 0.0, 0.62).normalize() * side);
            }
            // (Four spots are the most there are: a new one may have taken the place of an old one, but never of the last.)
            if let Some(q) = other.and_then(|o| soft.pinches.get(o).filter(|q| q.region != region && !q.held).map(|_| o)).filter(|_| was <= soft.pinches.len()) {
                soft.pinches[q].held = true;
            }
        }
        let Some(d) = pulls[i].map(|p| p.d) else { continue };
        if let Some(p) = soft.pinches.iter_mut().find(|p| p.held && p.region == region) {
            let goal = d.extend(0.10 * d.length());
            p.pull.x += (goal - p.pull.x) * (1.0 - (-dt / 0.05).exp());
            p.reach = flesh(region).reach;
            p.far = (p.pull.x.length() / p.reach).min(1.0);
            p.led = p.far;
        }
    }
}

impl Tang {
    /// Whoever has hold of a cheek has a wing on it, if it stands near enough; and goes where that goes.
    pub(super) fn hands(&mut self) {
        let mut all = [None; BOX + 1];
        let steep = self.view.deep / self.view.unit;
        for (who, o) in self.ones.iter().enumerate().filter_map(|(k, o)| Some((k, o.as_ref()?))) {
            for (side, q) in o.pulls.iter().enumerate().filter_map(|(i, q)| Some((i, q.as_ref()?))) {
                let Some(b) = self.ones[q.by].as_ref().filter(|b| q.by != who && b.duck() && !b.walk.goes(self.now) && matches!(b.part, Part::None)) else { continue };
                let drawn = o.soft.pinches.iter().find(|p| p.held && p.region == CHEEKS[side]).map_or(Vec3::ZERO, |p| p.pull.x);
                let m = [1.0, -1.0][side];
                let spot = if o.duck() { (Rig::drawn(&o.pose, &o.soft, SPOT * vec3(m, 1.0, 1.0)) + drawn * 0.92 + vec3(0.05 * m, 0.0, 0.0)) * o.size() } else { vec3(0.55 * m + 0.4 * q.d.x, 0.85, 0.3) };
                let from = b.at + b.slip + b.nudge;
                let (x, away) = (o.place().x + spot.x - from.x, o.place().y - from.y);
                if x.abs() > 2.7 || away.abs() > 1.2 {
                    continue;
                }
                let way = if o.place().x < from.x { -1.0 } else { 1.0 };
                let arm = ARM * b.size();
                let lead = (x - way * arm).clamp(-1.7, 1.7);
                let to = vec3(x - b.off.x, spot.y + o.up - away * steep, 0.35 * b.size()) / b.size();
                all[q.by] = Some(Hand { to, way, far: (q.d.length() / 0.45).min(1.0), lead: vec2(lead, 0.0) });
            }
        }
        for (o, h) in self.ones.iter_mut().zip(all) {
            if let Some(o) = o {
                o.hand = h;
            }
        }
    }
    /// It is let go: that rings, and whoever has drawn at it sits down.
    pub(super) fn lets_go(&mut self, k: usize, side: usize) {
        let now = self.now;
        let Some((p, x)) = self.one(k).and_then(|o| Some((o.pulls[side].take()?, o.place().x))) else { return };
        let far = (p.d.length() / 0.45).min(1.0);
        self.cue(k, Sound::DuangCheek, lerp(1.1, 0.95, far), 0.45 + 0.5 * far, far);
        let by = p.by.min(BOX);
        if far < 0.45 {
            return;
        }
        // (The same words everywhere, although word of it takes a little longer to some.)
        let t = (now / 4000.0) as usize + k;
        self.says(k, words::line("tang.pulled", t), true);
        if by == k {
            return;
        }
        let near = self.one(by).filter(|b| b.hand.is_some()).map(|b| {
            let way = if b.place().x < x { -1.0 } else { 1.0 };
            (b.hand, b.sat) = (None, Some((now, way)));
            b.soft.kick(crate::soft::Node::Belly, vec3(way * 2.0, -1.0, 0.5));
        });
        if near.is_some() {
            self.cue_later(by, Sound::Thud, 1.15, 0.6, 0.24);
            self.later.push((now + 850.0, by, words::line("tang.pulls", t + 3)));
        }
    }
    /// Whoever wants to pinch somebody has to stand on that side of it.
    pub(super) fn comes_near(&mut self, who: usize, side: usize) {
        let Some((me, he)) = self.me.filter(|m| *m != who).and_then(|m| Some((self.ones[m].as_ref()?.at, self.ones[who].as_ref()?.place()))) else { return };
        let way = [1.32, -1.32][side];
        let x = if (0.5..9.5).contains(&(he.x + way)) { he.x + way } else { he.x - way };
        let to = vec2(x, (he.y + 0.08).min(msg::DEEP as f32 * 0.01));
        if me.distance(to) > 0.45 {
            self.walks(to);
        }
    }
}

//! A fitting room: what several deeds have in common, on the duck and in all positions that it gets into. For looking at it in the
//! studio, not part of its life.
//!
//!   studio act fit with=THING+THING...@POSITION
//!
//! THING: tub, lid, skirt, sinks (and how deep), suds; beard, mane, hat, and how much of it there is ("mane:0.5", "hat:grows", "beard:slides",
//! "mane:blown"); strip, card, sheet, door, and what stands on it ("strip:玉米一根"); stamp, belly, foot, sole, smile (and how fresh); above (a height).
//! POSITION: one of `POSITIONS`; without it one after the other, a second each.
use super::ink::{self, Ink, Spot};
use crate::acts::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::mien;
use crate::pose::Pose;
use crate::props::board::{Board, Side, Stuff};
use crate::props::foam::{self, How};
use crate::props::tub::{self, Tub, SKIRT, TUB};
use crate::reach::Reach;
use crate::rig::{Cam, Rig};
use crate::util::{lerp, smooth};
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::PI;

const POSITIONS: [&str; 13] = ["stands", "left", "right", "up", "down", "squashed", "long", "leans", "hops", "roars", "turns", "still", "flips"];

pub struct Fit {
    /// Each with what else was said about it.
    things: Vec<(String, String)>,
    position: Option<String>,
    tub: [OnceCell<Tub>; 2],
    boards: [OnceCell<Board>; 4],
    ink: [OnceCell<Ink>; 5],
    pose: Pose,
    t: f32,
}

impl Fit {
    pub fn new(with: &str) -> Option<Self> {
        let (things, position) = with.split_once('@').map_or((with, None), |(a, b)| (a, Some(b.to_string())));
        if position.as_ref().is_some_and(|p| !POSITIONS.contains(&&p[..])) {
            return None;
        }
        let things = things.split('+').map(|t| t.split_once(':').unwrap_or((t, ""))).map(|(a, b)| (a.to_string(), b.to_string())).collect();
        Some(Fit { things, position, tub: Default::default(), boards: Default::default(), ink: Default::default(), pose: Pose::default(), t: 0.0 })
    }
    fn with(&self, name: &str) -> Option<&str> {
        self.things.iter().find(|t| t.0 == name).map(|t| &t.1[..])
    }
    /// The middle of the foot of the tub, and which way it is turned.
    fn tub(&self, name: &str) -> Affine3A {
        let p = &self.pose;
        let at = Vec3::new(p.at.x, p.at.y.max(0.0), 0.0);
        match name {
            "lid" => {
                let gap = smooth(1.3, 1.5, self.t) * smooth(2.4, 2.2, self.t) * 0.30;
                Affine3A::from_translation(vec3(0.0, 1.98 * p.squash / 0.84, 0.06)) * Affine3A::from_rotation_x(PI - gap * 0.5)
            }
            "skirt" => Affine3A::from_translation(at + Vec3::Y * 0.20) * Affine3A::from_rotation_y(p.yaw) * Affine3A::from_rotation_z(p.roll),
            _ => Affine3A::IDENTITY,
        }
    }
}

/// A figure of foam, as it was asked for.
fn how(with: &str, t: f32) -> How {
    match with {
        "grows" => How { grown: (t / 2.0).min(1.0), ..How::ALL },
        "slides" => How { slid: (t * 0.8).min(1.0), ..How::ALL },
        "blown" => How { askew: 0.45 * (t * 2.0).sin(), ..How::ALL },
        w => How { grown: w.parse().unwrap_or(1.0), ..How::ALL },
    }
}

fn position(p: &mut Pose, name: &str, t: f32) {
    match name {
        "left" => (p.yaw, p.head.y) = (-0.35, -0.45),
        "right" => (p.yaw, p.head.y) = (0.35, 0.45),
        "up" => p.head = vec3(0.35, 0.1, 0.0),
        "down" => p.head = vec3(-0.35, 0.0, 0.05),
        "squashed" => p.squash = 0.80,
        "long" => p.squash = 1.16,
        "leans" => (p.roll, p.head.z) = (0.14, 0.18),
        "hops" => {
            let k = (t * 1.6).fract();
            p.at.y = 1.2 * k * (1.0 - k) * 4.0 * 0.35;
            p.squash = 1.0 + 0.16 * (k * PI).sin() - 0.22 * smooth(0.12, 0.0, k.min(1.0 - k));
        }
        "roars" => {
            mien::HAPPY.on(p, 1.0);
            p.beak = 0.9;
            p.head.x = 0.12;
        }
        "turns" => p.yaw = t * 1.2,
        // On its back, with its soles to us.
        "flips" => (p.pitch, p.pivot, p.at.y) = (1.5, 0.2, 0.45),
        _ => {}
    }
}

impl Act for Fit {
    fn name(&self) -> &'static str {
        "fit"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn room(&self) -> Room {
        Room { left: 1.75, right: 1.75, up: 2.85, down: 0.45 }
    }
    fn reach(&self) -> [Reach; 2] {
        [Reach::default(); 2]
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t = c.t;
        let p = &mut *c.pose;
        (p.curious, p.life) = (0.0, 1.0);
        mien::SMUG.on(p, 1.0);
        let now = self.position.as_deref().unwrap_or(POSITIONS[(c.t as usize) % (POSITIONS.len() - 3)]);
        if now == "still" {
            p.life = 0.0;
        }
        position(p, now, c.t);
        if self.with("tub").is_some() {
            p.squash *= 0.95;
            for w in &mut p.wing {
                (w.raise, w.swing) = (0.9, 0.6);
            }
        }
        if self.with("lid").is_some() {
            p.squash *= 0.84;
        }
        if self.with("skirt").is_some() {
            p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (0.9, 0.6));
        }
        if let Some(deep) = self.with("sinks") {
            let deep = deep.parse().unwrap_or(0.56);
            p.at.y -= deep;
            (p.squash, p.crane.z) = (0.92, -0.10 * smooth(0.3, 0.5, deep));
            p.head.x += 0.16 * smooth(0.3, 0.5, deep);
            p.wing.iter_mut().for_each(|w| w.raise = lerp(1.7, 0.3, smooth(0.3, 0.5, deep)));
        }
        self.pose = *p;
        Flow::Stay
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.with("tub").or(self.with("sinks")).is_some() {
            tub::shade(c, cam, Vec3::ZERO, TUB.foot, 1.0);
        }
        for (board, place, _) in self.things.iter().filter_map(|(name, _)| self.board(name)) {
            board.shade(c, &place, cam);
        }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        for (name, with) in &self.things {
            match &name[..] {
                "tub" | "sinks" => {
                    rig.above(tub::CUT, cam);
                    self.tub[0].get_or_init(|| Tub::new(TUB)).draw(rig, &self.tub(name), true, cam);
                    tub::water(rig, &self.tub(name), &TUB, tub::WATER, cam);
                }
                "lid" => self.tub[0].get_or_init(|| Tub::new(TUB)).draw(rig, &self.tub(name), false, cam),
                "skirt" => self.tub[1].get_or_init(|| Tub::new(SKIRT)).draw(rig, &self.tub(name), true, cam),
                "suds" => foam::suds(rig, &Affine3A::IDENTITY, how(with, self.t).grown, cam),
                "beard" => foam::beard(rig, &how(with, self.t), cam),
                "mane" => foam::mane(rig, &how(with, self.t), cam),
                "hat" => foam::hat(rig, &how(with, self.t), cam),
                "above" => rig.above(with.parse().unwrap_or(0.5), cam),
                "stamp" | "belly" | "foot" | "sole" | "smile" => {
                    let k = ["stamp", "belly", "foot", "sole", "smile"].iter().position(|n| n == name).unwrap_or(0);
                    let spot = [Spot::FOREHEAD, Spot::BELLY, Spot::FEET[0], Spot::SOLES[1], Spot::BELLY][k];
                    let ink = self.ink[k].get_or_init(|| if k < 4 { Ink::stamp(rig, &spot, [0.10, -0.12][k % 2]) } else { Ink::smile(rig) });
                    let pen = if k < 4 { spot.pen() } else { ink::CRAYON };
                    ink.show(rig, cam, &ink::Pen { fresh: with.parse().unwrap_or(1.0), ..pen }, &|_, _| Vec2::ZERO);
                }
                _ => self.hangs(name, with, rig, cam),
            }
        }
    }
}

/// Boards: how large, how large the letters are, where the foot is, how far it leans back, and what stands on it if nobody says.
const BOARDS: [(&str, Vec2, f32, Vec3, f32, &str); 4] = [
    ("strip", vec2(1.16, 0.46), 0.22, vec3(0.0, 0.30, 1.06), 0.227, "今天不洗澡"),
    ("card", vec2(1.10, 0.48), 0.15, vec3(1.05, 0.75, 0.55), 0.0, "推开窗户\n就看见我了"),
    ("door", vec2(0.62, 0.30), 0.15, vec3(-1.10, 1.30, 0.40), 0.0, "营业中"),
    ("sheet", vec2(0.95, 1.05), 0.15, vec3(1.15, 0.0, 0.40), 0.15, ""),
];

impl Fit {
    /// The board of that name, where it is, and which of them it is.
    fn board(&self, name: &str) -> Option<(&Board, Affine3A, usize)> {
        let k = BOARDS.iter().position(|b| b.0 == name)?;
        let (_, size, _, at, back, _) = BOARDS[k];
        let turn = if name == "door" { Affine3A::from_rotation_y((self.t - 1.0).max(0.0) * 1.2) } else { Affine3A::IDENTITY };
        let place = Affine3A::from_translation(at) * Affine3A::from_rotation_x(-back) * turn;
        Some((self.boards[k].get_or_init(|| Board::new(size, 0.0, Stuff::Paper)), place, k))
    }
    fn hangs(&self, name: &str, with: &str, rig: &mut Rig, cam: &Cam) {
        let Some((board, place, k)) = self.board(name) else { return };
        let (_, size, high, _, _, words) = BOARDS[k];
        let words = if with.is_empty() { words } else { with };
        let stamped = |c: &mut Canvas, fine: f32| {
            let mid = vec2(c.w as f32, c.h as f32) * 0.5;
            crate::props::board::write(c, mid, high * fine, words, Stuff::Paper);
            ink::stamp_on(c, mid + vec2(0.36 * size.x, 0.10 * size.y) * fine, fine, 0.12);
        };
        let front = if name == "sheet" { Side::Drawn("a stamp", &stamped) } else { Side::Words(words, high) };
        board.draw(rig, &place, front, Side::Words("休息中", high), cam);
    }
}

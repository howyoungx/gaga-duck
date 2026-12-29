//! The face on its belly: two eyes that the crayon has dotted there by itself, whatever people have drawn below them, and the mouth that
//! is found in that. Every line is a row of dots of its skin (ink.rs), so all of this goes where the flesh goes.
use crate::acts::keys::osc;
use crate::acts::together::ink::{laid, Ink, Pen, Spot, CRAYON};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Around, Cam, Dot, Paint, Part, Rig};
use crate::util::lerp;
use glam::{vec2, Vec2, Vec3};
use std::cell::Cell;

/// What it looks like in this moment.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// How far its mouth is open, 0 to 1; and how far something presses it together to a small ring.
    pub open: f32,
    pub ring: f32,
    /// Its mouth has slipped away from where it was drawn: so far to the right, and up.
    pub slips: Vec2,
    /// Somebody presses its belly in: where its lips are now the skin goes another way than where they were drawn.
    pub pressed: bool,
    /// 1: its eyes are shut, as in a blink; and shut like those of somebody who sleeps.
    pub shut: f32,
    pub sleeps: f32,
    /// 1: they are rings, and it stares.
    pub stares: f32,
    /// Its eyes have gone to the right (1) or to the left (-1).
    pub glance: f32,
    /// 1: as it has been drawn; down to 0 it pales.
    pub fresh: f32,
}
impl Default for Look {
    fn default() -> Self {
        Look { open: 0.0, ring: 0.0, slips: Vec2::ZERO, pressed: false, shut: 0.0, sleeps: 0.0, stares: 0.0, glance: 0.0, fresh: 1.0 }
    }
}

/// Where something is on the duck at rest, seen from the front: its middle, and half of how wide and how high it is.
#[derive(Clone, Copy, Debug, Default)]
struct Field {
    mid: Vec2,
    half: Vec2,
}
impl Field {
    fn of<'a>(rig: &Rig, dots: impl Iterator<Item = &'a Dot>) -> Self {
        let (low, high) = dots.map(|d| rig.lies(d).truncate()).fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(p), h.max(p)));
        if low.x > high.x { Field::default() } else { Field { mid: (low + high) * 0.5, half: (high - low) * 0.5 } }
    }
}

/// The two eyes at rest: as in `Ink::smile`, for that is what is left of all this after a new start.
pub const EYES: [Vec2; 2] = [vec2(-0.20, 0.59), vec2(0.20, 0.59)];
/// There a third one gets when it draws without looking.
const HIP: Vec2 = vec2(0.39, 0.33);
/// A mouth is at least so many times as wide as it is high; and so many times if it is a simple bow, as deep smiles are.
const WIDE: f32 = 2.0;
const DEEP: f32 = 1.2;
/// How far its two lips go apart (duck units), and how often a second when it speaks.
const GAPE: f32 = 0.13;
pub const SPEAKS: f32 = 3.0;
/// How far its eyes go when it looks to one side.
const GLANCE: f32 = 0.060;
/// And so much higher a drawing gets that has no mouth.
const JUMPS: f32 = 0.55;
/// How high the middle of `Spot::BELLY` is.
const MIDDLE: f32 = 0.44;
/// What is seen between them.
const INSIDE: u32 = 0xA9604F;

#[derive(Clone, Default)]
pub struct Face {
    /// `Ink::smile`: the first two of its lines are the eyes.
    smile: Ink,
    /// How much of each eye is there, 0 to 1.
    pub eyes: [f32; 2],
    /// What people have drawn, or it itself when nobody did.
    pub lines: Ink,
    /// The feet it has added to that; and a third eye: open (one dot of ink), and what is seen of it when it is shut.
    pub feet: Ink,
    third: Ink,
    /// The colours of the lines, in turns: with a crayon that has two ends there are two.
    pub wax: [u32; 2],
    /// Its eyes have fallen shut, and stay so until somebody touches the duck.
    pub asleep: Cell<bool>,
    /// The act that has made it has shown it until now, and like this: whoever shows it next (after.rs) does not let it come, it is there.
    pub handed: Cell<Option<Look>>,
    /// And it was not done with what it had to say there.
    pub cut: Cell<bool>,
    /// How often it has put in a word since then.
    pub words: Cell<u32>,
    /// Which of the lines is the mouth, and where; which of the others hang on it, a tongue or a beard, and where those are; and where all
    /// of them are.
    mouth: Option<(usize, Field)>,
    hang: Vec<(usize, Field)>,
    all: Field,
    /// There is no mouth, and nothing else that could speak: dots, brows and whiskers do not do. A fish does.
    pub dumb: bool,
}

impl Face {
    /// Only the skin so far.
    pub fn new(rig: &Rig, wax: [u32; 2]) -> Self {
        Face { smile: Ink::smile(rig), wax, ..Face::default() }
    }
    /// These lines and nothing else, no eyes either.
    pub fn of(lines: Vec<Vec<Dot>>, wax: [u32; 2]) -> Self {
        Face { lines: Ink::of(lines), wax, ..Face::default() }
    }
    /// Two dots and a bow: nobody has drawn that.
    pub fn plain(rig: &Rig) -> Self {
        let mut f = Face::new(rig, [CRAYON.colour; 2]);
        f.eyes = [1.0; 2];
        f.lines = Ink::of(f.smile.rows()[2..].to_vec());
        f.read(rig);
        f
    }
    /// The bow alone, from its left end to its right one.
    pub fn bow(&self) -> &[Dot] {
        self.smile.rows().get(2).map_or(&[][..], |r| &r[..])
    }
    /// From there to its middle, in short pieces: that is what the crayon begins.
    pub fn begun(&self) -> Vec<Dot> {
        let bow = self.bow();
        bow[..bow.len().div_ceil(2)].to_vec()
    }
    /// All is drawn: which of it is a mouth? A line below the eyes that is much wider than it is high, or a bow, and has two ends: what comes
    /// back to its beginning is a ring or a fish. None that another line goes down through is one: that is the bar of a letter. (A beard is
    /// shorter than that.) Are there several, it is the lowest that goes across the middle: whiskers are at the sides, and a tongue hangs
    /// on another one.
    pub fn read(&mut self, rig: &Rig) {
        self.finds(rig, false);
    }
    /// Somebody has added a line to a face that speaks already: its mouth is the one that it has, whatever that line looks like. (Has it
    /// none, all of it speaks, and that line with it.)
    pub fn read_on(&mut self, rig: &Rig) {
        self.finds(rig, !self.dumb);
    }
    fn finds(&mut self, rig: &Rig, same: bool) {
        struct Line {
            k: usize,
            f: Field,
            /// Its middle on the way from one end to the other hangs so far below them.
            hangs: f32,
            ends: bool,
        }
        impl Line {
            fn low(&self) -> f32 {
                self.f.mid.y - self.f.half.y
            }
        }
        let lines: Vec<Line> = self.lines.rows().iter().enumerate().filter(|(_, l)| l.len() >= 3).map(|(k, l)| {
            let f = Field::of(rig, l.iter());
            let [from, mid, to] = [0, l.len() / 2, l.len() - 1].map(|i| rig.lies(&l[i]).truncate());
            Line { k, f, hangs: (from.y + to.y) * 0.5 - mid.y, ends: from.distance(to) > f.half.max_element() }
        }).collect();
        let mouth = |m: &&Line| {
            let wide = if m.hangs.abs() > 1.5 * m.f.half.y { DEEP } else { WIDE };
            let through = |l: &Line| {
                let there = (l.f.mid.x - m.f.mid.x).abs() < m.f.half.x + 0.06 && l.f.mid.y + l.f.half.y > m.low() - 0.02;
                l.ends && there && l.low() < m.low() - (0.6 * m.f.half.x).max(0.05)
            };
            m.ends && m.f.half.x >= wide * m.f.half.y && m.f.half.x > 0.04 && m.f.mid.y < EYES[0].y - 0.05 && !lines.iter().any(through)
        };
        // How high the line `m` is just above or below another one, if it goes on there.
        let over = |l: &Line, m: &Line| {
            let at = self.lines.rows()[m.k].iter().map(|d| rig.lies(d)).min_by(|a, b| (a.x - l.f.mid.x).abs().total_cmp(&(b.x - l.f.mid.x).abs()))?;
            ((at.x - l.f.mid.x).abs() < 0.03).then_some(at.y)
        };
        let tongue = |t: &Line, m: &Line| t.f.half.x < 0.6 * m.f.half.x && over(t, m).is_some_and(|y| t.f.mid.y + t.f.half.y > y - 0.04);
        // (How far it goes across the middle; from there on only its height counts.)
        let across = |l: &Line| (l.f.half.x + 0.03 - l.f.mid.x.abs()).min(0.0);
        let better = |a: &&&Line, b: &&&Line| across(a).total_cmp(&across(b)).then(b.f.mid.y.total_cmp(&a.f.mid.y));
        let all: Vec<&Line> = lines.iter().filter(mouth).collect();
        let mouth = match same {
            true => self.mouth.and_then(|m| lines.iter().find(|l| l.k == m.0)),
            false => all.iter().filter(|t| !all.iter().any(|m| tongue(t, m))).max_by(better).copied(),
        };
        let hang = mouth.map_or(Vec::new(), |m| lines.iter().filter(|l| l.k != m.k && over(l, m).is_some_and(|y| l.f.mid.y < y)).map(|l| (l.k, l.f)).collect());
        (self.mouth, self.hang) = (mouth.map(|l| (l.k, l.f)), hang);
        self.all = Field::of(rig, self.lines.rows().iter().flatten());
        self.dumb = !same && mouth.is_none() && !lines.iter().any(|l| l.f.half.max_element() > 0.06 && l.f.mid.x.abs() < 0.22 && l.f.mid.y < EYES[0].y - 0.05);
    }
    /// The mouth that it draws itself, without looking, dot by dot from its left end on.
    pub fn crooked(rig: &Rig) -> Vec<Dot> {
        let at = |u: f32| vec2(lerp(-0.09, 0.29, u), 0.28 - MIDDLE + 0.13 * u + 0.030 * osc(u, 1.5));
        laid(rig, &Spot::BELLY, &(0..=30).map(|i| at(i as f32 / 30.0)).collect::<Vec<_>>())
    }
    /// Where two small feet go, the left one first: under all that has been drawn. It wants to go somewhere.
    pub fn walks(&self, rig: &Rig) -> [Vec<Dot>; 2] {
        let low = (self.all.mid.y - self.all.half.y).clamp(0.24, 0.42) - MIDDLE;
        let foot = |s: f32| {
            let x = self.all.mid.x.clamp(-0.2, 0.2) + s * 0.075;
            laid(rig, &Spot::BELLY, &[vec2(x, low - 0.005), vec2(x, low - 0.075), vec2(x + s * 0.055, low - 0.08)])
        };
        [-1.0, 1.0].map(foot)
    }
    /// The dot of its skin where that is.
    pub fn hip(rig: &Rig) -> Dot {
        front(rig, HIP)
    }
    /// One eye more, on this dot, where none belongs.
    pub fn squints(&mut self, rig: &Rig, on: &Dot) {
        let at = rig.lies(on).truncate();
        self.third = Ink::of(vec![vec![*on], (0..=4).map(|i| front(rig, at + vec2(0.020 * i as f32 - 0.040, 0.0))).collect()]);
    }
    /// Where an eye is: a dot of the skin there.
    pub fn eye(&self, k: usize) -> Option<Dot> {
        self.smile.rows().get(k)?.first().copied()
    }
    /// How high on its belly that is which speaks (at rest). What is far up or far down no wing gets at.
    pub fn high(&self) -> f32 {
        self.mouth.map_or(self.all, |m| m.1).mid.y.clamp(0.22, 0.42)
    }
    /// Where that is which speaks: its middle, and half of its size (at rest).
    pub fn speaker(&self) -> [Vec2; 2] {
        let f = self.mouth.map_or(self.all, |m| m.1);
        [f.mid, f.half]
    }
    /// There is a mouth in what was drawn.
    pub fn has_mouth(&self) -> bool {
        self.mouth.is_some()
    }
    /// How much has been drawn into it by now, whoever has done that: when this changes there is something new.
    pub fn dots(&self) -> usize {
        [&self.lines, &self.feet, &self.third].iter().map(|l| l.dots()).sum()
    }

    /// Puts it into the picture.
    pub fn show(&self, rig: &mut Rig, cam: &Cam, look: &Look) {
        let pen = |k: usize| Pen { colour: self.wax[k % 2], fresh: look.fresh, ..CRAYON };
        // The eyes: a ring of dots each, and the pen is wide enough to fill it. Shut it is a short line, asleep a bow. When it stares the ring
        // is so wide that one sees it is one, with a dot in its middle.
        let (lid, stares) = (look.shut.max(look.sleeps), look.stares);
        self.smile.paint(rig, cam, &|k| (k < 2 && self.eyes[k] > 0.0).then(|| Pen { wide: lerp(lerp(1.36, 0.92, lid) * self.eyes[k], 0.70, stares) * CRAYON.wide, ..pen(0) }), &|k, at| {
            let by = at.truncate() - EYES[k];
            let turn = by.normalize_or_zero();
            let (line, bow) = (vec2(turn.x * 0.040, 0.0), vec2(turn.x * 0.078, 0.026 - 0.052 * (1.0 - turn.x * turn.x)));
            (by * lerp(0.6 * self.eyes[k], 3.3, stares)).lerp(line, look.shut).lerp(bow, look.sleeps) - by + vec2(GLANCE * look.glance, 0.0)
        });
        self.smile.paint(rig, cam, &|k| (k < 2 && stares > 0.0).then(|| Pen { wide: 0.95 * CRAYON.wide, ..pen(0) }), &|k, at| (at.truncate() - EYES[k]) * -0.75);
        self.third.paint(rig, cam, &|k| (k == usize::from(lid > 0.5)).then(|| Pen { wide: [2.8, 0.92][k] * CRAYON.wide, ..pen(0) }), &|_, _| Vec2::ZERO);
        let Some((mouth, f)) = self.mouth else {
            // Nothing in it is a mouth: then all of it speaks, and jumps up from its lower edge. (But not into the eyes.)
            let (open, ring) = (look.open * (1.0 - look.ring), look.ring);
            let to = (EYES[0].y - 0.03 - self.all.mid.y - self.all.half.y).clamp(0.05, 0.14);
            let up = JUMPS.min(to / (2.0 * self.all.half.y).max(0.05));
            let by = |_: usize, at: Vec3| {
                let q = at.truncate() - (self.all.mid - vec2(0.0, self.all.half.y));
                q * vec2(-0.16 * open - 0.30 * ring, up * open - 0.22 * ring) + look.slips
            };
            self.lines.paint(rig, cam, &|k| Some(pen(k)), &by);
            self.feet.paint(rig, cam, &|_| Some(pen(0)), &by);
            return;
        };
        let (open, ring, slips) = (look.open.max(0.85 * look.ring), look.ring, look.slips);
        // How far a lip is out of its place: `up` 1 the upper one, -1 the lower one.
        let lip = move |at: Vec3, up: f32| {
            let q = at.truncate() - f.mid;
            let u = (q.x / f.half.x.max(0.01)).clamp(-1.0, 1.0);
            // The corners of a mouth stay where they are; a small ring is round.
            let arch = (1.0 - u * u) * (1.0 - ring) + (1.0 - u * u).sqrt() * ring;
            let gape = GAPE.min(0.75 * f.half.x) * open * if up > 0.0 { 0.30 } else { 0.70 };
            vec2(-0.66 * ring * q.x, up * arch * gape - q.y * ring * 0.9) + slips
        };
        let row = &self.lines.rows()[mouth];
        let opens = open > 0.03;
        // (What hangs on it goes with the lower lip, in one piece. So do its feet.)
        let below = |x: f32| lip(vec2(x, f.mid.y).extend(0.0), -1.0);
        let hangs = |k: usize| self.hang.iter().find(|h| h.0 == k).map_or(Vec2::ZERO, |h| below(h.1.mid.x));
        let upper = |k: usize, at: Vec3| if k == mouth { lip(at, 1.0) } else { hangs(k) };
        let lower = |k: usize, at: Vec3| if k == mouth { lip(at, -1.0) } else { Vec2::ZERO };
        let (feet, still) = (|_: usize, _: Vec3| below(self.all.mid.x), |_: usize, _: Vec3| Vec2::ZERO);
        if look.pressed {
            let [above, under] = [laid_on(rig, &self.lines, &upper), if opens { laid_on(rig, &self.lines, &lower) } else { Ink::default() }];
            if opens && look.fresh > 0.0 {
                inside(rig, cam, row, look.fresh, &lip, Some([&above.rows()[mouth], &under.rows()[mouth]]));
            }
            above.paint(rig, cam, &|k| Some(pen(k)), &still);
            under.paint(rig, cam, &|k| (k == mouth).then(|| pen(k)), &still);
            laid_on(rig, &self.feet, &feet).paint(rig, cam, &|_| Some(pen(0)), &still);
            return;
        }
        if opens && look.fresh > 0.0 {
            inside(rig, cam, row, look.fresh, &lip, None);
        }
        self.lines.paint(rig, cam, &|k| Some(pen(k)), &upper);
        if opens {
            self.lines.paint(rig, cam, &|k| (k == mouth).then(|| pen(k)), &lower);
        }
        self.feet.paint(rig, cam, &|_| Some(pen(0)), &feet);
    }
    /// What has been put there after so many lines is no longer in this. Gives that, as it looks, to let it pale.
    pub fn cuts(&mut self, after: usize) -> Face {
        let mut all = self.lines.rows().to_vec();
        let last = all.split_off(after.min(all.len()));
        self.lines = Ink::of(all);
        let [a, b] = self.wax;
        Face::of(last, if after % 2 == 0 { [a, b] } else { [b, a] })
    }
    /// The same when somebody has taken the crayon while it drew by itself: the third eye goes as well.
    pub fn gives_way(&mut self, after: usize) -> Face {
        Face { third: std::mem::take(&mut self.third), ..self.cuts(after) }
    }
    /// Only those of its lines that have come after so many: all else is drawn by somebody else now.
    pub fn show_rest(&self, rig: &mut Rig, cam: &Cam, after: usize, fresh: f32) {
        self.lines.paint(rig, cam, &|k| (k >= after).then(|| Pen { colour: self.wax[k % 2], fresh, ..CRAYON }), &|_, _| Vec2::ZERO);
    }
}

/// The dot of its skin that is seen there from the front, on the duck at rest. (`laid` is made for the middle of its belly: its hips, and
/// where it goes under, are steep.)
fn front(rig: &Rig, p: Vec2) -> Dot {
    let (mut from, mut dot) = (p.extend(0.9), rig.near(Part::Skin, p.extend(0.9)));
    for _ in 0..12 {
        from += (p - rig.lies(&dot).truncate()).extend(0.0);
        dot = rig.near(Part::Skin, from);
    }
    dot
}

/// What is seen between two lips. `lips`: where the two of them are on the skin when somebody presses it (`laid_on`): in a dent this goes down
/// with them, and is not a flat piece from the one to the other.
fn inside(rig: &mut Rig, cam: &Cam, row: &[Dot], fresh: f32, lip: &dyn Fn(Vec3, f32) -> Vec2, lips: Option<[&[Dot]; 2]>) {
    if row.iter().any(|d| !rig.shows(d)) {
        return;
    }
    let mut m = Mesh::default();
    let colour = hex(INSIDE);
    let here = lips.map(|l| around(rig, l.iter().flat_map(|l| l.iter()).map(|d| rig.lies(d))));
    // (There every other dot will do: its edges are under the lines.)
    let (rows, every) = if lips.is_some() { (5, 2) } else { (2, 1) };
    let last = row.len().saturating_sub(1);
    let across: Vec<usize> = (0..last).step_by(every).chain([last]).filter(|i| *i < row.len()).collect();
    for &n in &across {
        let d = &row[n];
        let ((at, out), rest) = (rig.stands(d, cam), rig.lies(d));
        let right = Vec3::Y.cross(out).normalize_or(Vec3::X);
        let col = rig.hue(d).lerp(colour, fresh.min(1.0));
        for i in 0..rows {
            let k = i as f32 / (rows - 1) as f32;
            let (pos, out) = match (&here, lips) {
                (Some(here), Some([a, b])) => {
                    let dot = match i {
                        0 => a[n],
                        i if i + 1 == rows => b[n],
                        _ => rig.near_in(here, rig.lies(&a[n]).lerp(rig.lies(&b[n]), k)),
                    };
                    let (at, out) = rig.stands(&dot, cam);
                    (at + out * 0.004, out)
                }
                _ => {
                    let by = lip(rest, 1.0).lerp(lip(rest, -1.0), k);
                    (at + out * 0.004 + right * by.x + out.cross(right) * by.y, out)
                }
            };
            m.pos.push(pos);
            m.nrm.push(out);
            m.col.push(col);
        }
    }
    // (Whoever draws may go from left to right, or back: both sides of it are seen.)
    let next = rows as u32;
    for n in (0..across.len().saturating_sub(1) as u32).flat_map(|i| (0..next - 1).map(move |k| next * i + k)) {
        m.idx.extend([n, n + 1, n + next + 1, n, n + next + 1, n + next, n, n + next + 1, n + 1, n, n + next, n + next + 1]);
    }
    if !m.idx.is_empty() {
        rig.stick(m, Paint::GENTLE, cam);
    }
}

/// These lines with every dot so far to the right and up from where it was drawn (`Ink::paint`), on the skin that is there: in a dent they go
/// down with that. (Else they are drawn as if the skin were flat from the one place to the other. That will do as long as nobody presses it.)
fn laid_on(rig: &Rig, ink: &Ink, by: &dyn Fn(usize, Vec3) -> Vec2) -> Ink {
    Ink::of(ink.rows().iter().enumerate().map(|(k, line)| {
        let to: Vec<(Vec3, Vec2)> = line.iter().map(|d| rig.lies(d)).map(|at| (at, by(k, at))).collect();
        if to.iter().all(|t| t.1 == Vec2::ZERO) {
            return line.clone();
        }
        let here = around(rig, to.iter().map(|t| t.0 + t.1.extend(0.0)));
        to.iter().map(|t| rig.near_in(&here, t.0 + t.1.extend(0.0))).collect()
    }).collect())
}
/// The skin around these places: as much of it as is needed to find any place between them on it.
fn around(rig: &Rig, to: impl Iterator<Item = Vec3> + Clone) -> Around {
    let n = to.clone().count().max(1) as f32;
    let mid = to.clone().sum::<Vec3>() / n;
    rig.around(Part::Skin, mid, to.map(|p| p.distance(mid)).fold(0.0, f32::max) + 0.18)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::Pose;
    use crate::soft::Soft;

    fn standing() -> (Rig, Cam) {
        let cam = Cam::new(170.0, 300.0, 100.0, crate::rig::TILT);
        let mut rig = Rig::new();
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        (rig, cam)
    }

    /// Whatever else people draw into a face, its mouth is what they have drawn as one; and writing has none.
    #[test]
    fn its_mouth_is_found() {
        let (rig, _) = standing();
        // (On its belly at rest, up from its feet; as close to one another as a hand leaves the dots.)
        let line = |l: &[[f32; 2]]| -> Vec<Dot> {
            let on = |w: &[[f32; 2]]| {
                let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
                let n = (a.distance(b) / 0.03).ceil() as usize;
                (0..=n).map(|i| front(&rig, a.lerp(b, i as f32 / n as f32))).collect::<Vec<_>>()
            };
            l.windows(2).flat_map(on).collect()
        };
        let bow = |x: f32, y: f32, half: f32, deep: f32| line(&(0..=10).map(|i| i as f32 / 5.0 - 1.0).map(|u| [x + u * half, y - deep * (1.0 - u * u)]).collect::<Vec<_>>());
        let ring = |x: f32, y: f32, r: f32| line(&(0..=12).map(|i| Vec2::from_angle(i as f32 / 12.0 * std::f32::consts::TAU) * r).map(|p| [x + p.x, y + p.y]).collect::<Vec<_>>());
        let smile = || bow(0.02, 0.36, 0.24, 0.12);
        let whiskers = || [[-0.44, 0.36, -0.30, 0.33], [-0.44, 0.24, -0.30, 0.27], [0.30, 0.33, 0.44, 0.36], [0.30, 0.25, 0.44, 0.22]].map(|w| line(&[[w[0], w[1]], [w[2], w[3]]]));
        let with = |first: Vec<Dot>, more: Vec<Vec<Dot>>| [vec![first], more].concat();
        let faces = [
            ("a smile", with(smile(), vec![])),
            ("a small one, askew", with(line(&[[0.08, 0.30], [0.16, 0.27], [0.27, 0.31]]), vec![])),
            ("a deep one", with(bow(0.0, 0.44, 0.17, 0.24), vec![])),
            ("a sad one", with(bow(0.0, 0.22, 0.18, -0.12), vec![])),
            ("with whiskers", with(smile(), whiskers().to_vec())),
            ("with a tongue", with(smile(), vec![line(&[[-0.04, 0.25], [-0.04, 0.17], [0.0, 0.14], [0.05, 0.17], [0.05, 0.25]])])),
            ("with a broad one", with(smile(), vec![bow(0.03, 0.25, 0.09, 0.09)])),
            ("of two lips", with(bow(0.0, 0.36, 0.22, 0.16), vec![line(&[[-0.22, 0.36], [0.22, 0.36]])])),
            ("with a beard", with(smile(), [-0.12, -0.06, 0.0, 0.06, 0.12].map(|x| line(&[[x, 0.22], [x, 0.13]])).to_vec())),
            ("below a moustache", with(bow(0.0, 0.26, 0.10, 0.04), vec![bow(0.0, 0.36, 0.28, -0.08)])),
            ("with cheeks and brows", with(smile(), vec![ring(-0.36, 0.40, 0.05), ring(0.36, 0.40, 0.05), line(&[[-0.28, 0.68], [-0.12, 0.70]]), line(&[[0.12, 0.70], [0.28, 0.68]])])),
        ];
        let of = |lines: Vec<Vec<Dot>>| {
            let mut f = Face::new(&rig, [CRAYON.colour; 2]);
            f.lines = Ink::of(lines);
            f.read(&rig);
            f.mouth.map(|m| m.0)
        };
        for (what, lines) in faces {
            // (Whichever of them was drawn first.)
            let n = lines.len();
            for turn in 0..n {
                let mut all = lines.clone();
                all.rotate_left(turn);
                assert_eq!(of(all), Some((n - turn) % n), "{what}, {turn}");
            }
        }
        let bar = |y: f32, half: f32| line(&[[-half, y], [half, y]]);
        let none = [
            ("a ring", vec![ring(0.0, 0.30, 0.13)]),
            ("brows", vec![line(&[[-0.28, 0.68], [-0.12, 0.70]]), line(&[[0.12, 0.70], [0.28, 0.68]])]),
            ("T", vec![bar(0.46, 0.13), line(&[[0.0, 0.46], [0.0, 0.18]])]),
            ("H", vec![line(&[[-0.14, 0.46], [-0.14, 0.18]]), line(&[[0.14, 0.46], [0.14, 0.18]]), bar(0.32, 0.14)]),
            ("A", vec![line(&[[-0.14, 0.18], [0.0, 0.46], [0.14, 0.18]]), bar(0.30, 0.08)]),
            ("V", vec![line(&[[-0.14, 0.46], [0.0, 0.16], [0.14, 0.46]])]),
            ("a one", vec![line(&[[0.0, 0.46], [0.0, 0.18]])]),
        ];
        for (what, lines) in none {
            assert_eq!(of(lines), None, "{what}");
        }
    }

    /// All three eyes are dots of the same size, and the third is on its hip.
    #[test]
    fn its_eyes_are_round() {
        let (rig, _) = standing();
        let mut f = Face::new(&rig, [CRAYON.colour; 2]);
        f.squints(&rig, &Face::hip(&rig));
        for k in 0..2 {
            let far: Vec<f32> = f.smile.rows()[k].iter().map(|d| rig.lies(d).truncate().distance(EYES[k])).collect();
            assert!(far.iter().all(|r| (0.015..0.030).contains(r)), "{k}: {far:.3?}");
        }
        assert!(rig.lies(&f.third.rows()[0][0]).truncate().distance(HIP) < 0.004);
        let shut: Vec<Vec2> = f.third.rows()[1].iter().map(|d| rig.lies(d).truncate()).collect();
        assert!(shut.iter().all(|p| (p.y - HIP.y).abs() < 0.008) && shut[4].x - shut[0].x > 0.07, "{shut:?}");
    }
}

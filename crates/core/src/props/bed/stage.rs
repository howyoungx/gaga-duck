//! The bed as a stage: it falls down there and is put away again, somebody climbs in and out, a cap flies about.
//! (`Kit::draw` is for the long hours in between.)
use super::*;

/// How far the scene reaches around the bed's middle, in duck units: rug, shadow, and the sleeper's cap on top.
pub fn reach() -> crate::acts::Room {
    let (half, mid) = (bits::rug_half(), bits::rug_mid());
    crate::acts::Room { left: half.x - mid.x + 0.09, right: half.x + mid.x + 0.09, up: 2.05, down: (half.y + mid.z) * tilt().sin() + 0.12 }
}
/// Pillow and face: on a screen too small for all of the bed, these have to be there. Left and right of its middle.
pub const FACE: [f32; 2] = [1.38, 0.66];
/// How much further down the skull has to be left out than the cap has been pulled: it grows wider there. (More if hair
/// shows between cap and brim, less if there is a gap.)
const SINKS: f32 = 1.20;
/// Its curl stands up so high: a cap that has come off less than that still covers it.
const CURL: f32 = 0.36;
/// Where the lamp is for a cap that is not in bed: on the stage, from the cap; there is another x for a lamp that is not to
/// the left of it.
const BESIDE_IT: Vec3 = Vec3::new(-0.75, 0.35, 1.05);

/// What falls down and is put away by itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Piece {
    Frame = 0,
    Mattress,
    Pillow,
    Quilt,
    Lamp,
    Rug,
}
pub const PIECES: [Piece; 6] = [Piece::Frame, Piece::Mattress, Piece::Pillow, Piece::Quilt, Piece::Lamp, Piece::Rug];

fn piece(t: &Thing) -> usize {
    (match t.name {
        "mattress" => Piece::Mattress,
        "pillow" => Piece::Pillow,
        "quilt" => Piece::Quilt,
        "lamp" | "stool" => Piece::Lamp,
        "rug" => Piece::Rug,
        _ => Piece::Frame,
    }) as usize
}

/// Where the nightcap is. Its own axes: those of the hook on top of the duck's head.
#[derive(Clone, Copy, Debug)]
pub enum Cap {
    None,
    /// On its head, moved so from where it belongs.
    On(Affine3A),
    /// Somewhere around the duck: from its own axes to the stage.
    Near(Affine3A),
    /// In the bed: from its own axes to the bed's.
    Bed(Affine3A),
}

/// Moves while somebody gets in and out: it is in every picture, and not on the photograph.
pub fn moves(t: &Thing) -> bool {
    matches!(t.name, "mattress" | "rail" | "slippers")
}

/// How things stand while it is not simply asleep.
#[derive(Clone, Debug)]
pub struct Stage {
    /// Where the bed's middle is seen from the spot the duck stands on: duck units, to the right and down.
    pub off: Vec2,
    pub tilt: f32,
    /// How every piece is moved from its place (bed axes; see `Piece`). None: they all stand where they belong.
    pub loose: Option<[Affine3A; PIECES.len()]>,
    /// The two slippers, moved from their places in the same way; None: there are none yet.
    pub slippers: Option<[Affine3A; 2]>,
    pub cap: Cap,
    /// How much of a body there is under the quilt, and of a head on the pillow: 0 to 1.
    pub body: f32,
    pub head: f32,
    /// How much of the lamp's glow is in the air, 0 to 1.
    pub glow: f32,
}

impl Default for Stage {
    fn default() -> Self {
        Stage { off: Vec2::ZERO, tilt: tilt(), loose: None, slippers: None, cap: Cap::None, body: 0.0, head: 0.0, glow: 1.0 }
    }
}

impl Stage {
    /// The bed's camera, made from the duck's: it stands elsewhere, and further back.
    pub fn cam(&self, duck: &Cam) -> Cam {
        let (sin, cos) = self.tilt.sin_cos();
        let mut c = Cam::new(duck.x + self.off.x * duck.unit, duck.y + self.off.y * duck.unit, duck.unit, self.tilt);
        c.near = self.off.y * cos / sin.max(0.05);
        c
    }
    /// From the duck's stage to the bed's axes. (The duck stands beside it on the floor.)
    pub fn home(&self) -> Affine3A {
        place().inverse() * Affine3A::from_translation(Vec3::new(-self.off.x, 0.0, -self.off.y / self.tilt.sin().max(0.05)))
    }
}

/// From a place on the floor beside the bed (bed axes) to where it is seen: right and down from the bed's middle.
pub fn seen_at(p: Vec3) -> Vec2 {
    let q = place().transform_point3(p);
    Vec2::new(q.x, q.z * tilt().sin() - q.y * tilt().cos())
}

/// The camera of the photographs: the bed stands on whole pixels, whatever is left over from the duck's steps; and our look down on it is as
/// good as settled.
fn stands(bed: &Cam) -> Cam {
    Cam::new((bed.x - 0.5).round() + 0.5, (bed.y - 0.5).round() + 0.5, bed.unit, tilt())
}

/// How far the lamp is on the right of whoever stands there (`off`: see `Stage`): 1, or 0, or on its way from one side to the other.
fn right_of(off: Vec2) -> f32 {
    step(smooth(-0.1, 0.8, seen_at(bits::stand()).x + off.x))
}

/// Made when it is first needed.
pub struct Extra {
    /// The duck: the triangles that are always seen, its feet, those of the skull with their heights, and its curl. What is in
    /// the cap or under the quilt is not drawn, so it cannot come through.
    whole: Vec<u32>,
    feet: Vec<u32>,
    skull: Vec<(u32, f32)>,
    curl: Vec<u32>,
    top: f32,
    /// The pillow while no head lies on it; the rug while no slippers stand there.
    risen: Vec<Thing>,
    pub(super) rug: Thing,
    /// The inside of the cap: seen only when that is not on a head.
    lining: Option<Thing>,
    pub(super) shot: RefCell<Option<Shot>>,
    /// The light on the duck while the lamp is to its right.
    pub(super) right: RefCell<Both<Rc<[Ball; 3]>>>,
    /// The colours of all that flies about in each light, one thing after the other: only if the lamp goes on while it does.
    pub(super) dyes: RefCell<Vec<[Vec<Vec3>; LITS]>>,
}

impl Kit {
    fn extra(&self, rig: &Rig) -> &Extra {
        self.extra.get_or_init(|| {
            let top = rig.hook_rest(Hook::Crown).y;
            let (mut whole, mut feet, mut skull, mut curl, mut base) = (vec![], vec![], vec![], vec![], 0);
            for part in [Part::Skin, Part::BeakTop, Part::BeakLow, Part::WingL, Part::WingR, Part::FootL, Part::FootR, Part::Tuft] {
                let m = rig.flesh(part);
                for (k, t) in (base..).zip(m.idx.chunks_exact(3)) {
                    let y = t.iter().map(|i| m.pos[*i as usize].y).sum::<f32>() / 3.0;
                    match part {
                        Part::Skin if y > top - 0.9 => skull.push((k, y)),
                        Part::FootL | Part::FootR => feet.push(k),
                        Part::Tuft => curl.push(k),
                        _ => whole.push(k),
                    }
                }
                base += m.idx.len() as u32 / 3;
            }
            let inv = (place().inverse() * affine(&lying(), look::EYE[1])).inverse();
            let head = move |p: Vec3| look::skin(inv.transform_point3(p)) + 0.13;
            let ticking = self.soft[0].tex.clone().unwrap_or_else(|| self.white.clone());
            let old = |t: &&Thing| t.name == "rug";
            let shade = ground(&self.back.iter().filter(|t| !old(t) && t.name != "slippers").chain(&self.front).collect::<Vec<_>>());
            let sees = self.back.iter().find(old).map_or(vec![], |t| t.sees.clone());
            let rug = Thing { sees, tex: Some(now(bits::plaits(shade))), ..bits::rug().called("rug").slight() };
            let lining = self.cap.first().map(|c| linen::lining(&c.0));
            Extra { whole, feet, skull, curl, top, risen: linen::pillow(&head, &ticking), rug, lining, shot: RefCell::default(), right: RefCell::default(), dyes: RefCell::default() }
        })
    }

    /// What the pictures need while it falls down and as soon as it stands, made before they do: one thing after the other, `n` is
    /// the next one. As many steps as that was worth (see `slowly`); None: that was all. `unit`: pixels per duck unit; `day`: see
    /// `daylight`; `dark`: the lamp is going to burn; `off`: see `Stage`, as the duck will stand there.
    pub fn more(&self, rig: &Rig, unit: f32, day: &Rc<[Ball; 3]>, dark: bool, off: Vec2, n: usize) -> Option<usize> {
        let extra = self.extra(rig);
        // (It will stand on whole pixels, see `scenery`.)
        let photo = |l| { self.early(&Cam::new(0.5, 0.5, unit, tilt()), l, true); Some(2) };
        let (balls, side) = if right_of(off) > 0.0 { (&extra.right, -1.0) } else { (&self.balls, 1.0) };
        match n {
            0 => { balls.borrow_mut().ahead(Lit::Day, |_| day.clone()); Some(7) }
            1..=4 => photo(Lit::Day),
            5 if dark => { balls.borrow_mut().ahead(Lit::Lamp, |l| Rc::new(balls_of(l, side))); Some(3) }
            6..=9 if dark => photo(Lit::Lamp),
            10 if dark => {
                *extra.dyes.borrow_mut() = self.flies(extra).map(|t| {
                    let mut d: [_; LITS] = Default::default();
                    d[Lit::Lamp as usize] = dyed(t, Lit::Lamp);
                    d
                }).collect();
                Some(2)
            }
            _ => None,
        }
    }
    /// What falls down and keeps its shape while it does.
    fn flies<'a>(&'a self, extra: &'a Extra) -> impl Iterator<Item = &'a Thing> {
        self.back.iter().filter(|t| !moves(t) && t.name != "rug").chain([&extra.rug]).chain(&self.front)
    }

    /// The duck and everything around it that can move, into one picture.
    pub fn perform(&self, rig: &mut Rig, cam: &Cam, now: &Moment, s: &Stage) {
        *self.shot.borrow_mut() = None;
        let extra = self.extra(rig);
        let bed = s.cam(cam);
        let bare = smooth(0.0, 0.4, now.pull);
        let shade = s.body * (1.0 - 0.75 * bare);
        // Before it goes to bed it stands on the other side of the lamp. (Each light is kept only as long as it falls on it.)
        let right = right_of(s.off);
        if right <= 0.0 { extra.right.take(); }
        let ball = if right <= 0.0 {
            self.ball()
        } else if right >= 1.0 || self.burns() <= 0.0 {
            self.ball_from(&extra.right, -1.0)
        } else {
            between(&self.ball(), &self.ball_from(&extra.right, -1.0), right)
        };
        rig.relight(&ball, &self.shade.iter().enumerate().map(|(i, v)| if self.near.contains(&i) { 0.0 } else { v * shade }).collect::<Vec<_>>());
        let home = s.home();
        // Down to the upper edge of the brim; the further it is pulled down, the wider is the head there. (One that is lifted
        // off shows the head under it, and one that has come off further than the curl is long, that too.)
        let on = matches!(s.cap, Cap::On(a) if a.translation.y < 0.01);
        let brim = if let Cap::On(a) = s.cap { on.then(|| extra.top - 0.30 + SINKS * a.translation.y.min(0.0)) } else { None };
        let off = match s.cap {
            Cap::On(a) => a.translation.y,
            Cap::Bed(a) => home.transform_point3(rig.hook(Hook::Crown).translation.into()).distance(a.translation.into()),
            _ => f32::MAX,
        };
        let capped = off < CURL;
        if capped || now.legs > 0.0 {
            let feet = if now.legs > 0.0 { &[][..] } else { &extra.feet };
            let curl = if capped { &[][..] } else { &extra.curl };
            rig.veil(&extra.whole.iter().chain(feet).copied().chain(extra.skull.iter().filter(|t| brim.is_none_or(|b| t.1 < b)).map(|t| t.0)).chain(curl.iter().copied()).collect());
        }
        let at = |k: usize| s.loose.map_or(place(), |l| place() * l[k]);
        // (What is not there yet, or not any more, would be a dot.)
        let gone = |k: usize| s.loose.is_some_and(|l| l[k].matrix3.x_axis.length() < 0.02);
        let open = |t: &Thing, k: f32| Thing { sees: t.sees.iter().map(|s| s.map(|v| v + (1.0 - v) * k)).collect(), ..t.clone() };
        // Without anybody on it, and without the quilt, light comes to the mattress.
        for t in self.back.iter().filter(|t| matches!(t.name, "mattress" | "rail")) {
            if gone(piece(t)) { continue }
            let mut b = if t.name == "rail" { t.clone() } else { open(t, (1.0 - s.body).max(0.7) * bare) };
            b.m.col = self.lit(&b);
            if t.name != "rail" { now.soft(&mut b.m.pos) }
            rig.add(&b.m, &at(piece(t)), self.paint(t), &bed);
        }
        if s.loose.is_none() {
            // (Where they are on the photograph.)
            let mut still = stands(&bed);
            still.near = bed.near;
            self.lamp(rig, &still);
        }
        let mut dyes = extra.dyes.borrow_mut();
        if s.loose.is_some() {
            for (n, t) in self.flies(extra).enumerate() {
                if gone(piece(t)) { continue }
                let col = dyes.get_mut(n).map_or_else(|| self.lit(t), |d| self.lit_as(t, d));
                rig.add(&Mesh { col, ..t.m.clone() }, &at(piece(t)), self.paint(t), &bed);
            }
        } else {
            *dyes = vec![];
        }
        if let Some(two) = &s.slippers {
            let all: Vec<&Thing> = self.back.iter().filter(|t| t.name == "slippers").collect();
            for (k, t) in all.iter().enumerate() { rig.add(&Mesh { col: self.lit(t), ..t.m.clone() }, &(place() * two[k * 2 / all.len()]), self.paint(t), &bed) }
        }
        for (t, up) in self.soft[..QUILT].iter().zip(&extra.risen) {
            let mut b = open(t, (1.0 - s.head).max(0.7 * bare));
            for (i, p) in b.m.pos.iter_mut().enumerate() {
                *p = up.m.pos[i].lerp(*p, s.head);
                b.m.nrm[i] = up.m.nrm[i].lerp(b.m.nrm[i], s.head);
            }
            b.m.col = self.lit(&b);
            if let Some(lies) = now.lies.as_deref().filter(|_| t.tex.is_some()) {
                b.m.pos = self.aside(rig, cam, &b.m, true, lies, &home, home.transform_vector3(bed.ahead()) * s.head);
            }
            rig.add(&b.m, &at(Piece::Pillow as usize), self.paint(t), &bed);
        }
        let sheet = self.sheet(rig, cam, now, s.body, |p| home.transform_point3(p));
        let rim = (now.bite > 0.0).then(|| Rim::of(rig, |p| home.transform_point3(p)));
        for (mut t, old) in cover(&sheet, smooth(0.0, 0.25, now.pull), true).into_iter().zip(&self.soft[QUILT..]) {
            t.sees = open(old, 0.7 * bare).sees;
            t.m.col = self.lit(&t);
            now.give(&mut t.m.pos, None);
            if let Some(r) = &rim { r.press(&mut t.m.pos) }
            rig.add(&t.m, &at(Piece::Quilt as usize), self.paint(old), &bed);
        }
        let along = cam.worn();
        let (to, by) = match s.cap {
            Cap::None => return,
            Cap::On(a) => (rig.snug(Hook::Crown) * a, &along),
            Cap::Near(a) => (a, cam),
            Cap::Bed(a) => (place() * a, &bed),
        };
        // Off the pillow the light falls on it as it does on the duck.
        let clear = if matches!(s.cap, Cap::On(_)) { 1.0 - s.head } else { 1.0 };
        let back = place().inverse();
        let home = |p: Vec3| if matches!(s.cap, Cap::Bed(_)) { back.transform_point3(p) } else { home.transform_point3(p) };
        let lamp = home(to.translation.into()) + back.transform_vector3(BESIDE_IT * Vec3::new(1.0 - 2.0 * right, 1.0, 1.0)) - by_lamp().bulb;
        // (Pulled down over its eyes it is moved on the head, and what is under each spot of it with it.)
        let worn = if let Cap::On(a) = s.cap { now.skull.clone().map(|d| (a, a.inverse(), d)) } else { None };
        let drawn = worn.map(|(a, b, d)| move |p: Vec3| b.transform_vector3(d(a.transform_point3(p))));
        self.wear(rig, extra.lining.as_ref().filter(|_| !on), &to, drawn.as_ref().map(|d| d as _), by, clear, lamp * clear, home);
    }

    /// Where the slippers stand (bed axes): the middle of each sole.
    pub fn slippers(&self) -> [Vec3; 2] {
        let all: Vec<&Thing> = self.back.iter().filter(|t| t.name == "slippers").collect();
        [0, 1].map(|i| all.get(i * all.len() / 2).map_or(Vec3::ZERO, |t| { let m = t.m.pos.iter().sum::<Vec3>() / t.m.pos.len() as f32; Vec3::new(m.x, 0.0, m.z) }))
    }

    /// The place on the quilt (bed axes) that is seen there: duck units from the bed's middle, to the right and up. `pull`:
    /// how far it is off.
    pub fn quilt_at(&self, at: Vec2, pull: f32) -> Option<Vec3> {
        let (cam, way, at) = (Cam::new(0.0, 0.0, 1.0, tilt()), place(), Vec2::new(at.x, -at.y));
        // Spots all over the cloth, a hand's breadth apart, as it lies over a body that keeps still.
        const APART: f32 = 0.12;
        let sheet = quilt::Sheet::over(&self.hill.clone().sunk(pull).raised(&self.bare, laid(pull)), pull);
        let spots = (-10..=10).flat_map(|i| (0..=12).map(move |j| (i as f32 * APART, j as f32 * APART)));
        spots.map(|(x, down)| sheet.over_cuff(x, down).0).map(|p| (p, cam.at(way.transform_point3(p)).distance(at))).filter(|s| s.1 < APART).min_by(|a, b| a.1.total_cmp(&b.1)).map(|s| s.0)
    }

    /// What stands still behind the duck, or in front of it. `s.loose`: then it is all in `perform`, but for the shadow.
    /// `glows`: with the lamp's glow in the air; whoever is not in bed stands before it.
    pub fn scenery(&self, c: &mut Canvas, cam: &Cam, s: &Stage, front: bool, glows: bool) {
        let bed = s.cam(cam);
        if let Some(l) = &s.loose {
            if !front { self.ground(c, &bed, &l[Piece::Rug as usize]) }
            return;
        }
        let Some(extra) = self.extra.get() else { return };
        let bed = stands(&bed);
        self.shown(&extra.shot, true, c, &bed, front);
        if front { return }
        if let Some(shot) = &*extra.shot.borrow() {
            // Whoever stands on the rug does not lie under its shadow.
            shot.shadow.onto(c, spot(&bed), 1.0);
            if glows { shot.halo.onto(c, spot(&bed), self.burns() * s.glow) }
        }
    }
    /// The lamp's glow for whoever lies in bed: in it, like everything else.
    pub fn glimmer(&self, c: &mut Canvas, cam: &Cam, s: &Stage) {
        let Some(extra) = self.extra.get() else { return };
        if let Some(shot) = &*extra.shot.borrow() { shot.halo.onto(c, spot(&s.cam(cam)), self.burns() * s.glow) }
    }
    /// The soft shadow around the rug, while that is still moving.
    fn ground(&self, c: &mut Canvas, bed: &Cam, rug: &Affine3A) {
        let size = rug.matrix3.x_axis.length();
        let half = bits::rug_half() * Vec2::new(1.0, dip(bed).sin()) * bed.unit * size;
        if half.y < 2.0 { return }
        let mid = bed.at(bits::rug_mid()) + Vec2::new(0.0, 0.035 * bed.unit);
        c.wash(mid, half.x + 0.3 * bed.unit, |p| {
            let d = ((p / half).length() - 1.0) * half.y / bed.unit;
            (0x2A2030, 0.25 * size.min(1.0) * smooth(0.085, -0.03, d).powf(1.6))
        });
    }
}

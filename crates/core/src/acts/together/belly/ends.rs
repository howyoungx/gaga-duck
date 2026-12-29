//! How it ends. It is out now, and everybody has heard it: what does one do about that?
use super::play::{blink, blinks, Belly};
use crate::acts::gloom::{lie, over, Skin};
use crate::acts::keys::{osc, wings};
use crate::acts::Ctx;
use crate::canvas::{capsule, circle, ink, Canvas};
use crate::fx::Bit;
use crate::mien;
use crate::brain::Wish;
use crate::bubble::OVER;
use crate::pet::Means;
use crate::pose::{Pose, Wing};
use crate::props::board::{Board, Side, Stuff};
use crate::props::crayon;
use crate::reach::Reach;
use crate::rig::{Cam, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::PI;

/// When its beak hiccups, when its belly does, and when both of them do (seconds).
const HICS: [(f32, bool, bool); 5] = [(0.45, false, true), (0.95, true, false), (1.60, false, true), (1.92, true, false), (2.75, true, true)];
/// The picture that it has drawn of them: how large the paper is.
const SHEET: Vec2 = vec2(0.92, 0.76);
/// How far before it that is (at rest).
const PAPER: f32 = 1.16;
/// So large it is when it lies flat, and so far it reaches then from its place: over its feet, and over its beak (at rest).
const FLAT: f32 = 1.15;
const LONG: [f32; 2] = [0.86, 2.22];

impl Belly {
    /// The end that it is this time. True: that was it.
    pub fn ends(&mut self, c: &mut Ctx, p: &mut Pose) -> bool {
        match self.end {
            "prone" => self.lies(c, p),
            "hiccup" => self.hiccups(c, p),
            "asleep" => self.sleeps(c, p),
            "portrait" => self.portrays(c, p),
            _ => self.hushes(c, p),
        }
    }

    /// It turns its back on them, slowly: now nobody sees its belly any more. They see its tail, and that wags. And out comes one more.
    fn hushes(&mut self, c: &mut Ctx, p: &mut Pose) -> bool {
        let (t, s) = (self.t, self.side);
        let back = smooth(0.10, 0.95, t) * smooth(4.60, 3.90, t);
        mien::SHY.looking(0.7 * s, -0.2).on(p, 1.0);
        p.yaw = 2.75 * s * back;
        p.head = vec3(-0.10, 0.45 * s * back, 0.0);
        p.flush = lerp(1.0, 0.85, smooth(2.0, 3.5, t));
        wings(p, 0.45, 0.85 * back);
        for (i, a) in [(0, 0.15), (1, 0.50), (0, 3.95), (1, 4.25)] {
            let up = bump(part(a, a + 0.30, t));
            p.foot[i].at.y += 0.09 * up;
            p.squash += 0.02 * up;
        }
        // It has heard that, and so has its tail; and then it cannot help it.
        let caught = hold(t - 1.95, 0.55, 0.03, 0.05);
        let wags = smooth(0.8, 1.2, t) * (1.0 - caught) * smooth(4.3, 3.8, t);
        let faster = if t > 2.4 { 5.5 } else { 3.2 };
        p.tail = vec2(1.15 * osc(t, faster) * wags, 0.95 * back);
        p.hips.x += 0.050 * osc(t, faster) * wags;
        p.lean.z += 0.045 * osc(t, faster) * wags;
        p.squash += 0.06 * caught;
        p.head.x += 0.16 * caught;
        if self.at(1.80) {
            if self.left {
                c.sound(Sound::Muffled, 0.72, 0.6);
            } else {
                self.belly(c, "blush");
            }
        }
        t > 4.65
    }

    /// Down it goes, all of it, flat onto its belly: now try to say something. Its tail wags all the while, that is not its business. It
    /// lifts itself a crack, to listen, and that is enough.
    fn lies(&mut self, c: &mut Ctx, p: &mut Pose) -> bool {
        let (t, s) = (self.t, self.side);
        let skin = self.skin.get_or_insert_with(Skin::feel);
        let flat = *self.flat.get_or_insert_with(|| lie(skin, s));
        let down = smooth(0.42, 0.66, t).powi(2) * smooth(4.95, 4.45, t);
        // It is longer than it is high. On a narrow screen it makes itself smaller for that, and moves over: or its beak would be gone.
        let [left, right] = [-1.0, 1.0].map(|d| c.free(d) - 0.05);
        let size = FLAT.min((left + right) / (LONG[0] + LONG[1]));
        let [low, high] = if s > 0.0 { [-LONG[0], LONG[1]] } else { [-LONG[1], LONG[0]] }.map(|x| flat.at.x + x * size);
        let over_there = 0.0f32.clamp(-left - low, (right - high).max(-left - low));
        self.big = lerp(1.0, (size - 1.0) / (self.grown - 1.0).max(0.15), down).min(1.0);
        self.off = over_there * down;
        self.lies = (down > 0.0).then_some([-low - over_there + 0.12, high + over_there + 0.12]);
        self.rump = (flat.at.x + 0.15 * s * size) * down;
        // (Coming down it gets longer still.)
        let gives = if size < FLAT { 0.35 } else { 1.0 };
        // First up on its toes, with all the swing it can get.
        let swings = smooth(0.02, 0.24, t) * smooth(0.60, 0.42, t);
        mien::HUFFY.looking(0.5 * s, -0.1).on(p, 1.0);
        p.squash += 0.12 * swings;
        p.at.y += 0.22 * bump(part(0.30, 0.66, t));
        p.flush = 0.8;
        wings(p, 1.5 * swings, 0.2);
        // A crack, and shut again; and before that something moves under it, twice.
        let crack = hold(t - 2.05, 1.05, 0.14, 0.07);
        let pushes = [1.10, 1.50].iter().map(|a| bump(part(*a, a + 0.26, t))).sum::<f32>();
        let lies = Pose {
            squash: flat.squash + 0.10 * crack + 0.055 * pushes - gives * (0.13 * bump(part(0.66, 0.96, t)) + 0.09 * bump(part(3.10, 3.36, t))),
            lean: flat.lean + vec3(0.26 * crack + 0.05 * pushes, 0.0, 0.0),
            tuft: Vec2::ZERO,
            wing: [Wing { raise: 1.15, swing: 0.5, twist: 0.0 }; 2],
            face: p.face,
            cheek: p.cheek,
            flush: p.flush,
            belly: 0.25,
            ..flat
        };
        *p = over(p, &lies, down);
        p.tail = vec2(1.1 * osc(t, 5.0) * smooth(0.85, 1.05, t), 1.1 * down);
        // (On the way down and up its belly does not get into the floor either.)
        skin.rest(p, smooth(0.6, 1.0, down).max(0.001));
        self.low = if down > 0.02 { skin.top(p) * self.size() + 0.55 } else { 0.0 };
        mien::STARTLED.strong(0.8).looking(0.0, -0.9).on(p, crack);
        // And now nobody move.
        mien::SPEECHLESS.on(p, hold(t - 3.14, 0.95, 0.05, 0.2));
        p.beak = 0.0;
        self.soft = if (0.30..1.0).contains(&t) || crack > 0.0 || pushes > 0.0 || (3.0..3.5).contains(&t) { 0.015 } else { 0.05 };
        if self.at(0.05) {
            c.sound(Sound::Flap, 1.1, 0.5);
        }
        for (at, much) in [(0.66, 1.0), (3.10, 0.6)] {
            if self.at(at) {
                c.sound(Sound::Thud, 0.8, 0.8 * much);
                c.sound(Sound::DuangBelly, 0.85, 0.8 * much);
                c.soft.bounce(-2.2 * much);
                for x in [-1.25, 0.75] {
                    c.fx.pop(Bit::Puff, vec2(x * s, 0.12), c.rng);
                }
            }
        }
        for at in [1.10, 1.50] {
            if self.at(at) {
                c.sound(Sound::Muffled, 0.80, 0.6);
                c.soft.kick(Node::Belly, vec3(0.0, 0.9, 0.0));
            }
        }
        if self.at(2.14) {
            if self.left {
                c.sound(Sound::Muffled, 1.05, 0.7);
            } else {
                self.belly_from(c, "big", OVER);
            }
        }
        // Before it gets up all has been said: the words would stand before its face.
        if self.at(4.20) {
            c.bubble.hush();
        }
        if t > 4.95 {
            (self.low, self.lies, self.rump) = (0.0, None, 0.0);
        }
        t > 4.95
    }

    /// Its belly has got the hiccups. So has its beak, and never at the same time: until the fifth.
    fn hiccups(&mut self, c: &mut Ctx, p: &mut Pose) -> bool {
        let t = self.t;
        p.flush = smooth(1.2, 0.2, t);
        wings(p, 0.40, 0.10);
        mien::CALM.looking(0.0, 0.0).on(p, 1.0);
        let mut open: f32 = 0.0;
        for (at, beak, belly) in HICS {
            let hic = hold(t - at, 0.26, 0.03, 0.16);
            // Whoever it was: there it looks afterwards, in wonder.
            let after = smooth(0.08, 0.16, t - at);
            if beak {
                mien::SURPRISED.looking(0.0, 0.05).on(p, after);
                p.beak = lerp(p.beak * (1.0 - after), 0.75, hic);
                p.head.x = lerp(p.head.x * (1.0 - after), 0.26, hic);
            } else {
                mien::SURPRISED.looking(0.0, -1.0).on(p, after);
                p.beak *= 1.0 - after;
                p.head.x = lerp(p.head.x, -0.26, after);
            }
            if belly {
                open = open.max(hic);
            }
            p.squash += if beak { 0.085 } else { 0.035 } * hic;
            p.at.y += 0.05 * bump(part(at, at + 0.20, t));
            p.belly += if belly { 0.40 } else { 0.10 } * hic;
            if self.at(at) {
                if beak {
                    c.sound(Sound::Peep, 0.80, 0.7);
                }
                if belly {
                    c.sound(Sound::Muffled, 1.15, 0.8);
                    c.soft.kick(Node::Belly, vec3(0.0, 1.0, 2.0));
                }
                c.fx.pop(Bit::Breath, vec2(0.12, if beak { 1.16 } else { 0.42 }) * self.grown, c.rng);
            }
        }
        // Both at once. Neither of them says anything now, and both mouths stay open.
        let both = smooth(0.0, 0.04, t - HICS[4].0) * smooth(1.45, 1.30, t - HICS[4].0);
        mien::STARTLED.looking(0.0, 0.05).on(p, both);
        p.beak = lerp(p.beak, 0.70, both);
        self.look.open = self.look.open.max(open).max(0.9 * both);
        self.look.shut = blink(t - HICS[4].0 - 0.85);
        blinks(p, self.look.shut);
        t > HICS[4].0 + 1.55
    }

    /// That was a long day for a belly: its eyes fall shut. Not a sound now. It goes back on the tips of its toes.
    fn sleeps(&mut self, c: &mut Ctx, p: &mut Pose) -> bool {
        let t = self.t;
        self.look.sleeps = smooth(0.25, 0.95, t);
        if let Some(f) = &self.face {
            f.asleep.set(true);
        }
        let breath = osc(t - 0.6, 0.45) * self.look.sleeps;
        p.belly = 0.5 + 0.22 * breath;
        p.squash += 0.012 * breath;
        p.flush = smooth(1.4, 0.2, t);
        // Is it…? It is.
        mien::CURIOUS.looking(0.0, -1.0).on(p, 1.0);
        p.beak = 0.0;
        p.head.x = -0.30 * smooth(0.5, 0.8, t);
        let hush = hold(t - 1.35, 1.35, 0.16, 0.18);
        mien::SMILE.looking(-0.3 * hush, 0.05 * hush).on(p, smooth(1.30, 1.45, t));
        p.face.purse = 0.9 * hush;
        // (No wing gets up to its beak: so its beak comes down to its wing.)
        p.head = p.head.lerp(vec3(-0.06, 0.0, 0.10), smooth(1.30, 1.50, t)).lerp(vec3(-0.50, 0.60, -0.05), hush);
        p.lean += vec3(0.35, 0.0, -0.10) * hush;
        wings(p, lerp(0.45, 1.15, smooth(2.75, 3.0, t)), -0.10);
        p.wing[0] = Wing { raise: lerp(p.wing[0].raise, 0.9, hush), swing: lerp(p.wing[0].swing, 1.1, hush), twist: 0.0 };
        self.shush = hush;
        for i in 0..4 {
            // Its foot hardly leaves the floor, toes up, and comes down as if that were asleep, too. (It comes forward for that: the belly
            // hangs low, and would cut a piece off it.)
            let up = part(2.85 + 0.42 * i as f32, 3.27 + 0.42 * i as f32, t);
            p.foot[i % 2].at += vec3(0.0, 0.065 * bump(up), 0.14 * hold(up, 1.0, 0.3, 0.3));
            p.foot[i % 2].pitch += 0.35 * bump(up);
            p.roll += [0.08, -0.08][i % 2] * bump(up);
            p.squash += 0.05 * bump(up);
        }
        self.big = smooth(4.55, 2.95, t);
        // (They come up on the side that its wing does not need.)
        for at in [1.05, 2.35, 3.65] {
            if self.at(at) {
                c.fx.pop(Bit::Zed, vec2(self.off - 1.12 * self.size(), 0.82 * self.size()), c.rng);
            }
        }
        if self.at(0.95) {
            c.sound(Sound::Hum, 0.62, 0.35);
        }
        t > 4.65
    }

    /// Now it has a turn with the crayon. It has a sheet of paper behind its back, and draws people on that as it knows them: an arrow, or a
    /// finger. It has given that two feet, and red cheeks. (With nobody there it has said all that it may say, and holds that up without a
    /// word, and not for so long.)
    fn portrays(&mut self, c: &mut Ctx, p: &mut Pose) -> bool {
        let t = self.t;
        let ends = if self.left { 6.0 } else { 7.4 };
        if self.at(0.0) {
            self.finger = c.means == Means::Touch;
        }
        p.flush = smooth(0.8, 0.1, t);
        // Out with it, and in the end back with it: its shoulder goes there first, and its head turns after that.
        self.comes = smooth(0.22, 0.62, t) * smooth(ends - 0.04, ends - 0.44, t);
        self.sheet = f32::from((0.14..ends - 0.03).contains(&t));
        self.holds = smooth(0.04, 0.18, t) * smooth(ends, ends - 0.12, t);
        let back = hold(t - 0.02, 0.44, 0.14, 0.22) + smooth(ends - 0.46, ends - 0.30, t) * smooth(ends, ends - 0.10, t);
        let draws = hold(t - 0.90, 1.12, 0.10, 0.12);
        self.pen = smooth(0.70, 0.90, t) * smooth(2.14, 1.98, t);
        mien::KEEN.looking(0.0, -0.9).on(p, smooth(0.15, 0.35, t));
        mien::KEEN.looking(0.9, -0.2).on(p, back);
        p.yaw = 0.34 * back;
        p.head = vec3(-0.22 * draws, 0.42 * back, 0.10 * osc(t, 1.3) * draws);
        let shows = smooth(2.20, 2.50, t) * smooth(ends - 0.46, ends - 0.60, t);
        mien::HAPPY.strong(0.9).looking(0.0, 0.0).on(p, shows);
        p.beak *= 0.4;
        p.squash += 0.05 * bump(part(2.35, 2.75, t)) + 0.04 * bump(part(0.20, 0.60, t));
        p.tail.x = 0.6 * osc(t, 4.0) * shows;
        wings(p, 0.8, 0.9 - 1.6 * back);
        self.turned = smooth(2.12, 2.45, t);
        self.rubs = 0.03 * osc(t, 4.5) * draws;
        if self.at(0.24) {
            c.sound(Sound::Pop, 0.9, 0.5);
        }
        for at in [0.95, 1.25, 1.50, 1.75] {
            if self.at(at) {
                c.sound(Sound::Rustle, 1.7, 0.30);
            }
        }
        if self.at(2.35) {
            c.sound(Sound::Proud, 1.1, 0.6);
        }
        if self.at(2.50) && !self.left {
            self.both.say(c, "portrait");
            // (People can take that along.)
            if let Some(words) = c.bubble.words().map(str::to_string) {
                c.bubble.say_and_hear(&words, "拍一张", Some(Wish::Copy));
                // (Above its head: before its belly, at the upper edge of the screen, these words would hang over the picture.)
                c.bubble.or_not();
            }
        }
        t > ends
    }
    /// Its sheet of paper.
    pub fn paper(&self, rig: &mut Rig, cam: &Cam) {
        let much = self.sheet * (1.0 - smooth(0.0, 0.28, self.packs));
        if much <= 0.01 {
            return;
        }
        let g = self.size();
        let board = self.paper.get_or_init(|| Board::new(SHEET, -0.5 * SHEET.y, Stuff::Paper));
        let (mid, tilt) = self.sheet_at();
        let turn = Quat::from_rotation_z(tilt) * Quat::from_rotation_y(PI * (1.0 - self.turned)) * Quat::from_rotation_x(-0.10);
        let at = Affine3A::from_scale_rotation_translation(Vec3::splat(much * g), turn, mid);
        let you = if self.finger { Side::Drawn("a finger", &finger) } else { Side::Drawn("an arrow", &arrow) };
        board.draw(rig, &at, you, Side::Bare, cam);
        if let Some(f) = self.face.as_ref().filter(|_| self.pen > 0.0) {
            let (tip, up) = self.pen_at();
            crayon::draw(rig, &crayon::At { tip, up, size: much * g, left: 1.0 }, f.wax, cam);
        }
    }
    /// Where its wings go for that: around the paper on both sides; or one of them up before its beak, as far as that gets.
    pub fn grips(&self) -> [Reach; 2] {
        let g = self.size();
        [0, 1].map(|i| {
            let m = [1.0, -1.0][i];
            if self.shush > 0.0 {
                let to = vec3(0.34, 0.92, 1.05) * g + Vec3::X * self.off;
                return Reach { to, along: vec3(-0.3, 0.9, 0.1), out: vec3(0.15, 0.1, 1.0), round: 0.0, grip: if i == 0 { self.shush } else { 0.0 } };
            }
            let (mid, tilt) = self.sheet_at();
            let (edge, there) = (0.5 * SHEET.x * g - 0.06, smooth(0.70, 1.0, self.comes));
            let to = mid + Quat::from_rotation_z(tilt) * vec3(m * edge, 0.02 * g, 0.05);
            let holds = Reach { to, along: vec3(-m, 0.25, 0.1), out: vec3(0.15 * m, 0.1, 1.0), round: 0.25 * there, grip: self.holds };
            match i {
                // This one has fetched it from there, and draws behind it.
                0 => {
                    let k = smooth(0.0, 0.5, self.pen);
                    let to = holds.to.lerp(self.pen_at().0 + vec3(0.12, 0.02, 0.02) * g, k);
                    Reach { to, along: vec3(0.3, -0.1, -0.9).lerp(holds.along, there).lerp(vec3(-0.5, 0.7, 0.3), k), round: holds.round + 0.3 * k, ..holds }
                }
                // And this one holds it as soon as it is there.
                _ => Reach { grip: self.holds * there, ..holds },
            }
        })
    }
    /// Where the middle of the sheet is, and how far it is tilted: behind its back, then around its side (on the right of the picture), then
    /// before its belly.
    fn sheet_at(&self) -> (Vec3, f32) {
        let (away, near) = (PI * (1.0 - self.comes)).sin_cos();
        let at = vec3(0.84 * away, 0.52 + 0.10 * away + 0.05 * bump(self.turned), 0.18 + (PAPER - 0.18) * near);
        (at * self.size() + Vec3::X * (self.off + self.rubs), -0.55 * away)
    }
    /// The crayon that draws behind it: where its tip is, and which way the rest of it goes. Its end is seen above the edge of the sheet.
    fn pen_at(&self) -> (Vec3, Vec3) {
        let (x, y) = (osc(self.t, 2.3), osc(self.t, 3.1));
        let low = 0.50 * (1.0 - self.pen);
        (vec3(0.32 + 0.05 * x, 0.71 + 0.03 * y - low, PAPER - 0.13) * self.size() + Vec3::X * self.off, vec3((0.62 - 0.26 * x) * self.pen, 1.0, 0.06))
    }
}

/// The colour it draws with, and the paper that shines through.
const PEN: u32 = 0x6B4A33;
const LIGHT: u32 = 0xFFFDF6;
/// People, as it knows them: an arrow with two feet, and red cheeks.
fn arrow(c: &mut Canvas, unit: f32) {
    let edge = [[-0.12, 0.28], [-0.12, -0.10], [-0.035, -0.03], [0.02, -0.15], [0.075, -0.125], [0.02, -0.01], [0.14, -0.01], [-0.12, 0.28]].map(Vec2::from);
    let feet = [[[-0.05, -0.07], [-0.05, -0.27], [-0.125, -0.28]], [[0.05, -0.14], [0.05, -0.27], [0.125, -0.28]]];
    let mut s = Sketch::new(c, unit);
    s.feet(&feet);
    s.paint(LIGHT, 1.0, &|p| inside(p, &edge));
    s.paint(PEN, 1.0, &|p| line(p, &edge, 0.014));
    s.face(vec2(-0.035, 0.085), 0.040);
}
/// Those who play with a finger on glass are that: with a nail, two feet and red cheeks, and it has just tapped on something.
fn finger(c: &mut Canvas, unit: f32) {
    let feet = [[[-0.045, -0.12], [-0.05, -0.27], [-0.125, -0.28]], [[0.045, -0.12], [0.05, -0.27], [0.125, -0.28]]];
    let mut s = Sketch::new(c, unit);
    s.feet(&feet);
    let skin = |p: Vec2| capsule(p, vec2(0.0, 0.135), vec2(0.0, -0.075), 0.098);
    s.paint(0xFFE7D2, 1.0, &skin);
    s.paint(PEN, 1.0, &|p| skin(p).abs() - 0.014);
    let nail = |p: Vec2| capsule(p, vec2(0.0, 0.185), vec2(0.0, 0.150), 0.044);
    s.paint(LIGHT, 1.0, &nail);
    s.paint(PEN, 1.0, &|p| nail(p).abs() - 0.008);
    // Where it bends; and what it has tapped on.
    for x in [-1.0, 1.0] {
        s.paint(PEN, 1.0, &|p| line(p, &[vec2(0.088 * x, -0.055), vec2(0.050 * x, -0.066)], 0.008));
        s.paint(PEN, 1.0, &|p| line(p, &[vec2(0.092 * x, 0.268), vec2(0.128 * x, 0.312)], 0.011));
    }
    s.paint(PEN, 1.0, &|p| line(p, &[vec2(0.0, 0.283), vec2(0.0, 0.340)], 0.011));
    s.face(vec2(0.0, 0.055), 0.038);
}
/// Its sheet while it draws on that: all in duck units from the middle, y up.
struct Sketch<'a> {
    c: &'a mut Canvas,
    unit: f32,
}
impl<'a> Sketch<'a> {
    fn new(c: &'a mut Canvas, unit: f32) -> Self {
        Sketch { c, unit }
    }
    /// All that is inside of this (how far a place is outside of it, duck units).
    fn paint(&mut self, colour: u32, much: f32, how: &dyn Fn(Vec2) -> f32) {
        let mid = vec2(self.c.w as f32, self.c.h as f32) * 0.5;
        let unit = self.unit;
        // (One brush for all of it: every use of `Canvas::shape` is a copy of that.)
        self.c.shape(mid, 0.50 * unit, ink(colour, much), &|p: Vec2| how(vec2(p.x, -p.y) / unit - vec2(-0.01, 0.02)) * unit);
    }
    fn feet(&mut self, feet: &[[[f32; 2]; 3]; 2]) {
        let feet = feet.map(|f| f.map(Vec2::from));
        self.paint(PEN, 1.0, &|p| line(p, &feet[0], 0.014).min(line(p, &feet[1], 0.014)));
    }
    /// Two eyes, two red cheeks and a small bow; `mid`: between the eyes, and those are so far from there.
    fn face(&mut self, mid: Vec2, far: f32) {
        for x in [-1.0, 1.0] {
            self.paint(PEN, 1.0, &|p| circle(p - mid - vec2(far * x, 0.0), 0.013));
            self.paint(0xF2A08C, 0.85, &|p| circle(p - mid - vec2((far + 0.022) * x, -0.040), 0.021));
        }
        let bow = [[-0.023, -0.035], [0.0, -0.051], [0.023, -0.035]].map(|q| mid + Vec2::from(q));
        self.paint(PEN, 1.0, &|p| line(p, &bow, 0.008));
    }
}
/// How far a place is outside of a line of this width through these spots.
fn line(p: Vec2, l: &[Vec2], wide: f32) -> f32 {
    l.windows(2).map(|w| capsule(p, w[0], w[1], wide)).fold(f32::MAX, f32::min)
}
/// How far a place is outside of these corners; below 0 it is inside.
fn inside(p: Vec2, corners: &[Vec2]) -> f32 {
    let mut in_it = false;
    let mut far = f32::MAX;
    for l in corners.windows(2) {
        let (a, b) = (l[0], l[1]);
        far = far.min(capsule(p, a, b, 0.0));
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            in_it = !in_it;
        }
    }
    if in_it { -far } else { far }
}

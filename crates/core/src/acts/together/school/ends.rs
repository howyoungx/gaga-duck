//! How a day at school ends: he goes home over its back; it has gone to sleep, and gets the blackboard for a quilt; or there is a certificate,
//! and a hat.
use super::*;

const MARKS: [&str; 3] = ["59 分\n老师多给了一分。", "100 分\n满分是 200。", "及格\n请尽快毕业。"];
const COLOURS: [u32; 8] = [0xF2C75C, 0xE2685C, 0x7FB2C9, 0x9CC7A8, 0xF59BA6, 0xF2C75C, 0x7FB2C9, 0xE58A6B];
/// The stamp comes down; that is over.
const STAMPS: f32 = 1.15;
const READS: f32 = 4.3;
/// Up with the hat; it comes down on him.
const THROWS: f32 = 1.05;
const LANDS: f32 = 2.15;
const HOME: f32 = 4.6;

impl School {
    pub(super) fn ends(&mut self, c: &mut Ctx) {
        let how = self.both.ending(c);
        self.slips = [0.0; 3];
        self.go(if self.exam() { At::Grade } else if how == "nap" { At::Nap } else { At::Back }, 0.15);
    }
    /// That was a day at school.
    fn counted(&mut self, c: &mut Ctx) {
        self.both.earn(c, if self.exam() { 18.0 } else { 10.0 } + if self.helps { 6.0 } else { 0.0 });
        self.both.done(c, 1);
        if std::mem::take(&mut self.counts) {
            let g = &mut c.memory.grow;
            (g.class, g.class_day) = (g.class + 1, today(c.now));
        }
    }
    fn tidies(&mut self, from: f32) {
        self.size = self.size.min(1.0 - smooth(from, from + 0.3, self.u));
        self.over = self.u > from + 0.45;
    }
    #[optimize(size)]
    pub(super) fn grades(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.board = "交卷".into();
        let p = &mut *c.pose;
        Self::sits(p);
        // It waits for it like everybody.
        let blow = part(STAMPS, STAMPS + 0.35, t);
        face(p, &mien::SURPRISED, 0.0, 1.0, 1.0);
        face(p, &mien::TICKLED.shut(), 0.0, 0.0, hold(t - STAMPS + 0.08, 0.30, 0.05, 0.1));
        let proud = smooth(STAMPS + 0.45, STAMPS + 0.6, t);
        face(p, &mien::SMUG, 0.7, 0.2, proud);
        p.squash *= (1.0 - 0.14 * bump(blow)) * (1.0 + 0.05 * proud);
        p.head.x += 0.10 * proud;
        p.tail.x += 0.5 * osc(t, 3.0) * proud;
        c.score(t - self.dt, t, &[(0.05, Sound::Board, 1.0, 0.6), (STAMPS - 0.10, Sound::Whoosh, 0.8, 0.5), (STAMPS, Sound::Thud, 0.8, 1.0), (STAMPS + 0.50, Sound::Fanfare, 1.0, 0.5)]);
        if self.now(STAMPS) {
            c.soft.bounce(-2.0);
            self.counted(c);
            [-0.55, 0.55].iter().for_each(|x| c.fx.pop(Bit::Puff, vec2(*x, 0.45), c.rng));
        }
        if self.now(STAMPS + 1.0) {
            self.says(c, "exam");
        }
        self.reach = [1.0f32, -1.0].map(|m| Reach { to: vec3(0.60 * m, self.paper().y + 0.32, 1.22), along: vec3(-0.6 * m, 0.4, 0.5), out: vec3(0.5 * m, 0.1, 0.8), round: 0.2, grip: smooth(0.1, 0.3, t) * (1.0 - smooth(READS - 0.2, READS, t)) });
        if t > READS {
            self.go(At::Hat, 0.15);
        }
    }
    /// Where the certificate stands: it holds it up a little higher when that is sealed.
    fn paper(&self) -> Vec3 {
        vec3(0.0, TOP + 0.03 * smooth(STAMPS + 0.4, STAMPS + 0.7, self.u), 1.14)
    }
    #[optimize(size)]
    pub(super) fn throws(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.board = "毕业".into();
        let p = &mut *c.pose;
        let dips = hold(t - 0.65, 0.35, 0.15, 0.06);
        p.squash *= 1.0 - 0.13 * dips;
        p.at.y += 0.28 * bump(part(THROWS, THROWS + 0.45, t));
        wings(p, 0.3 + 1.9 * hold(t - THROWS + 0.05, 0.55, 0.06, 0.25), 0.3);
        face(p, &mien::HAPPY, 0.0, 0.7, 1.0);
        face(p, &mien::SURPRISED, -0.4, 1.0, smooth(THROWS + 0.35, THROWS + 0.45, t));
        face(p, &mien::SURPRISED, -0.9, -0.4, smooth(LANDS, LANDS + 0.06, t));
        face(p, &mien::SMUG, -0.8, -0.3, smooth(LANDS + 0.75, LANDS + 0.9, t));
        c.score(t - self.dt, t, &[
            (0.10, Sound::Pop, 1.0, 0.7), (THROWS, Sound::Whoosh, 1.2, 0.7), (THROWS + 0.05, Sound::Quack, 1.1, 0.7), (LANDS, Sound::Bonk, 1.1, 0.8), (LANDS + 0.45, Sound::Peep, 0.8, 0.6),
            (2.9, Sound::Step, 1.5, 0.4), (3.1, Sound::Step, 1.6, 0.4), (3.3, Sound::Step, 1.5, 0.4), (3.55, Sound::Bonk, 1.5, 0.5), (3.8, Sound::Step, 1.6, 0.4), (4.0, Sound::Step, 1.5, 0.4),
        ]);
        if self.now(THROWS + 0.05) {
            c.fx.paper(&COLOURS, vec2(0.3, 2.1), 1.0, c.rng);
            c.fx.paper(&COLOURS, vec2(-0.3, 2.1), -1.0, c.rng);
        }
        if self.now(LANDS + 0.8) {
            self.says(c, "hat");
        }
        self.tidies(HOME);
    }
    /// He has had enough, and it is in his way.
    #[optimize(size)]
    pub(super) fn steps_on(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.board = "下课".into();
        if self.now(0.2) {
            self.counted(c);
        }
        let p = &mut *c.pose;
        Self::sits(p);
        // It packs up, very important; then there is somebody on its head.
        let on = hold(t - 1.05, 0.95, 0.04, 0.20);
        face(p, &mien::SMUG, 0.7, 0.2, 1.0);
        face(p, &mien::SPEECHLESS, 0.0, 1.0, smooth(1.05, 1.10, t));
        face(p, &mien::MONDAY, 0.4, 0.9, smooth(1.4, 1.5, t));
        face(p, &mien::SMUG, 0.6, 0.1, smooth(2.9, 3.05, t));
        p.squash *= 1.0 - 0.17 * on;
        p.head.x -= 0.12 * on;
        c.score(t - self.dt, t, &[(0.15, Sound::Ding, 0.9, 0.5), (0.70, Sound::Peep, 1.1, 0.5), (1.08, Sound::DuangHead, 1.0, 0.8), (1.5, Sound::Step, 1.6, 0.4), (1.7, Sound::Step, 1.7, 0.4), (2.05, Sound::DuangHead, 1.2, 0.6), (2.45, Sound::Tick, 1.0, 0.5)]);
        if self.now(1.08) || self.now(2.05) {
            c.soft.bounce(-1.8);
        }
        if self.now(2.7) {
            self.says(c, "after");
        }
        self.tidies(4.9);
    }
    #[optimize(size)]
    pub(super) fn naps(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.now(0.2) {
            self.counted(c);
        }
        self.board = "下课".into();
        let up = smooth(5.0, 5.2, t);
        let down = smooth(0.7, 1.25, t) * (1.0 - up);
        let p = &mut *c.pose;
        Self::sits(p);
        // Its eyes fall shut, once, twice, and its beak is on the table.
        let nods = hold(t - 0.15, 0.25, 0.15, 0.10);
        mien::SLEEPY.on(p, 1.0);
        p.head.x -= 0.30 * nods + 0.14 * down;
        p.lean.x -= 0.10 * down;
        p.crane += vec3(0.0, -0.16, 0.12) * down;
        p.squash *= 1.0 - 0.17 * down + 0.02 * osc(t, 0.4) * down;
        mien::ASLEEP.on(p, smooth(0.9, 1.1, t));
        face(p, &mien::SURPRISED, 0.0, -0.8, up);
        face(p, &mien::SMUG, 0.7, 0.3, smooth(5.55, 5.7, t));
        c.score(t - self.dt, t, &[(0.3, Sound::Yawn, 1.0, 0.5), (1.22, Sound::Thud, 1.3, 0.5), (1.9, Sound::Snore, 1.0, 0.5), (2.2, Sound::Peep, 1.0, 0.4), (3.25, Sound::Rustle, 0.8, 0.6), (5.0, Sound::Surprise, 1.0, 0.6)]);
        if [1.6, 2.5, 3.6, 4.4].iter().any(|a| self.now(*a)) {
            c.fx.pop(Bit::Zed, vec2(0.45, 1.5), c.rng);
        }
        if self.now(5.5) {
            self.says(c, "after");
        }
        self.tidies(7.3);
    }
    /// The board is a quilt now.
    pub(super) fn lid(&self) -> Option<(Vec3, Vec3, f32)> {
        if self.at != At::Nap || self.u < 2.3 {
            return None;
        }
        let k = smooth(2.3, 3.25, self.u);
        let off = smooth(5.0, 5.25, self.u);
        let on = vec3(0.06, TOP * (1.0 - off) + 0.012 * osc(self.u, 0.4), 1.36 + 0.26 * off);
        Some((vec3(BOARD.x, BOARD.y, BOARD.z).lerp(on, k) + vec3(0.0, 0.55, 0.9) * bump(k), vec3(lerp(-0.06, -0.30, k), 0.12 * (1.0 - k), 0.06 * k), 1.0 + 0.08 * k))
    }
    /// The teacher in all that.
    #[optimize(size)]
    pub(super) fn leaves(&self, still: Chick) -> Chick {
        let (t, up) = (self.u, still.at);
        let behind = vec3(0.35, 0.0, -1.0);
        match self.at {
            At::Back => {
                let on = vec3(-0.05, 1.44, 0.12);
                let (a, b) = (part(0.70, 1.08, t), part(2.05, 2.45, t));
                let at = up.lerp(on, a).lerp(behind, b) + Vec3::Y * (0.55 * bump(a) + 0.45 * bump(b));
                let steps = hold(t - 1.35, 0.6, 0.1, 0.1);
                let q = Chick { at, yaw: lerp(0.45, 0.0, a), wing: [1.3 * bump(a) + 1.3 * bump(b) + 0.3 * steps; 2], squash: 1.0 - 0.15 * hold(t - 1.08, 0.05, 0.02, 0.15), look: vec2(0.0, -0.5), air: bump(b), ..still };
                if steps > 0.0 { q.run(t, 2.2) } else { q }
            }
            At::Nap => {
                // On tiptoe, with the board over his head.
                let k = smooth(2.3, 3.25, t);
                let home = part(3.5, 4.3, t);
                let sees = smooth(1.3, 1.4, t);
                let down = part(1.75, 2.1, t);
                let by = up.lerp(vec3(-0.98, 0.0, 1.30), down) + Vec3::Y * 0.3 * bump(down);
                let q = Chick { at: by.lerp(vec3(-1.05, 0.0, 0.2), part(0.0, 0.5, home)).lerp(vec3(0.1, 0.0, -1.1), part(0.5, 1.0, home)), yaw: lerp(0.45, 1.1, sees) + 1.6 * bump(home), wing: [1.7 * hold(t - 2.2, 1.0, 0.15, 0.2); 2], look: vec2(0.6, -0.2), wide: hold(t - 1.3, 0.3, 0.05, 0.1), ..still };
                let _ = k;
                if home > 0.0 && home < 1.0 { q.run(t, 2.0) } else { q }
            }
            At::Hat => {
                let hit = t - LANDS;
                let down = up + vec3(-0.05, -BOOKS, 0.45);
                let k = part(2.75, 2.95, t);
                // He cannot see a thing in there: into the leg of the board, and home behind it.
                let a = part(2.95, 3.55, t);
                let b = part(3.7, HOME, t);
                let at = up.lerp(down, k).lerp(vec3(-0.75, 0.0, 0.85), a).lerp(vec3(-1.45, 0.0, 0.85), b);
                let q = Chick { at, squash: 1.0 - 0.58 * smooth(-0.04, 0.04, hit) + 0.05 * bump(part(0.0, 0.3, hit)), look: vec2(0.5, 0.9), wing: [1.4 * hold(t - THROWS, 0.7, 0.1, 0.1); 2], beak: 0.4, yaw: 0.3, ..still };
                if hit > 0.7 { q.run(t, 3.0) } else { q }
            }
            _ => Chick { wing: [1.6 * hold(t - 0.3, STAMPS - 0.3, 0.2, 0.1); 2], beak: 0.6 * hold(t - STAMPS, 0.3, 0.05, 0.1), squash: 1.0 + 0.10 * hold(t - 0.4, STAMPS - 0.45, 0.2, 0.05) - 0.15 * hold(t - STAMPS, 0.1, 0.03, 0.2), look: vec2(0.9, 0.2), eyes: if t > STAMPS + 0.5 { Eyes::Laughing } else { Eyes::Open }, ..still },
        }
    }
    /// The certificate, its stamp, and the hat.
    #[optimize(size)]
    pub(super) fn finals(&self, rig: &mut Rig, cam: &Cam, left: f32) {
        let t = self.u;
        let words = MARKS[self.class.min(2)];
        match self.at {
            At::Grade => {
                let k = util::back_out(part(0.0, 0.25, t)) * left;
                let hit = 0.10 * bump(part(STAMPS, STAMPS + 0.2, t));
                self.kit.sheet(rig, cam, self.paper(), vec3(-0.08 - hit, 0.0, 0.02), k * (1.0 - smooth(READS - 0.2, READS, t)), words, t >= STAMPS);
                // It is as large as he is, and comes from above.
                let (a, b) = (smooth(0.55, 0.95, t), part(STAMPS - 0.12, STAMPS, t));
                let off = smooth(STAMPS + 0.22, STAMPS + 0.55, t);
                let up = vec3(-0.55, 1.75, 1.35);
                let on = vec3(0.40, TOP + 0.38, 1.24);
                let at = up.lerp(vec3(0.38, 1.55, 1.7), a).lerp(on, b * b).lerp(vec3(0.75, 2.2, 1.7), off);
                let size = 1.05 * smooth(0.40, 0.65, t) * (1.0 - smooth(0.4, 1.0, off)) * left;
                if size > 0.02 {
                    desk::stamp(rig, &turned(at, Quat::from_rotation_x(lerp(0.5, 1.45, b)), size), cam);
                }
            }
            At::Hat => {
                let head = rig.hook(Hook::Crown) * Affine3A::from_translation(vec3(-0.02, -0.10, 0.0));
                let (_, turn, from) = head.to_scale_rotation_translation();
                let k = part(THROWS, LANDS, t);
                let on = util::back_out(part(0.05, 0.30, t));
                let him = self.teacher();
                let low = him.at + Vec3::Y * 0.07;
                let s = lerp(1.15 * on, 1.98, k) * left * self.size.max(0.01);
                let place = if t < THROWS {
                    turned(from, turn, s)
                } else if k < 1.0 {
                    let high = Vec3::Y * (4.0 * k * (1.0 - k)) * 1.25;
                    turned(from.lerp(low, k) + high, Quat::from_rotation_z(TAU * k) * Quat::from_rotation_y(2.0 * k), s)
                } else {
                    turned(low, Quat::from_rotation_z(0.10 * osc(t, 3.0) * smooth(LANDS + 0.6, LANDS + 0.8, t)) * Quat::from_rotation_y(2.0), s)
                };
                // (It gives, and comes down to his feet.)
                let deep = 1.0 + 0.62 * smooth(LANDS - 0.08, LANDS + 0.04, t);
                things::hat(rig, cam, &(place * Affine3A::from_scale(vec3(1.0, deep, 1.0))));
            }
            _ => {}
        }
    }
}

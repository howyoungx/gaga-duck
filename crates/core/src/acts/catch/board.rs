//! The board with the result, let down on two strings when a game is over, and the word that one tap is enough for the
//! next. A record is told on the wooden one of the rope game (hud.rs), in golden letters: the two belong together.
use crate::bubble::{keep_clear, Rect};
use crate::canvas::{capsule, ink, round_box, Canvas};
use crate::hud::{Lift, Sign};
use crate::rig::Cam;
use crate::text;
use crate::util::{back_out, lerp, smooth};
use glam::{Vec2, Vec3};

const INK: u32 = 0x5B3A1E;
const SHADE: u32 = 0x3A2A1E;
/// Half its size.
const HALF: Vec2 = Vec2::new(1.08, 0.375);

pub struct Board {
    /// How many, and what it says to that.
    big: String,
    below: String,
    /// For a record.
    sign: Option<Sign>,
    /// Seconds since it came.
    pub t: f32,
    /// It is on its way up again.
    lifts: Option<Lift>,
}

impl Board {
    /// `n`: what has been caught. `below`: what it says to that; `gold`: a record.
    pub fn new(n: u32, below: String, gold: bool) -> Self {
        Board { big: format!("{n} 个！"), below, sign: gold.then(Sign::default), t: 0.0, lifts: None }
    }
    /// It has been read. `hurry`: the cloth is just being rolled up, too.
    pub fn lift(&mut self, hurry: bool) {
        self.lifts.get_or_insert(Lift::new(hurry));
    }
    /// False: it has gone.
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        self.lifts.as_mut().is_none_or(|l| l.step(dt))
    }
    /// Lower than this nothing of it is seen, under a stage that is so high.
    pub fn foot(top: f32, gold: bool) -> f32 {
        top - if gold { Sign::DEEP } else { 0.08 + 2.0 * HALF.y }
    }
    /// `top`, `low`: how far the stage goes up and down from the ground; `wide`: and to each side.
    pub fn draw(&self, c: &mut Canvas, cam: &Cam, [top, low, wide]: [f32; 3], shown: f32) {
        let (t, u) = (self.t, cam.unit);
        // From the upper edge of the cloth, which lies flat on the picture.
        let edge = Vec2::new(cam.x, cam.y - top * u);
        let hang = |c: &mut Canvas, at: Vec2| match &self.sign {
            Some(sign) => sign.hang(c, at, u, (&self.big, &self.below, true), t, shown),
            None => {
                let mut cam = *cam;
                (cam.x, cam.y) = (cam.x + at.x - edge.x, cam.y + at.y - edge.y);
                self.plate(c, &cam, top, shown)
            }
        };
        if let Some(lift) = &self.lifts {
            lift.draw(c, edge, u, wide, hang);
        } else {
            if self.sign.is_some() {
                keep_clear(Rect { lo: edge - Vec2::X * HALF.x * u, hi: edge + Vec2::new(HALF.x, Sign::DEEP) * u });
            }
            hang(c, edge);
        }
        // On the ground, where nothing else is.
        let a = shown * smooth(0.5, 0.8, t) * (0.72 + 0.28 * (t * 3.0).cos()) * self.lifts.map_or(1.0, |l| l.left());
        let size = (0.19 * u).max(13.0);
        text::write_rimmed(c, cam.at(Vec3::new(0.0, 0.17 - low, 0.0)), size, ink(0x8A6236, a), ink(0xFFFFFF, a), "点一下再来");
    }
    /// The usual one: cream, with a brown rim.
    fn plate(&self, c: &mut Canvas, cam: &Cam, top: f32, shown: f32) {
        let (t, u) = (self.t, cam.unit);
        // It falls into view and swings up and down once.
        let y = lerp(1.1, 0.0, back_out(t / 0.34));
        let at = cam.at(Vec3::new(0.0, top - 0.08 - HALF.y + y, 0.0));
        let a = shown * smooth(0.0, 0.08, t);
        let px = HALF * u;
        if self.lifts.is_none() {
            keep_clear(Rect::around(at, px));
        }
        for s in [-0.7f32, 0.7] {
            let (from, to) = (cam.at(Vec3::new(s, top + 0.02, 0.0)), at + Vec2::new(s * u, -px.y));
            if to.y > from.y {
                let half = (to - from) * 0.5;
                c.shape((from + to) * 0.5, half.length() + 3.0, ink(0xC98F4E, a), |p| capsule(p, -half, half, 0.014 * u));
            }
        }
        let r = 0.16 * u;
        c.shape(at + Vec2::Y * 0.05 * u, px.x + 0.2 * u, ink(SHADE, 0.16 * a), |p| round_box(p, px, r) / (0.05 * u));
        c.shape(at, px.x + 2.0, ink(0xD9A05B, a), |p| round_box(p, px, r));
        c.shape(at, px.x + 2.0, ink(0xFFFBF0, a), |p| round_box(p, px - Vec2::splat(0.045 * u), r - 0.045 * u));
        // The number jumps for joy when the board has come to rest.
        let grow = 1.0 + 0.25 * (-(t - 0.2).max(0.0) * 9.0).exp() * smooth(0.1, 0.2, t);
        text::write_rimmed(c, at - Vec2::Y * 0.10 * u, 0.40 * u * grow, ink(INK, a), ink(0xFFFFFF, a), &self.big);
        let size = 0.17 * u;
        let wide = text::measure(&self.below, size).x;
        text::write(c, at + Vec2::new(-wide * 0.5, 0.22 * u), size, ink(0x9A7650, a), &self.below);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::catch::{Catch, LOW};
    use crate::hud::tests::clear;
    use crate::pet::{Area, Ask, Pet};
    use crate::rig::TILT;
    use crate::util::Now;

    /// The board as it hangs there when it is calm, on a sky so bright.
    fn hangs(u: f32, n: u32, below: &str, gold: bool) -> Canvas {
        let mut c = Canvas::new((3.4 * u) as usize, (3.9 * u) as usize);
        c.px.fill([0xBC, 0xE1, 0xF6, 255]);
        let b = Board { t: 9.0, ..Board::new(n, below.into(), gold) };
        b.draw(&mut c, &Cam::new(1.7 * u, 3.4 * u, u, TILT), [3.1, 0.5, 1.7], 1.0);
        c
    }

    #[test]
    fn a_record_can_be_read() {
        // (So large that hardly any pixel is only half a letter.)
        let one = hangs(400.0, 68, "新纪录！", true);
        let [number, below] = [(86, "新纪录！"), (68, "录纪新！")].map(|(n, below)| clear(&one, &hangs(400.0, n, below, true)));
        assert!(number >= 4.5 && below >= 4.5, "the number {number}, what stands below it {below}");
    }

    /// The strings of the usual one come from a little above the stage. It hangs on them until it is pulled up: they are not gone while
    /// it only sinks.
    #[test]
    fn its_strings_go_with_it() {
        let u = 100.0;
        let mut b = Board { t: 9.0, ..Board::new(51, "最好 200".into(), false) };
        // How many rows of strings are seen above it, and in which row it begins.
        let seen = |b: &Board| {
            let mut c = Canvas::new((3.4 * u) as usize, (4.7 * u) as usize);
            b.draw(&mut c, &Cam::new(1.7 * u, 4.2 * u, u, TILT), [3.9, 0.5, 1.7], 1.0);
            let there = |x: f32, y: usize| c.px[y * c.w + (x * u) as usize][3] > 100;
            let top = (0..c.h).find(|y| there(1.7, *y)).unwrap_or(0);
            ((0..top).filter(|y| (0..20).any(|i| there(2.32 + 0.01 * i as f32, *y))).count(), top)
        };
        let (all, high) = seen(&b);
        assert!(all > 9, "at rest {all} rows");
        b.lift(false);
        let mut n = 0;
        while b.step(1.0 / 60.0) {
            let (rows, top) = seen(&b);
            if top + 1 < high {
                break;
            }
            assert!(10 * rows >= 7 * all, "{n} pictures later {rows} rows of its strings are left, of {all}, and it has not gone up yet");
            n += 1;
        }
        assert!((3..9).contains(&n), "it sinks for {n} pictures");
    }

    /// Plays a whole game on a screen so wide, with such a best before it: how much of the word beside the count is seen (pixels) where
    /// the board will hang and beside that, before it comes; how much is left then; and how many have been caught.
    fn plays(w: f32, best: u32, n: u32) -> ([usize; 2], usize, u32) {
        let now = |t: f32| Now { unix: 1.77e9 + t as f64, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let mut p = Pet::new(7, now(0.0));
        (p.memory.born, p.memory.catch_best) = (1.7e9, best);
        // (As a page does it: small enough for the stage.)
        p.areas = vec![Area { x: 0.0, y: 0.0, w, h: 780.0, scale: (w / 650.0).min(1.0) }];
        p.spot = Vec2::new(w * 0.5, 700.0);
        p.home = p.spot;
        p.play(Box::new(Catch::by_itself()), 0.3);
        let mut t = 0.0;
        let mut go = |p: &mut Pet, secs: f32| {
            let until = t + secs;
            while t < until {
                t += 1.0 / 60.0;
                p.tick(1.0 / 60.0, now(t));
            }
        };
        // Golden or red letters before the blue of the sky.
        let word = |p: &mut Pet| {
            let (u, at, stage) = (p.unit(), p.spot, p.stage().unwrap());
            let (half, top) = (stage.x * 0.5 - 0.1, stage.y - LOW - 0.05);
            let f = p.frame();
            let count = text::measure_rimmed(&n.to_string(), 0.68 * u).x;
            let (lo, hi) = (at + Vec2::new(0.58 - half, 0.55 - top) * u + Vec2::X * count, at + Vec2::new(0.0, 0.89 - top) * u);
            let mut seen = [0; 2];
            for y in lo.y as i32..hi.y as i32 {
                for x in lo.x as i32..hi.x as i32 {
                    let q = f.body.px[(y - f.y) as usize * f.body.w + (x - f.x) as usize];
                    seen[(x as f32 <= at.x - (HALF.x + 0.05) * u) as usize] += (q[0] as i32 - q[2] as i32 > 40) as usize;
                }
            }
            seen
        };
        // (When the game is over, what has come of it is saved.)
        while !p.asks().contains(&Ask::Save) {
            assert!(p.doing() == "catch");
            go(&mut p, 1.0 / 60.0);
        }
        go(&mut p, 0.5);
        let before = word(&mut p);
        go(&mut p, 6.0);
        (before, word(&mut p)[1], p.memory.catch_best)
    }

    /// On a phone the board comes down to where the word beside the count ends, be it a record or not. No half of a word is left
    /// there: it goes. Where there is room for both, it stays.
    #[test]
    fn it_covers_no_half_of_a_word() {
        let n = plays(1280.0, 0, 0).2;
        let mut gone = 0;
        for w in [360.0, 390.0, 700.0, 1280.0] {
            for best in [n - 6, n, n + 2] {
                let ([behind, beside], left, _) = plays(w, best, n);
                let what = format!("{w} wide, {n} after {best}: {behind} pixels of the word where the board will be, {beside} beside that; {left} are left");
                assert!(beside > 0 && left == if behind > 0 { 0 } else { beside }, "{what}");
                gone += (behind > 0) as usize;
            }
        }
        assert!(gone >= 4, "only {gone} boards have come down on a word");
    }
}

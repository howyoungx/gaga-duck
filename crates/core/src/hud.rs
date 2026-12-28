//! What the games show flat on their stage: a card to play on, the count, the best so far, a small cross to stop, a key
//! for people who would rather press the space bar, and at the end a board with the result.
//!
//! None of this ever makes way for anything: the bubble keeps clear of it, and hearts of the bubble (see bubble.rs).
use crate::bubble::{keep_clear, reserve, Rect};
use crate::canvas::{capsule, circle, heart, ink, round_box, tone, Canvas, Coat, SHADE};
use crate::fx::{Bit, Fx};
use crate::paper::{carve, nail, plank};
use crate::rig::Cam;
use crate::text;
use crate::util::{back_out, lerp, smooth, Rng};
use glam::{Mat2, Vec2, Vec4};
use std::cell::RefCell;

/// Places are on the stage: duck units from the spot under the duck's feet, y up.
#[derive(Clone, Debug)]
pub struct Hud {
    /// Middle and half size of the card, with the shade around it.
    pub mid: Vec2,
    pub half: Vec2,
    /// 0 to 1: how much of it is there, and how far it is unrolled (see `spread`).
    pub shown: f32,
    pub open: f32,
    /// A picnic cloth, with checks and stitches. Else the sky is clear.
    pub checks: bool,
    pub count: u32,
    /// How clearly the count is seen: 0 when something else is in its place.
    pub tally: f32,
    /// Shown under the count; 0: no best yet.
    pub best: u32,
    /// A word beside the count, like "还差 3".
    pub note: String,
    /// What has nothing to do with the game takes its place for a while (see `tell`): that, and for so many seconds more.
    news: (String, f32),
    /// The game is about to call three, two, one, or does so already (see `shout`): large, and right where a long word beside the
    /// count would end. Then the news stands on the ground, where nothing else is meanwhile; and there it stays.
    pub calls: bool,
    low: bool,
    /// The count is golden: a record. Paper snips fly when this becomes true.
    pub gold: bool,
    /// A key beside the cross, for those who want to play with the space bar; true: it has been pressed, and the keyboard is
    /// ours. None: no key. It fades in and out by itself.
    pub keys: Option<bool>,
    /// A finger may miss the cross by so much (duck units; see `touch`).
    finger: f32,
    /// What stands below it for a while: at first, and when it has been pressed.
    pub about: [&'static str; 2],
    /// A line on the ground, in the middle of the lower edge: what to do next. It fades in and out by itself, too.
    pub hint: Option<&'static str>,
    /// The result on a board that comes down from above: "23 个！", and what it says to that. The count in the corner makes
    /// way for it, and the best so far moves up there. When it has been read, `lift` it.
    pub board: Option<(String, String)>,
    /// That board on its way up again: what stands on it, is that golden, and how far it is.
    lifts: Option<(String, String, bool, Lift)>,
    /// A game has hung a board of its own there. The count stays in the corner; but the word beside it goes if its end would be
    /// behind that board.
    pub hangs: bool,
    /// Seconds since the count changed, since the note did, and since the board came; how much of the board is there, and how far
    /// the word has gone for that of a game.
    pop: f32,
    said: (String, f32),
    hung: f32,
    told: f32,
    gone: f32,
    key: Key,
    line: Line,
    party: Fx,
    was_gold: bool,
    /// The card, painted once for its size, and the board.
    card: RefCell<Option<(Look, Canvas)>>,
    sign: Sign,
}

/// What the picture of the card depends on: its size in pixels, pixels per duck unit, whether its rim is golden, and
/// whether it has checks.
type Look = (usize, usize, f32, bool, bool);

/// How the key is doing. What it was stays for a moment, while it fades out.
#[derive(Clone, Copy, Debug)]
struct Key {
    /// 0 to 1: how much of it is there, and of the words below it.
    there: f32,
    told: f32,
    words: &'static str,
    /// It is golden: it works.
    on: bool,
    /// Seconds since it came, since it went down, and since it began to work or stopped.
    t: f32,
    hit: f32,
    turned: f32,
}

/// How the line on the ground is doing: what it says, how much of it is there, and seconds since it came and since it was to
/// hop.
#[derive(Clone, Debug, Default)]
struct Line {
    words: String,
    there: f32,
    t: f32,
    hop: f32,
    /// It is the news, and does not wink.
    still: bool,
}

const BROWN: u32 = 0x5B3A1E;
const GOLD: u32 = 0xFFC83D;
/// The rim of golden and of white letters.
const BARK: u32 = 0x6B3A10;
const CORAL: u32 = 0xF0643C;
/// The card is a sticker that lies on the desktop: round corners, a cream rim, and a faint shade around it, so that one
/// sees on a white desktop, too, where it ends. Nothing shows through it, or it would look grey in the dark.
const ROUND: f32 = 0.62;
const RIM: f32 = 0.075;
const HEM: f32 = 0.08;
/// The checks of the picnic cloth: where no stripe runs, where one does, where two cross; on the ground, and under the
/// sky. All of them are deeper than the white of the duck, or it would get lost on them.
const GROUND: [u32; 3] = [0xFFEBD2, 0xFEE2C3, 0xFBD7B1];
const SKY: [u32; 3] = [0xCDE9F8, 0xBCE1F6, 0xA6D6F2];
/// How wide a stripe is.
const STRIPE: f32 = 0.30;
/// How far inside of its edge the seam runs. Below in the middle, where games write what to do next, it stops on both
/// sides so far from the middle, with a small heart: times the size of those letters, which nine of them leave free.
const SEAM: f32 = 0.135;
const GAP: f32 = 5.6;
/// What the key says; from when to when it is told at first what it is for, and for how long what it does (seconds).
const SPACE: &str = "空格";
const TOLD: [f32; 2] = [0.45, 7.0];
const WORKS: f32 = 5.0;
/// So long stands what has nothing to do with the game.
const NEWS: f32 = 2.6;
/// So far to each side of the middle of the upper edge a board may go; and so far above that edge its strings may begin.
const BOARD: f32 = 1.12;
const STRINGS: f32 = 0.20;
/// Half the size of the key, and of the cross.
const KEY: Vec2 = Vec2::new(0.285, 0.155);
const CROSS: f32 = 0.145;
/// So near the cross is as good as on it. And by so much a finger may miss it, times the scale of the smallest letters on a
/// page: 20 of its pixels.
const NEAR: f32 = 0.27;
const FINGER: f32 = 24.0;
/// So high above the lower edge stands the line on the ground, and so high it hops.
const LOW: f32 = 0.25;
const HOP: f32 = 0.10;

impl Hud {
    pub fn new(mid: Vec2, half: Vec2, best: u32) -> Self {
        Hud {
            mid, half, shown: 0.0, open: 1.0, checks: false, count: 0, tally: 1.0, best, note: String::new(), news: (String::new(), 0.0), calls: false, low: false, gold: false,
            keys: None, finger: 0.0, about: [""; 2], hint: None, board: None, lifts: None, hangs: false, pop: 9.0, said: (String::new(), 9.0), hung: 0.0, told: 0.0, gone: 0.0,
            key: Key { there: 0.0, told: 0.0, words: "", on: false, t: 0.0, hit: 9.0, turned: 9.0 },
            line: Line::default(), party: Fx::default(), was_gold: false,
            card: RefCell::new(None), sign: Sign::default(),
        }
    }
    /// The count changes, and jumps up for joy.
    pub fn count(&mut self, n: u32) {
        self.count = n;
        self.pop = 0.0;
    }
    /// Writes a few words beside the count that have nothing to do with the game. False: there is no count that they could stand
    /// beside.
    pub fn tell(&mut self, words: &str) -> bool {
        let seen = self.laid() >= 1.0 && self.tally > 0.5 && self.board.is_none();
        if seen {
            self.news = (words.to_string(), NEWS);
        }
        seen
    }
    /// The news stands beside the count, where the note is else.
    fn beside(&self) -> bool {
        self.news.1 > 0.0 && !self.low
    }
    /// The word beside the count.
    fn word(&self) -> &str {
        if self.beside() { &self.news.0 } else { &self.note }
    }
    /// The space bar went down: so does the key.
    pub fn tap(&mut self) {
        self.key.hit = 0.0;
    }
    /// The board has been read: up it goes. `hurry`: the card is just being rolled up, too.
    pub fn lift(&mut self, hurry: bool) {
        if let Some((big, line)) = self.board.take() {
            self.lifts = Some((big, line, self.gold, Lift::new(hurry)));
        }
    }
    /// The line on the ground hops once, gently: somebody may not have seen it.
    pub fn nudge(&mut self) {
        self.line.hop = 0.0;
    }
    /// What stands on the card just now: on the ground, below the key, beside the count.
    pub fn written(&self) -> [&str; 3] {
        fn seen(words: &str, there: f32) -> &str {
            if there > 0.0 { words } else { "" }
        }
        [seen(&self.line.words, self.line.there), seen(self.key.words, self.key.told), self.word()]
    }
    pub fn step(&mut self, dt: f32) {
        self.pop += dt;
        self.said.1 += dt;
        self.news.1 -= dt;
        self.low = self.news.1 > 0.0 && (self.low || self.calls);
        if self.said.0 != self.word() {
            self.said = (self.word().to_string(), 0.0);
        }
        self.lifts.take_if(|l| !l.3.step(dt));
        self.hung = if self.board.is_some() || self.lifts.is_some() { self.hung + dt } else { 0.0 };
        let news = self.beside();
        let k = &mut self.key;
        k.t = if k.there > 0.0 { k.t + dt } else { 0.0 };
        (k.hit, k.turned) = (k.hit + dt, k.turned + dt);
        if let Some(on) = self.keys.filter(|on| *on != k.on) {
            (k.on, k.hit, k.turned) = (on, 0.0, 0.0);
        }
        let fade = |v: &mut f32, to: bool| *v = (*v + if to { dt / 0.30 } else { -dt / 0.22 }).clamp(0.0, 1.0);
        // Other words come when the last ones are gone.
        let turn = |v: &mut f32, words: &mut &'static str, to: &'static str| {
            if *v <= 0.0 {
                *words = to;
            }
            fade(v, !to.is_empty() && *words == to);
        };
        fade(&mut k.there, self.keys.is_some());
        let about = match self.keys {
            // (They would stand in each other's way.)
            _ if news => "",
            Some(false) if k.t > TOLD[0] && k.t < TOLD[1] => self.about[0],
            Some(true) if k.turned < WORKS => self.about[1],
            _ => "",
        };
        turn(&mut k.told, &mut k.words, about);
        let l = &mut self.line;
        l.t = if l.there > 0.0 { l.t + dt } else { 0.0 };
        l.hop += dt;
        let to = if self.low { &self.news.0 } else { self.hint.unwrap_or_default() };
        if l.there <= 0.0 && l.words != to {
            (l.words, l.still) = (to.to_string(), self.low);
        }
        fade(&mut l.there, !to.is_empty() && l.words == to);
        fade(&mut self.told, self.board.is_some());
        fade(&mut self.gone, self.hangs);
        self.party.step(dt);
        if self.gold && !self.was_gold {
            self.pop = 0.0;
            let mut rng = Rng::new(self.count as u64);
            for i in 0..24 {
                let x = ((i as f32 + 0.5) / 12.0 - 1.0) * self.half.x * 0.7;
                let snip = [0xFF7F9E, GOLD, 0x5CC4F0, 0x7ED08A, 0xB59AF0, 0xFF9F38][i % 6];
                self.party.pop(Bit::Confetti(snip), Vec2::new(self.mid.x + x, self.mid.y + rng.range(-0.1, 0.5) * self.half.y), &mut rng);
            }
        }
        self.was_gold = self.gold;
    }
    /// On a page (see `Pet::letters`) the stage may be small, but a finger is not: how much of the stage that is.
    pub fn touch(&mut self, letters: f32, unit: f32) {
        self.finger = FINGER * letters / unit;
    }
    /// Is this press on the cross? It may miss by a little; by more on a small stage, but not where the key is.
    pub fn closes(&self, at: Vec2) -> bool {
        let by = at - self.cross();
        // Right of it is only the edge: nothing else could be meant. And a finger that comes down beside the stage has been moved
        // onto it by the page, a little downwards, too.
        let far = if by.x > 0.0 { 1.3 } else { 1.0 } * self.finger;
        by.length() < NEAR || by.length() < far && !self.keyed(at)
    }
    /// Is it on the key?
    pub fn keyed(&self, at: Vec2) -> bool {
        self.keys.is_some() && ((at - self.key()).abs() - KEY - 0.07).max_element() < 0.0 && at.distance(self.cross()) >= NEAR
    }
    /// All this lies flat on the picture, however far the camera looks down: people press it where they see it (the other
    /// way round it is `Cam::stage`).
    fn spot(cam: &Cam, p: Vec2) -> Vec2 {
        Vec2::new(cam.x + p.x * cam.unit, cam.y - p.y * cam.unit)
    }
    fn cross(&self) -> Vec2 {
        self.mid + self.half - Vec2::splat(0.40)
    }
    fn key(&self) -> Vec2 {
        self.cross() - Vec2::new(0.56, 0.0)
    }
    /// How big the line on the ground is written, in pixels.
    fn letters(u: f32) -> f32 {
        (0.19 * u).max(13.0)
    }
    /// Where the line on the ground stands, in pixels: its middle, and the size of its letters. Nothing else is there.
    pub(crate) fn ground(&self, cam: &Cam) -> (Vec2, f32) {
        // It hops once, and a little once more.
        let up = |t: f32| (4.0 * t * (1.0 - t)).max(0.0);
        let hop = self.line.hop;
        let at = self.mid + Vec2::Y * (LOW - self.half.y + HOP * (up(hop / 0.34) + 0.35 * up((hop - 0.34) / 0.22)));
        // The news may be a little longer than the seam leaves room for.
        let size = Self::letters(cam.unit);
        let fits = if self.line.still { (9.5 * size / text::measure_rimmed(&self.line.words, size).x.max(1.0)).min(1.0) } else { 1.0 };
        (Self::spot(cam, at), size * fits)
    }
    /// What stands below the key, in pixels: its middle, half how wide it is, and the size of its letters. Where it is longer
    /// than the key it ends below the cross: it has to stay on the card.
    fn below(&self, cross: Vec2, key: Vec2, u: f32) -> (Vec2, f32, f32) {
        let size = (0.185 * u).round().max(12.0);
        let half = text::measure(self.key.words, size).x * 0.5;
        (Vec2::new(key.x.min(cross.x + CROSS * u - half), key.y + (KEY.y + 0.150) * u), half, size)
    }

    /// It is unrolled from the middle to both sides, like a scroll: so far, 0 to 1.
    pub fn spread(&mut self, k: f32) {
        self.open = smooth(0.0, 1.0, k);
        self.shown = smooth(0.0, 0.12, k);
    }
    /// How clearly one sees what is on it: nothing of that is rolled up.
    pub fn laid(&self) -> f32 {
        self.shown * smooth(0.88, 1.0, self.open)
    }

    /// For `Act::behind`: the card. No pixel of the stage is wholly transparent, so that all clicks land on it (but the
    /// outermost ones of the picture stay empty, as everywhere).
    pub fn behind(&self, c: &mut Canvas, cam: &Cam) {
        let size = (self.half * 2.0 * cam.unit).ceil();
        let look: Look = (size.x as usize, size.y as usize, cam.unit, self.keys == Some(true), self.checks);
        let mut kept = self.card.borrow_mut();
        if kept.as_ref().is_none_or(|k| k.0 != look) {
            *kept = Some((look, self.paint(look)));
        }
        let Some((_, card)) = kept.as_ref() else { return };
        let at = (Self::spot(cam, self.mid) - size * 0.5).round();
        if self.shown < 1.0 {
            c.lay(card, at.x as i32, at.y as i32, self.shown);
        }
        let (w, h) = (c.w, c.h);
        let (x0, x1) = (at.x.max(0.0) as usize, ((at.x + size.x).max(0.0) as usize).min(w));
        for y in at.y.max(0.0) as usize..((at.y + size.y).max(0.0) as usize).min(h) {
            let row = &mut c.px[y * w..][x0..x1.max(x0)];
            if self.shown < 1.0 {
                row.iter_mut().for_each(|p| p[3] = p[3].max(1));
            } else {
                // Nothing else is there yet, so it need not be blended.
                let from = (y as f32 - at.y) as usize * card.w + (x0 as f32 - at.x) as usize;
                row.copy_from_slice(&card.px[from..][..row.len()]);
            }
        }
        for x in 0..w {
            (c.px[x], c.px[(h - 1) * w + x]) = ([0; 4], [0; 4]);
        }
        for y in 0..h {
            (c.px[y * w], c.px[(y + 1) * w - 1]) = ([0; 4], [0; 4]);
        }
    }
    /// After that, and after whatever else is painted on the card: what is still rolled up is not to be seen, and at both
    /// ends of the rest is a roll that gets thinner.
    pub fn roll(&self, c: &mut Canvas, cam: &Cam) {
        if self.open >= 1.0 || self.shown <= 0.0 {
            return;
        }
        let u = cam.unit;
        let (mid, half) = (Self::spot(cam, self.mid), (self.half - HEM) * u);
        let to = half.x * self.open;
        for row in c.px.chunks_exact_mut(c.w.max(1)) {
            let (left, right) = ((mid.x - to).max(0.0) as usize, (mid.x + to).max(0.0) as usize);
            for (x, p) in row.iter_mut().enumerate() {
                if x < left || x >= right {
                    *p = [0, 0, 0, p[3].min(1)];
                }
            }
        }
        // As long as the card is high there: its corners are round.
        let inside = (ROUND * u - (half.x - to)).max(0.0);
        let tall = half.y - ROUND * u + ((ROUND * u).powi(2) - inside * inside).max(0.0).sqrt();
        // It shoots up out of the ground before it opens.
        let up = back_out(self.open / 0.02).max(0.0);
        let r = (0.13 - 0.07 * self.open) * u;
        let long = (tall * up).max(r * 0.4);
        let y = mid.y + tall * (1.0 - up);
        let (cream, brown) = (tone(0xFFF9EC), tone(0xE2C79A));
        for x in [mid.x - to, mid.x + to] {
            for py in (y - long - 1.0).max(1.0) as usize..((y + long + 2.0).max(0.0) as usize).min(c.h.saturating_sub(1)) {
                for px in (x - r - 1.0).max(1.0) as usize..((x + r + 2.0).max(0.0) as usize).min(c.w.saturating_sub(1)) {
                    let p = Vec2::new(px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                    let k = p.x / r;
                    let a = (0.5 - round_box(p, Vec2::new(r, long), r * 0.4)).clamp(0.0, 1.0) * smooth(1.0, 0.94, self.open);
                    c.put(px, py, cream.lerp(brown, smooth(-0.2, 1.0, k.abs()).max(smooth(0.1, 0.9, k) * 0.6)) * a);
                }
            }
        }
    }
    fn paint(&self, (w, h, u, golden, checks): Look) -> Canvas {
        let mut c = Canvas::new(w, h);
        let half = Vec2::new(w as f32, h as f32) * 0.5;
        // The spot under the duck's feet, seen from the middle of the card.
        let feet = Vec2::new(-self.mid.x, self.mid.y) * u;
        let (ground, sky) = (GROUND.map(tone), SKY.map(tone));
        let (cream, haze, high) = (tone(0xFFF9EC), tone(0xD8EEF7), tone(0x9FD3F3));
        let [grass, light] = if checks { [0xBFE0A6, 0xDCF0C4] } else { [0xCFE8BE, 0xDFF2D0] }.map(tone);
        let (edge, thread, gold, warm) = (tone(0xFFFDF6), tone(0xEBB07A), tone(GOLD), tone(SHADE));
        let lawn = Vec2::new((self.half.x - HEM) * 0.90, 0.27) * u;
        let (hem, rim, round) = (HEM * u, RIM * u, ROUND * u);
        // Half the size of the card without its round edge; and how far a spot is outside of the card.
        let flat = half - hem - round;
        let gap = GAP * Self::letters(u);
        let out = |p: Vec2| {
            let q = p.abs() - flat;
            (if q.min_element() < 0.0 { q.max_element() } else { q.length() }) - round
        };
        // 1 on a stripe, 0 beside it; one runs through the middle, under the duck.
        let woven = |v: f32| ((((v / (STRIPE * u)).rem_euclid(2.0) - 1.0).abs() - 0.5) * STRIPE * u + 0.5).clamp(0.0, 1.0);
        let across: Vec<f32> = (0..w).map(|x| woven(x as f32 + 0.5 - half.x - feet.x)).collect();
        for (y, row) in c.px.chunks_exact_mut(w.max(1)).enumerate() {
            let py = y as f32 + 0.5 - half.y;
            // In this row: beside a stripe that runs down, and on it.
            let (beside, on) = if checks {
                // The sky begins behind the lawn, in a light haze: blue and apricot alone would make a dull grey there.
                let blue = smooth(0.10 * u, 1.30 * u, feet.y - py);
                let [plain, stripe, cross] = [0, 1, 2].map(|i| ground[i].lerp(sky[i].lerp(tone(0xFDF3E0), (1.0 - blue) * 0.9), smooth(0.0, 0.4, blue)));
                let down = woven(py - feet.y);
                (plain.lerp(stripe, down), stripe.lerp(cross, down))
            } else {
                // From the ground up: cream, haze, blue.
                let up = (feet.y - py) / (feet.y + half.y - hem);
                let air = cream.lerp(haze.lerp(high, smooth(0.25, 1.0, up)), smooth(-0.02, 0.22, up));
                (air, air)
            };
            let near = (py - feet.y) / lawn.y;
            for (x, (px, &a)) in row.iter_mut().zip(&across).enumerate() {
                let p = Vec2::new(x as f32 + 0.5 - half.x, py);
                // A little grain, or so soft a change of colour would show in stripes.
                let grain = (52.982_92 * (0.067_110_56 * x as f32 + 0.005_837_15 * y as f32).fract()).fract() - 0.5;
                let mut colour = beside.lerp(on, a) + Vec4::new(grain, grain, grain, 0.0);
                if near.abs() < 1.0 {
                    let q = Vec2::new((p.x - feet.x) / lawn.x, near);
                    colour = colour.lerp(grass.lerp(light, smooth(0.5, -0.7, q.y + q.x.abs() * 0.3)), smooth(1.0, 0.86, q.length()));
                }
                let d = out(p);
                if d > -0.2 * u {
                    if checks {
                        let sewn = Self::stitch(p, d + SEAM * u, flat, round - SEAM * u, u);
                        let there = if p.y > 0.0 { smooth(-0.03, 0.03, (p.x.abs() - gap) / u) } else { 1.0 };
                        colour = colour.lerp(thread, (0.5 - sewn).clamp(0.0, 1.0) * there);
                    }
                    colour = colour.lerp(edge, smooth(-rim - 1.0, 1.0 - rim, d));
                    let mut body = smooth(1.0, -1.0, d);
                    if golden {
                        // A golden line along the rim, with a glow.
                        let e = (d + rim * 0.5).abs() / (0.020 * u).max(1.0);
                        let g = (1.6 - e).clamp(0.0, 1.0).max(0.45 * (1.0 - e / 5.0).max(0.0).powi(2));
                        (colour, body) = (colour.lerp(gold, g), body.max(g * 0.95));
                    }
                    // The shade is a little longer below.
                    let shade = (1.0 - out(p - Vec2::Y * 0.2 * hem).max(0.0) / hem).clamp(0.0, 1.0);
                    colour = colour * body + warm * (0.17 * shade * shade * (1.0 - body));
                }
                *px = (colour + 0.5).to_array().map(|v| v as u8);
            }
        }
        self.meadow(&mut c, half + feet, lawn, u);
        if checks {
            for side in [-1.0, 1.0] {
                let at = half + Vec2::new(side * (gap - 0.075 * u), half.y - (HEM + SEAM) * u);
                let r = (0.042 * u).max(2.5);
                c.shape(at, r * 2.0, ink(0xE59A5E, 1.0), |p| heart(p, r));
            }
        }
        for p in &mut c.px {
            p[3] = p[3].max(1);
        }
        c
    }
    /// How far a spot is from the stitches along the hem. `out`: how far it is outside of the line they are on, which runs
    /// around `flat` (half the size of the part of the card without its round edge) at a distance of `r`.
    fn stitch(p: Vec2, out: f32, flat: Vec2, r: f32, u: f32) -> f32 {
        let q = p.abs() - flat;
        // How far along the line, from the middle of its upper edge to that of its side.
        let way = if q.x > 0.0 && q.y > 0.0 { flat.x + r * q.x.atan2(q.y) } else if q.y > q.x { p.x.abs() } else { flat.x + 1.571 * r - q.y };
        let step = 0.150 * u;
        let along = ((way / step).fract() - 0.5).abs() * step - 0.026 * u;
        Vec2::new(along.max(0.0), out).length() - (0.014 * u).max(0.55)
    }
    /// Some blades of grass and daisies around the lawn, always the same ones.
    fn meadow(&self, c: &mut Canvas, mid: Vec2, lawn: Vec2, u: f32) {
        for (i, a) in [0.28f32, 0.92, 1.9, 2.42, 3.72, 4.25, 5.10, 5.62].into_iter().enumerate() {
            let at = mid + Vec2::new(a.cos() * 0.93, -a.sin() * 0.80) * lawn;
            for k in [-1.0f32, 0.0, 1.0] {
                let tip = Vec2::new(k * 0.045, -0.085 + 0.02 * k.abs()) * u;
                let foot = Vec2::new(k * 0.020, 0.0) * u;
                c.shape(at, 0.13 * u, ink(0xA5CF8C, 0.95), |p| capsule(p, foot, tip, 0.012 * u));
            }
            if i % 2 == 1 {
                let at = at + Vec2::new(0.10, 0.015) * u;
                for k in 0..5 {
                    let leaf = Vec2::from_angle(k as f32 * 1.257 - 1.57) * 0.026 * u;
                    c.shape(at, 0.07 * u, ink(0xFFFFFF, 1.0), |p| circle(p - leaf, 0.020 * u));
                }
                c.shape(at, 0.04 * u, ink(GOLD, 1.0), |p| circle(p, 0.016 * u));
            }
        }
    }

    /// For `Act::front`.
    pub fn front(&self, c: &mut Canvas, cam: &Cam) {
        let shown = self.laid();
        if shown <= 0.0 {
            return self.lifted(c, cam);
        }
        let u = cam.unit;
        let spot = |p: Vec2| Self::spot(cam, p);
        let corner = self.mid + Vec2::new(-self.half.x, self.half.y);
        // The count begins at the same place whatever it is, and jumps around its own middle.
        let (count, size, small) = (self.count.to_string(), 0.68 * u, 0.205 * u);
        let wide = text::measure_rimmed(&count, size).x;
        let left = spot(corner + Vec2::new(0.48, -0.60));
        // The bubble keeps clear of all this (see bubble.rs), but not while it is being rolled up: in a moment nothing of it is
        // there. The board comes down in the middle of the upper edge, or a game hangs its own one there.
        let stays = self.open >= 1.0;
        let high = if self.told > 0.0 { 1.04 } else { 0.78 };
        if stays {
            reserve(Rect { lo: spot(self.mid + Vec2::new(-BOARD, self.half.y)), hi: spot(self.mid + Vec2::new(BOARD, self.half.y - high)) }, self.told);
        }
        let (cross, key) = (spot(self.cross()), spot(self.key()));
        // The word beside the count is as large as the room up to the buttons allows: how large, and how long it is then.
        let word = self.word();
        let from = wide + 0.13 * u;
        let size_of_word = {
            let to = if self.key.there > 0.0 { key.x - KEY.x * u } else { cross.x - CROSS * u } - 0.10 * u;
            let to = if self.calls { to.min(spot(self.mid).x - 0.34 * u) } else { to };
            let full = small * 1.1;
            full * ((to - left.x - from) / text::measure_rimmed(word, full).x.max(1.0)).clamp(0.5, 1.0)
        };
        let long = if word.is_empty() { 0.0 } else { text::measure_rimmed(word, size_of_word).x };
        if self.tally > 0.5 && stays {
            let beside = if word.is_empty() { 0.0 } else { from - wide + long };
            let below = if self.best > 0 { 0.60 } else { 0.38 } * u;
            keep_clear(Rect { lo: left - Vec2::new(0.06, 0.40) * u, hi: left + Vec2::new(wide + beside, below) });
        }
        let mut end = if self.key.there > 0.0 { key - KEY * u } else { cross - 0.15 * u };
        if self.key.told > 0.0 {
            let (mid, half, _) = self.below(cross, key, u);
            end.x = end.x.min(mid.x - half);
        }
        if stays {
            keep_clear(Rect { lo: end - 0.05 * u, hi: cross + Vec2::new(0.20, if self.key.told > 0.0 { 0.46 } else { 0.20 }) * u });
        }
        // What the board tells need not stand in the corner, too. The count has gone before the best so far moves up to its place,
        // and comes back when that is below it again: neither is ever written over the other.
        let told = smooth(0.5, 1.0, self.told);
        let all = shown * self.tally;
        let a = all * smooth(0.5, 0.0, self.told);
        if a > 0.0 {
            let t = self.pop;
            let jump = if t < 0.05 { smooth(0.0, 0.05, t) } else { smooth(0.14, 0.05, t) - 0.10 * smooth(0.14, 0.18, t) * smooth(0.26, 0.18, t) };
            let (fill, rim) = if self.gold { (ink(GOLD, a), ink(BARK, a)) } else { (ink(BROWN, a), ink(0xFFFFFF, a)) };
            text::write_rimmed(c, left + Vec2::X * wide * 0.5, size * (1.0 + 0.35 * jump), fill, rim, &count);
            // On a narrow stage it would end behind the board that a game has hung up: half of a word is worse than none.
            let ends_behind = left.x + from + long > spot(self.mid).x - BOARD * u;
            let a = if ends_behind { a * (1.0 - smooth(0.0, 1.0, self.gone)) } else { a };
            if !word.is_empty() && a > 0.0 {
                // It pops up, a long one no further than a short one.
                let k = 1.0 + 0.4 * (0.8 * u / long).min(1.0) * (-self.said.1 * 14.0).exp() * (self.said.1 * 26.0).cos();
                // What it says to a record is as golden as the count.
                let (fill, rim) = if self.gold && !self.beside() { (ink(GOLD, a), ink(BARK, a)) } else { (ink(CORAL, a), ink(0xFFFFFF, a)) };
                text::write_rimmed(c, left + Vec2::new(from + long * 0.5, 0.12 * u), size_of_word * k, fill, rim, word);
            }
        }
        if self.best > 0 {
            let words = format!("最好 {}", self.best);
            let at = Vec2::new(lerp(0.02, -0.14, told) * u + text::measure_rimmed(&words, small).x * 0.5, lerp(0.48, -0.20, told) * u);
            text::write_rimmed(c, left + at, small, ink(0x7D5836, all), ink(0xFFFFFF, all), &words);
        }
        self.buttons(c, cross, key, u);
        let l = &self.line;
        if l.there > 0.0 {
            let (at, size) = self.ground(cam);
            let a = shown * smooth(0.0, 1.0, l.there) * if l.still { 1.0 } else { 0.72 + 0.28 * (l.t * 3.0).cos() };
            text::write_rimmed(c, at, size, ink(0x8A6236, a), ink(0xFFFFFF, a), &l.words);
        }
        if let Some((big, line)) = &self.board {
            self.sign.hang(c, spot(self.mid + Vec2::Y * self.half.y), u, (big, line, self.gold), self.hung, shown);
        }
        self.lifted(c, cam);
        self.party.draw(c, cam);
    }
    /// The board that is being pulled up, also while the card is being rolled up below it.
    fn lifted(&self, c: &mut Canvas, cam: &Cam) {
        if let Some((big, line, gold, lift)) = &self.lifts {
            let top = Self::spot(cam, self.mid + Vec2::Y * self.half.y);
            lift.draw(c, top, cam.unit, self.half.x * self.open, |c, top| self.sign.hang(c, top, cam.unit, (big, line, *gold), self.hung, self.shown));
        }
    }

    fn buttons(&self, c: &mut Canvas, cross: Vec2, key: Vec2, u: f32) {
        let a = self.laid();
        let coat = Coat { top: 0xFFFFFF, low: 0xFBEBCF, rim: ink(0xE3BE8A, 1.0), wide: (0.012 * u).max(1.0), soft: 0.05 * u, shade: 0.28 };
        let r = CROSS * u;
        let arm = Vec2::splat(r * 0.36);
        c.thing(cross, Vec2::splat(r), &coat, a, |p| (circle(p, r), 0.0));
        c.shape(cross, r, ink(0x8A5A34, a), |p| capsule(p, -arm, arm, r * 0.15).min(capsule(p, arm.perp(), -arm.perp(), r * 0.15)));
        let k = &self.key;
        let a = a * smooth(0.0, 1.0, k.there);
        if a <= 0.0 {
            return;
        }
        // It lets people see that it can be pressed: by itself it goes down twice, and once more.
        let bump = |t: f32| smooth(0.0, 0.05, t) * smooth(0.22, 0.10, t);
        let shows = if k.on { 0.0 } else { [0.95, 1.30, 3.70, 4.05].iter().fold(0.0, |m: f32, at| m.max(bump(k.t - at))) };
        let down = bump(k.hit).max(shows);
        // The body of the key, and on it the plate that one presses, a little smaller.
        let half = KEY * u * (0.86 + 0.14 * k.there);
        let (side, face, edge) = if k.on { ([0xF0A92C, 0xD88A16], [0xFFEDA6, 0xFFCB45], 0xA8660E) } else { ([0xEBCB9A, 0xDCB27A], [0xFFFFFF, 0xFFF3DE], 0xB58750) };
        let body = Coat { top: side[0], low: side[1], rim: ink(edge, 0.85), wide: (0.010 * u).max(0.9), soft: 0.05 * u, shade: 0.28 };
        c.thing(key, half, &body, a, |p| (round_box(p, half, 0.080 * u), 0.0));
        let plate = half - Vec2::new(0.026, 0.034) * u;
        let at = key + Vec2::Y * (0.030 * down - 0.022) * u;
        let top = Coat { top: face[0], low: face[1], rim: ink(edge, 0.0), wide: 0.0, soft: 0.022 * u, shade: 0.16 * (1.0 - down) };
        c.thing(at, plate, &top, a, |p| (round_box(p, plate, 0.062 * u), 0.0));
        let (below, _, size) = self.below(cross, key, u);
        text::write(c, at - Vec2::X * text::measure(SPACE, size).x * 0.5, size, ink(0x7A4A22, a), SPACE);
        if k.told > 0.0 {
            let a = a * k.told;
            text::write_rimmed(c, below, size, ink(0x7D5836, a), ink(0xFFFFFF, a), k.words);
        }
    }
}

/// How a board goes when it has been read: its strings give a little, and then they pull it up, faster and faster, over the upper
/// edge of the stage.
#[derive(Clone, Copy, Debug)]
pub struct Lift {
    t: f32,
    /// This long it takes.
    len: f32,
}

impl Lift {
    /// `hurry`: the stage is just being rolled up, too. (Else it is not much slower: the duck may already jump below it.)
    pub fn new(hurry: bool) -> Self {
        Lift { t: 0.0, len: if hurry { 0.16 } else { 0.20 } }
    }
    /// False: nothing of it is seen any more.
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        self.t < self.len
    }
    /// How much is left of what stands on the ground about it.
    pub fn left(&self) -> f32 {
        smooth(0.10, 0.0, self.t)
    }
    /// `hang` draws the board as it would hang there: into which picture, and where in that the middle of the upper edge of the
    /// stage is (pixels), which is at `top` in `c`. On its way it is only seen on the card: not on its rim, nor further than
    /// `wide` to each side of the middle, where that is rolled up.
    pub fn draw(&self, c: &mut Canvas, top: Vec2, u: f32, wide: f32, hang: impl FnOnce(&mut Canvas, Vec2)) {
        let k = self.t / self.len;
        let up = 1.12 * k * k * (2.0 * k - 1.0);
        let at = (top - Vec2::new(wide.clamp(0.1, 1.7), STRINGS) * u).floor();
        let mut own = Canvas::new((2.0 * (top.x - at.x)) as usize, (1.6 * u) as usize);
        hang(&mut own, top - at - Vec2::Y * up * u);
        // (While it still hangs there its strings come from as far up as ever.)
        let rim = Vec2::new(STRINGS + HEM, STRINGS + HEM + RIM) * u * smooth(0.0, 0.20, up);
        let w = own.w.max(1);
        for (y, row) in own.px.chunks_exact_mut(w).enumerate().take(rim.y as usize) {
            let k = smooth(rim.x, rim.y, y as f32);
            row.iter_mut().for_each(|p| *p = p.map(|v| (v as f32 * k) as u8));
        }
        c.lay(&own, at.x as i32, at.y as i32, 1.0);
    }
}

/// The wooden board with the result, let down on two strings: that of the rope game, and in the other one that of a record. It
/// is painted once.
#[derive(Clone, Debug, Default)]
pub struct Sign(RefCell<Option<(String, Canvas)>>);

impl Sign {
    /// So far down it reaches from where it hangs, in duck units.
    pub const DEEP: f32 = 1.01;
    /// `top`: the middle of the upper edge of the stage, from where it hangs, in pixels. `said`: how many, what it says to that,
    /// and whether it is a record. `t`: seconds since it came.
    pub fn hang(&self, c: &mut Canvas, top: Vec2, u: f32, said: (&str, &str, bool), t: f32, a: f32) {
        let (big, line, gold) = said;
        let key = format!("{big}\n{line}\n{u}{gold}");
        let mut kept = self.0.borrow_mut();
        if kept.as_ref().is_none_or(|k| k.0 != key) {
            *kept = Some((key, Self::board(big, line, gold, u)));
        }
        let Some((_, px)) = kept.as_ref() else { return };
        // It drops down on its strings, bounces, and swings until it is calm.
        let drop = 1.0 - (-6.5 * t).exp() * (12.0 * t).cos();
        let swing = Mat2::from_angle((-1.7 * t).exp() * (5.2 * t).sin() * 0.075);
        let from = Vec2::new(px.w as f32 * 0.5, 0.0);
        // (On whole pixels, or its small letters would be blurred when it is calm.)
        let to = (top + 1.0 - from).round() + from;
        c.place(px, from, to, swing * Mat2::from_diagonal(Vec2::new(0.6 + 0.4 * drop.min(1.0), drop)), a * smooth(0.0, 0.1, t));
    }
    fn board(big: &str, line: &str, gold: bool, u: f32) -> Canvas {
        let (large, small) = (0.50 * u, (0.185 * u).round().max(12.0));
        // (The number is as high as the nails, and stays between them.)
        let wide = (text::measure_rimmed(big, large).x + 0.56 * u).max(text::measure(line, small).x + 0.44 * u);
        let half = Vec2::new(wide.max(1.7 * u) * 0.5, 0.41 * u).round();
        let (pad, string) = ((0.12 * u).ceil(), (0.19 * u).round());
        let mut c = Canvas::new((2.0 * (half.x + pad)) as usize, (string + 2.0 * half.y + pad) as usize);
        let mid = Vec2::new(half.x + pad, string + half.y);
        let end = half.x - 0.20 * u;
        for x in [-end, end] {
            // The strings come out of nowhere at the edge of the stage.
            let coat = Coat { top: 0xFFF3DA, low: 0xF3DDB4, rim: ink(0xA77444, 0.9), wide: (0.008 * u).max(0.8), soft: 0.03 * u, shade: 0.2 };
            c.thing(Vec2::new(mid.x + x, string * 0.5), Vec2::new(0.02 * u, string * 0.5), &coat, 1.0, |p| (p.x.abs() - 0.016 * u, 0.0));
        }
        let fade = 0.12 * u;
        for (i, p) in c.px.iter_mut().enumerate().take(fade as usize * (2.0 * (half.x + pad)) as usize) {
            let k = (i / (2.0 * (half.x + pad)) as usize) as f32 / fade;
            *p = p.map(|v| (v as f32 * k) as u8);
        }
        plank(&mut c, mid, half, 0.15 * u, u * 0.012, false);
        for x in [-end, end] {
            nail(&mut c, mid + Vec2::new(x, -half.y + 0.10 * u), 0.030 * u);
        }
        text::write_rimmed(&mut c, mid - Vec2::Y * 0.11 * u, large, ink(if gold { GOLD } else { 0xFFFDF4 }, 1.0), ink(BARK, 1.0), big);
        carve(&mut c, mid + Vec2::new(-text::measure(line, small).x * 0.5, 0.255 * u), small, line);
        c
    }
}

/// A big word pops up for `len` seconds, `t` of them ago: "3", "2", "1". `at` and `size` in pixels.
pub fn shout(c: &mut Canvas, at: Vec2, size: f32, t: f32, len: f32, shown: f32, words: &str) {
    let grow = back_out(t / 0.12) * smooth(0.0, 0.08, len - t);
    if grow > 0.15 {
        text::write_rimmed(c, at, size * grow, ink(0xF2643A, shown), ink(0xFFFFFF, shown), words);
    }
}

/// A little cloud, as they float over the card. `mid`: pixels; `half`: half its width in pixels; `who`: no two are alike.
pub fn cloud(c: &mut Canvas, mid: Vec2, half: f32, who: f32, a: f32) {
    if half < 2.0 || a < 0.01 {
        return;
    }
    let w = |k: f32| 0.05 * (who * 2.4 + k * 1.7).sin();
    let puffs = [
        (Vec2::new(-0.62, 0.10 + w(0.0)), 0.30),
        (Vec2::new(-0.24 + w(1.0), -0.12), 0.41 + w(2.0)),
        (Vec2::new(0.26, -0.06 + w(3.0)), 0.38 + w(4.0)),
        (Vec2::new(0.66 + w(5.0), 0.12), 0.27),
        (Vec2::new(0.0, 0.16), 0.36),
    ];
    let (white, low, dusk) = (tone(0xFFFFFF), tone(0xCFDDF2), tone(0x7E93B8));
    let part = |from: f32, to: f32, n: usize| (from.max(0.0) as usize).min(n)..((to.max(0.0) as usize) + 1).min(n);
    for y in part(mid.y - 0.72 * half, mid.y + 0.47 * half, c.h) {
        for x in part(mid.x - 1.12 * half, mid.x + 1.12 * half, c.w) {
            let q = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid) / half;
            let mut d = 9.0f32;
            for (m, r) in puffs {
                let e = (q - m).length() - r;
                let h = (0.10 - (d - e).abs()).max(0.0) / 0.10;
                d = d.min(e) - h * h * 0.025;
            }
            // Flat below, like all clouds; and with a little shade around it, or it would be lost before a pale haze.
            d = d.max(q.y - 0.36);
            let inside = (0.5 - d * half).clamp(0.0, 1.0);
            let shade = 0.30 * (1.0 - (d / 0.10).clamp(0.0, 1.0)).powi(2);
            let body = white.lerp(low, smooth(-0.30, 0.42, q.y));
            c.put(x, y, dusk.lerp(body, inside) * (a * lerp(shade, 1.0, inside)));
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::pet::{Area, Ask, Means, Pet, Pointer};
    use crate::util::Now;

    /// How clearly letters stand out from what is around them: 1 not at all, 21 black on white; people who do not see well
    /// need 4.5 (WCAG 2). `other` is the same picture, but for those letters.
    pub(crate) fn clear(one: &Canvas, other: &Canvas) -> f32 {
        let part = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        let light = |p: &[u8; 4]| 0.2126 * part(p[0]) + 0.7152 * part(p[1]) + 0.0722 * part(p[2]) + 0.05;
        let mut all: Vec<f32> = one.px.iter().zip(other.px.iter()).filter(|(a, b)| a != b).map(|(a, _)| light(a)).collect();
        all.sort_by(f32::total_cmp);
        // The dark ones and the light ones of them, each as most are.
        let n = all.len();
        let k = all.partition_point(|l| l * l < all[0] * all[n - 1]);
        all[(k + n) / 2] / all[k / 2]
    }

    fn stage() -> (Hud, Cam) {
        let (mid, half) = (Vec2::new(0.0, 1.43), Vec2::new(2.76, 1.90));
        (Hud::new(mid, half, 41), Cam::new(half.x * 60.0, (mid.y + half.y) * 60.0, 60.0, 0.0))
    }

    #[test]
    fn every_pixel_of_the_stage_catches_a_press() {
        let (mut h, cam) = stage();
        for (checks, k) in [0.0, 0.0005, 0.03, 0.3, 0.8, 0.98, 1.0].into_iter().flat_map(|k| [(false, k), (true, k)]) {
            h.checks = checks;
            h.spread(k);
            let mut c = Canvas::new((h.half.x * 120.0) as usize, (h.half.y * 120.0) as usize);
            h.behind(&mut c, &cam);
            h.roll(&mut c, &cam);
            let (w, high) = (c.w, c.h);
            let inside = |i: usize| i % w > 0 && i % w < w - 1 && i / w > 0 && i / w < high - 1;
            assert!(c.px.iter().enumerate().all(|(i, p)| (p[3] > 0) == inside(i)), "{k}");
            // What cannot be seen has no colour either.
            assert!(k > 0.0 || c.px.iter().all(|p| *p == [0, 0, 0, p[3].min(1)]));
            h.front(&mut c, &cam);
        }
    }

    /// On a dark desktop it would look grey, on a white one nobody would see where it ends.
    #[test]
    fn nothing_shows_through_the_card_and_a_faint_shade_lies_around_it() {
        let (mut h, cam) = stage();
        h.shown = 1.0;
        for (keys, checks) in [(None, false), (None, true), (Some(true), false)] {
            (h.keys, h.checks) = (keys, checks);
            let mut c = Canvas::new((h.half.x * 120.0) as usize, (h.half.y * 120.0) as usize);
            h.behind(&mut c, &cam);
            let (w, mid) = (c.w, Vec2::new(c.w as f32, c.h as f32) * 0.5);
            for (i, p) in c.px.iter().enumerate() {
                let at = Vec2::new((i % w) as f32 + 0.5, (i / w) as f32 + 0.5) - mid;
                // Pixels outside of its edge. (It lies on whole ones: up to one beside the place where it should.)
                let d = round_box(at, mid - HEM * 60.0, ROUND * 60.0);
                assert!(p[3] == 255 || d > -2.0, "{at} {p:?}");
                assert!(p[3] <= 45 || d < 2.0 || keys.is_some(), "{at} {p:?}");
                assert!(p[..3].iter().all(|v| *v <= p[3]), "{at} {p:?}");
            }
        }
    }

    #[test]
    fn the_cross_and_the_key() {
        let (mut h, mut cam) = stage();
        let corner = h.mid + h.half;
        assert!(h.closes(corner - Vec2::splat(0.40)) && h.closes(corner - Vec2::new(0.20, 0.48)));
        assert!(!h.closes(h.mid) && !h.closes(corner - Vec2::new(0.98, 0.38)));
        assert!(!h.keyed(h.key()));
        h.keys = Some(false);
        assert!(h.keyed(h.key()) && !h.closes(h.key()) && !h.keyed(h.cross()) && !h.keyed(h.mid));
        // Both can be pressed all over, also when the camera looks down on the stage.
        cam = Cam::new(cam.x, cam.y, cam.unit, 0.21);
        let mut c = Canvas::new(330, 210);
        h.shown = 1.0;
        h.step(1.0);
        h.buttons(&mut c, Hud::spot(&cam, h.cross()), Hud::spot(&cam, h.key()), cam.unit);
        for (i, p) in c.px.iter().enumerate().filter(|p| p.1[3] == 255) {
            let at = cam.stage(Vec2::new((i % 330) as f32 + 0.5, (i / 330) as f32 + 0.5));
            assert!(h.closes(at) || h.keyed(at) || at.y < h.key().y - KEY.y, "{at} {p:?}");
        }
    }

    /// On a low telephone the stage is so small that its cross is no larger than a crumb. A finger that comes down 20 pixels beside
    /// it has hit it all the same, in both games; anywhere else on the stage a press is one for the game.
    #[test]
    fn a_finger_finds_the_cross_on_a_small_stage() {
        let noon = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let (mut p, mut t, mut bad) = (Pet::new(7, noon), 0.0f64, Vec::new());
        // Presses so many pixels beside the cross, or at a place of the stage: is the game over soon after that, and how high has
        // the duck jumped meanwhile?
        let mut press = |name: &str, with: &str, u: f32, by: Vec2, at: Option<Vec2>| {
            p.means = Means::Touch;
            p.letters = 0.85;
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 6.6 * u.max(56.0), h: 600.0, scale: u / 100.0 }];
            p.spot = Vec2::new(p.areas[0].w * 0.5, 600.0);
            p.come_home();
            p.home = p.spot;
            p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
            let mut run = |p: &mut Pet, secs: f32| (0..(secs * 60.0) as usize).fold(0.0f32, |high, _| {
                t += 1.0 / 60.0;
                p.tick(1.0 / 60.0, noon.later(t));
                high.max(p.pose().at.y)
            });
            run(&mut p, 3.0);
            let size = p.stage().unwrap();
            let corner = if name == "rope" { Vec2::new(2.9075, 3.4925) } else { Vec2::new(0.5 * size.x - 0.1, size.y - 0.55) };
            let (feet, unit) = (p.spot, p.unit());
            let on = |q: Vec2| feet + Vec2::new(q.x, -q.y) * unit;
            // What comes down beside the cloth the page moves onto it before it is a press: it looks around in rings, and then goes
            // a little further (`aim` in crates/web).
            let edge = on(corner);
            let cloth = |q: &Vec2| q.x < edge.x - 1.0 && q.y > edge.y + 1.0;
            let at = at.map_or(on(corner - 0.40) + by, |at| on(at * corner));
            let mut around = (0..48).map(|i| (16.0 * (1 + i / 16) as f32 / 3.0, Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0)));
            let at = if cloth(&at) { at } else { around.find(|(r, way)| cloth(&(at + way * r))).map_or(at, |(r, way)| at + way * (r + 3.0)) };
            assert!(p.pointer(Pointer::Down(at)), "{name} at {u} pixels: nothing is there to press, {by:.0} beside the cross");
            p.pointer(Pointer::Up(at));
            let high = run(&mut p, 0.6);
            run(&mut p, 3.4);
            (p.stage().is_none(), high)
        };
        for (name, with) in [("rope", "game"), ("catch", "")] {
            for u in [27.0, 32.5, 40.2, 60.0, 100.0] {
                for i in 0..16 {
                    let by = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0) * 19.9;
                    if !press(name, with, u, by, None).0 {
                        bad.push(format!("{name} at {u} pixels: {by:.0} beside the cross"));
                    }
                }
                // In the middle, on both sides, and in the right half further up, down to the ground.
                for at in [Vec2::new(0.0, 0.5), Vec2::new(-0.5, 0.4), Vec2::new(0.5, 0.4), Vec2::new(0.45, 0.8), Vec2::new(0.85, 0.35), Vec2::new(0.0, 0.85)] {
                    let (over, high) = press(name, with, u, Vec2::ZERO, Some(at));
                    if over || name == "rope" && high < 0.2 {
                        bad.push(format!("{name} at {u} pixels, a press at {at} of the stage: over {over}, it jumps {high:.2} high"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// With a mouse there is a key beside the cross. On a small stage a press on it is for the key, however near that is; and where
    /// the stage is large, or there is no page, everything is as it always was.
    #[test]
    fn beside_a_small_cross_the_key_keeps_its_presses() {
        let (mut h, _) = stage();
        h.keys = Some(false);
        let places: Vec<Vec2> = (0..60 * 40).map(|i| h.mid + h.half - Vec2::new((i % 60) as f32, (i / 60) as f32) * 0.04).collect();
        let all = |h: &Hud| places.iter().map(|at| (h.closes(*at), h.keyed(*at))).collect::<Vec<_>>();
        let was = all(&h);
        for (letters, unit) in [(0.0, 74.0), (0.85, 100.0), (1.7, 200.0)] {
            h.touch(letters, unit);
            assert!(all(&h) == was, "{unit} pixels");
        }
        h.touch(0.85, 27.0);
        let now = all(&h);
        assert!(now.iter().zip(&was).all(|(n, w)| n.1 == w.1 && !(n.0 && n.1) && (n.0 || !w.0)));
        assert!(now.iter().filter(|n| n.0).count() > 2 * was.iter().filter(|w| w.0).count());
    }

    #[test]
    fn a_record_is_a_party_once() {
        let (mut h, _) = stage();
        h.step(0.01);
        assert!(!h.party.lively());
        h.gold = true;
        h.step(0.01);
        assert!(h.party.lively());
        (0..80).for_each(|_| h.step(0.1));
        assert!(!h.party.lively());
    }

    /// The count and the word beside it, at the proudest moment of all; also while an answer to something else stands on the
    /// ground. (So large that hardly any pixel is only half a letter.)
    #[test]
    fn what_stands_in_the_corner_at_a_record_can_be_read() {
        let u = 400.0;
        for answer in [false, true] {
            let seen = |count: u32, note: &str| {
                let mut h = Hud { shown: 1.0, count, note: note.into(), gold: true, was_gold: true, calls: answer, ..Hud::new(Vec2::new(0.0, 1.43), Vec2::new(2.76, 1.90), 41) };
                assert!(!answer || h.tell("拍好了，在下载里"));
                (0..60).for_each(|_| h.step(1.0 / 60.0));
                assert_eq!(h.written(), [if answer { "拍好了，在下载里" } else { "" }, "", note]);
                let mut c = Canvas::new((2.6 * u) as usize, (1.4 * u) as usize);
                c.px.fill([0xA6, 0xD6, 0xF2, 255]);
                h.front(&mut c, &Cam::new(2.76 * u, 3.33 * u, u, 0.0));
                c
            };
            for (what, other) in [("the count", seen(86, "新纪录！")), ("the word", seen(68, "录纪新！"))] {
                let k = clear(&seen(68, "新纪录！"), &other);
                assert!(k >= 4.5, "{what} at a record, with an answer {answer}: {k:.2}");
            }
        }
    }

    #[test]
    fn the_board_tells_the_count() {
        let (mut h, cam) = stage();
        h.shown = 1.0;
        let seen = |h: &mut Hud, n: u32| {
            h.count = n;
            let mut c = Canvas::new(330, 210);
            h.front(&mut c, &cam);
            c.px.to_vec()
        };
        h.board = Some(("128 个！".into(), "有点东西吧。".into()));
        h.step(0.1);
        assert!(seen(&mut h, 128) != seen(&mut h, 5));
        // When it hangs there, nothing is left in the corner that it could cover.
        (0..9).for_each(|_| h.step(0.1));
        assert!(seen(&mut h, 128) == seen(&mut h, 5));
        h.board = None;
        (0..9).for_each(|_| h.step(0.1));
        assert!(seen(&mut h, 128) != seen(&mut h, 5));
    }

    /// Also while the board comes and goes the two lines in the corner are never written over each other: they are as far apart as
    /// when they stand there.
    #[test]
    fn the_count_and_the_best_make_way_for_each_other() {
        let (mut h, _) = stage();
        let u = 100.0;
        let cam = Cam::new(h.half.x * u, (h.mid.y + h.half.y) * u, u, 0.0);
        (h.shown, h.count) = (1.0, 23);
        let (mut both, mut rest) = (0, 0);
        for i in 0..80 {
            if i % 40 == 5 {
                h.board = if i < 40 { Some(("23 个！".into(), "有点东西吧。".into())) } else { None };
            }
            h.step(1.0 / 60.0);
            // What is seen of each of them, without the board.
            let seen = |best: u32, told: f32| {
                let h = Hud { best, told, board: None, ..h.clone() };
                let mut c = Canvas::new((2.4 * u) as usize, (1.4 * u) as usize);
                c.px.fill([0xA6, 0xD6, 0xF2, 255]);
                h.front(&mut c, &cam);
                c.px.to_vec()
            };
            let [none, count] = [1.0, h.told].map(|told| seen(0, told));
            let best = seen(41, h.told);
            let over = none.iter().zip(&count).zip(&best).filter(|((n, c), b)| n != c && b != c).count();
            // (Their rims touch.)
            rest = if i == 0 { over } else { rest };
            assert!(over <= rest, "{:.2} s after the board has come or gone: {over} pixels of one lie on the other, and {rest} when both are at rest", (i % 40 - 5) as f32 / 60.0);
            both += (count != none) as usize;
        }
        assert!((40..75).contains(&both), "the count was seen in {both} pictures");
    }

    /// How a game is left when its board hangs there.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Out {
        Tap,
        Key,
        Cross,
        /// Nobody does anything any more.
        Late,
        /// Something from the menu takes its place.
        Other,
    }

    /// A game of `name` is over and its board hangs there; `way` out. Picture by picture, from the last one before that on until
    /// nothing is left of the board: how far down it reaches from the upper edge of the stage, and how much of that edge is not empty
    /// (duck units).
    fn goes(name: &str, with: &str, best: u32, wide: f32, way: Out) -> Vec<[f32; 2]> {
        let noon = |t: f64| Now { unix: 1.77e9 + t, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let (mut p, mut t) = (Pet::new(7, noon(0.0)), 0.0);
        (p.memory.born, p.memory.catch_best, p.memory.rope_best) = (1.7e9, best, best);
        (p.memory.jumps, p.means) = (100, Means::Page);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: 860.0, scale: (wide / 650.0).min(1.0) }];
        p.spot = Vec2::new(wide * 0.5, 700.0);
        p.come_home();
        p.home = p.spot;
        p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
        let mut go = |p: &mut Pet| {
            t += 1.0 / 60.0;
            p.tick(1.0 / 60.0, noon(t));
            t
        };
        // (When it is over, what has come of it is saved.)
        while name == "catch" && !p.asks().contains(&Ask::Save) {
            assert!(go(&mut p) < 80.0, "it never ends");
        }
        (0..240).for_each(|_| { go(&mut p); });
        let size = p.stage().unwrap();
        let corner = if name == "rope" { Vec2::new(2.9075, 3.4925) } else { Vec2::new(size.x * 0.5 - 0.1, size.y - 0.55) };
        let look = |p: &mut Pet| {
            let (u, at) = (p.unit(), p.spot);
            let (left, top) = (at.x - 0.80 * u, at.y - corner.y * u);
            let f = p.frame();
            let px = |x: f32, y: f32| f.body.px[(y - f.y as f32) as usize * f.body.w + (x - f.x as f32) as usize];
            // Wood, strings and cream are warm, the sky is not. Beside its letters.
            let warm = |x: f32, y: f32| { let q = px(x, y); q[3] > 200 && q[0] as i32 > q[2] as i32 + 3 };
            let row = |y: f32| (0..10).filter(|i| warm(left + 0.016 * u * *i as f32, y)).count() >= 6;
            // (Below the rim of the card, and the seam of the cloth.)
            let far = (26..125).rev().map(|k| k as f32 * 0.01).find(|k| row(top + k * u)).unwrap_or(0.0);
            let out = (0..200).filter(|i| px(at.x + (*i as f32 - 100.0) * 0.012 * u, top + 0.02 * u)[3] > 60).count();
            [far, out as f32 * 0.012]
        };
        let mut all = vec![look(&mut p)];
        let on = |p: &Pet, q: Vec2| p.spot + Vec2::new(q.x, -q.y) * p.unit();
        match way {
            Out::Tap => p.pointer(Pointer::Down(on(&p, Vec2::new(0.2, 1.0)))),
            Out::Cross => p.pointer(Pointer::Down(on(&p, corner - 0.40))),
            Out::Key => p.pointer(Pointer::Key),
            Out::Other => { p.play(crate::acts::by_name("feed", "").unwrap(), 0.0); true }
            Out::Late => true,
        };
        while all[all.len() - 1][0] > 0.0 {
            assert!(all.len() < 600, "{name}, {way:?}: it hangs there for ever");
            go(&mut p);
            all.push(look(&mut p));
        }
        // (Up to then it has only hung there.)
        all.split_off(if way == Out::Late { all.len().saturating_sub(20) } else { 0 })
    }

    /// It hangs on two strings: they give a little, and then they pull it up over the edge of the stage. It is gone in no time, but
    /// not from one picture to the next.
    #[test]
    fn a_board_is_pulled_up_on_its_strings() {
        let (mut bad, mut looked) = (Vec::new(), 0);
        for (name, with, best) in [("rope", "end:fly", 41), ("rope", "end:toss", 41), ("catch", "itself", 200), ("catch", "itself", 0)] {
            for (way, wide) in [(Out::Tap, 1600.0), (Out::Key, 1600.0), (Out::Cross, 1600.0), (Out::Late, 1600.0), (Out::Other, 1600.0), (Out::Tap, 390.0), (Out::Other, 390.0)] {
                if way == Out::Key && name == "catch" {
                    continue;
                }
                let all = goes(name, with, best, wide, way);
                let (hung, gone) = (all[0][0], all.len() - 1);
                let sinks = all.iter().map(|a| a[0]).fold(0.0, f32::max) - hung;
                let fast = all.windows(2).map(|w| w[0][0] - w[1][0]).fold(0.0, f32::max);
                // (A shade lies there already, and two strings go up there.)
                let out = all[1..].iter().map(|a| a[1]).fold(0.0, f32::max) - all[0][1];
                let what = format!("{name} {with} after {best}, {way:?}, {wide} wide: it hangs {hung:.2} deep, sinks by {sinks:.3}, goes up by {fast:.2} at once, is gone after {gone} pictures; {out:.2} more of the edge is not empty");
                println!("{what}");
                if hung < 0.70 || !(0.005..0.09).contains(&sinks) || fast > 0.60 || !(8..=20).contains(&gone) || out > 0.2 {
                    bad.push(what);
                }
                looked += 1;
            }
        }
        assert!(looked > 20 && bad.is_empty(), "{bad:#?}");
    }

    /// So many seconds after it was asked to play, on a screen so wide: it and its stage; and what makes the clock go on by 1/60 s.
    fn amid(name: &str, with: &str, secs: f32, wide: f32) -> (Pet, impl FnMut(&mut Pet)) {
        let noon = |t: f64| Now { unix: 1.77e9 + t, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let (mut p, mut t) = (Pet::new(7, noon(0.0)), 0.0);
        (p.memory.born, p.memory.catch_best, p.memory.rope_best) = (1.7e9, 41, 41);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: 860.0, scale: (wide / 650.0).min(1.0) }];
        p.spot = Vec2::new(wide * 0.5, 700.0);
        p.come_home();
        p.home = p.spot;
        p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
        let mut go = move |p: &mut Pet| {
            t += 1.0 / 60.0;
            p.tick(1.0 / 60.0, noon(t));
        };
        (0..(secs * 60.0) as usize).for_each(|_| go(&mut p));
        (p, go)
    }

    /// The other game is chosen, or the same one again, while the stage of the last one is still there, with its board or in the middle of
    /// it: that is rolled up first, picture by picture, and then the next one comes. Neither lies on the other, and no stage vanishes at
    /// once.
    #[test]
    fn one_stage_is_put_away_before_the_next_one_comes() {
        let mut bad = Vec::new();
        for (name, with, secs) in [("rope", "end:fly", 3.0), ("rope", "", 3.0), ("catch", "itself", 47.0), ("catch", "itself", 12.0)] {
            for (next, wide) in [("rope", 1600.0), ("catch", 1600.0), ("rope", 390.0), ("catch", 390.0)] {
                let (mut p, mut go) = amid(name, with, secs, wide);
                // How wide the stage is, on the ground before their feet.
                let look = |p: &mut Pet| {
                    let (u, at) = (p.unit(), p.spot);
                    let f = p.frame();
                    let y = (at.y + 0.40 * u - f.y as f32) as usize;
                    f.body.px[y * f.body.w..][..f.body.w].iter().filter(|q| q[3] > 200).count() as f32 / u
                };
                let mut all = vec![look(&mut p)];
                p.play(crate::acts::by_name(next, "").unwrap(), 0.3);
                for _ in 0..150 {
                    go(&mut p);
                    all.push(look(&mut p));
                }
                let falls = all.windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max) / all[0];
                let (gone, least) = all.iter().enumerate().fold((0, f32::MAX), |m, (i, w)| if *w < m.1 { (i, *w) } else { m });
                let what = format!("{name} {with} for {secs} s, then {next}, {wide} wide: the stage is {:.2} wide, falls by {:.0}% at once, is {least:.2} wide after {gone} pictures, and in the end {:.2}", all[0], falls * 100.0, all[150]);
                println!("{what}");
                if all[0] < 3.0 || falls > 0.12 || least > 0.02 || !(15..22).contains(&gone) || all[150] < 3.0 {
                    bad.push(what);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Fingers close on a stage that is just being rolled up, and pull: the duck stays where it is, and so does its home, whatever has been
    /// chosen. The press is ours all the same, and not that of what lies below.
    #[test]
    fn a_stage_that_is_rolled_up_takes_nobody_along() {
        for (name, with, secs) in [("rope", "", 3.0), ("catch", "itself", 12.0)] {
            for next in ["rope", "catch", "feed"] {
                let (mut p, mut go) = amid(name, with, secs, 1600.0);
                p.play(crate::acts::by_name(next, "").unwrap(), 0.3);
                (0..6).for_each(|_| go(&mut p));
                p.frame();
                let (home, at) = (p.home, p.spot + Vec2::new(-0.9, 0.30) * p.unit());
                assert!(p.solid(at) && p.pointer(Pointer::Down(at)), "{name}, then {next}: nothing is there");
                for i in 1..40 {
                    p.pointer(Pointer::Move(at + 4.0 * i as f32 * Vec2::X));
                    go(&mut p);
                }
                p.pointer(Pointer::Up(at + 160.0 * Vec2::X));
                let far = p.home.distance(home);
                println!("{name}, then {next}: its home is {far:.0} pixels away");
                assert!(far < 1.0 && p.doing() == next, "{name}, then {next}: its home has gone {far:.0} pixels, and it does {}", p.doing());
            }
        }
    }

    #[test]
    fn the_key_fades_in_and_out() {
        let (mut h, cam) = stage();
        h.shown = 1.0;
        let seen = |h: &Hud| {
            let mut c = Canvas::new(330, 210);
            h.front(&mut c, &cam);
            c.px[cam.at(h.key().extend(0.0)).y as usize * 330 + (cam.at(h.key().extend(0.0)).x - 14.0) as usize][3]
        };
        assert_eq!(seen(&h), 0);
        h.keys = Some(false);
        let mut last = 0;
        for _ in 0..4 {
            h.step(0.08);
            assert!(seen(&h) > last);
            last = seen(&h);
        }
        assert_eq!(last, 255);
        // On its way out it is still seen, and cannot be pressed any more.
        h.keys = None;
        h.step(0.08);
        assert!(seen(&h) > 0 && seen(&h) < 255 && !h.keyed(h.key()));
        h.step(0.2);
        assert_eq!(seen(&h), 0);
    }
}

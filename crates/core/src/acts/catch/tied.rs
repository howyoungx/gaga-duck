//! Where the count hangs while the duck runs: beside its head, like a balloon on a short string, but out of the way of all that
//! flies there, for both have to be seen. It looks ahead: out of all ways it could take in the next moments it chooses the one on
//! which it meets the least, and on which it hangs well and moves little.
use crate::util::smooth;
use glam::Vec2;

/// So many moments it looks ahead, and how far they are apart (seconds).
pub const AHEAD: usize = 15;
pub const EVERY: f32 = 0.04;
/// Where it can be: so many places to each side of its head, so far apart; and how many of them it gets on from one moment to the next.
const SIDE: usize = 17;
const PLACES: usize = 2 * SIDE + 1;
const APART: f32 = 0.10;
const FAST: usize = 4;
/// Where it likes to be: so far to that side of its head from which it comes. Further than `FAR` from there it does not belong to it any
/// more. Right over it there is its curl, up to there.
const LIKES: f32 = 0.70;
const FAR: f32 = 1.15;
const CURL: f32 = 0.55;
/// So much air there should be around it.
const AIR: f32 = 0.10;
/// How hard it is pulled along that way (radians a second), and towards which of those moments: it comes a little after.
const PULL: f32 = 24.0;
const NEXT: usize = 2;
/// By that moment it is where it is going.
const LATER: usize = 9;
/// So much worse it has to be there than elsewhere before it goes flat and comes up anew.
const SHUT: f32 = 3.0;

/// What it has to know.
pub struct Sky {
    /// The top of its head now, and in the next moments.
    pub head: [Vec2; AHEAD],
    /// All that flies in those moments, and half the size of one of them.
    pub flies: [Vec<Vec2>; AHEAD],
    pub snack: f32,
    /// Which way it looks, -1 to 1.
    pub way: f32,
    /// Half the size of the count, and of the slip of paper on its outer side, if there is one; and how far out the count may get.
    pub half: Vec2,
    pub slip: Option<Vec2>,
    pub wall: f32,
    /// So long nothing is there yet.
    pub wait: f32,
}

/// How it bounces up and down while it hangs there: how far above its place it is in those moments, and how fast it goes.
pub type Bounce = [Vec2; AHEAD];

/// How far beside its head it is, and how fast that changes; and where it will be, when it has got to where it is going.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tied {
    pub off: f32,
    pub v: f32,
    pub to: f32,
}

fn place(k: usize) -> f32 {
    (k as f32 - SIDE as f32) * APART
}
/// Where the count is, so far beside a head: right over it, it hangs higher.
pub fn hangs(off: f32, head: Vec2, wall: f32) -> Vec2 {
    let x = (head.x + off).clamp(-wall, wall);
    Vec2::new(x, head.y + 0.40 + 0.28 * smooth(CURL + 0.07, 0.25, (x - head.x).abs()))
}
/// While nothing moves: how far beside the head there is room for a count of that size, among all that hangs there. As near to the head
/// as it gets; and rather on this side.
pub fn free(head: Vec2, half: Vec2, wall: f32, flies: &[Vec2], snack: f32, side: f32) -> f32 {
    let room = |off: f32| flies.iter().map(|f| ((*f - hangs(off, head, wall)).abs() - half - snack - AIR).max_element()).fold(0.0, f32::min);
    let places = (0..=SIDE).flat_map(|k| [side, -side].map(|m| m * k as f32 * APART));
    places.map(|off| (off, room(off))).fold((0.0, f32::MIN), |best, is| if is.1 > best.1 { is } else { best }).0
}

impl Tied {
    /// Where that is on the picture: right over its head it hangs higher, because of the curl.
    pub fn at(&self, s: &Sky) -> Vec2 {
        hangs(self.off, s.head[0], s.wall)
    }
    /// What it costs to be there in that moment: how much would lie on it counts far more than anything else.
    fn costs(s: &Sky, bounce: &Bounce, i: usize, off: f32) -> f32 {
        let (head, b) = (s.head[i], bounce[i]);
        let at = hangs(off, head, s.wall) + Vec2::Y * b.x;
        // (It is drawn long as it flies.)
        let half = s.half * Vec2::new(1.0, 1.0 + 0.045 * b.y.abs());
        let on = |mid: Vec2, half: Vec2| -> f32 { s.flies[i].iter().map(|f| (AIR - ((*f - mid).abs() - half - s.snack).max_element()).max(0.0)).sum() };
        let mut much = on(at, half);
        if let Some(slip) = s.slip {
            much += 0.4 * on(at + Vec2::X * off.signum() * (half.x + slip.x), slip);
        }
        let out = ((head.x + off).abs() - s.wall).max(0.0);
        let well = 0.035 * (off + LIKES * s.way).abs() + 0.14 * (off.abs() - FAR).max(0.0) + 0.03 * smooth(CURL, 0.25, off.abs()) + 0.3 * out;
        5.0 * (1.0 - 0.6 * i as f32 / AHEAD as f32) * much + well
    }
    /// The best way from `off` beside its head; None: it may begin wherever it likes. Where it is in those moments, and what that costs.
    fn way(s: &Sky, bounce: &Bounce, from: Option<f32>) -> ([f32; AHEAD], f32) {
        let mut sum = [0.0f32; PLACES];
        let mut back = [[0u8; PLACES]; AHEAD];
        for i in 0..AHEAD {
            let seen = i as f32 * EVERY >= s.wait;
            let last = sum;
            for (k, sum) in sum.iter_mut().enumerate() {
                let off = place(k);
                if !seen || i == 0 {
                    // Nothing is there yet, or it is where it is.
                    *sum = from.map_or(0.0, |from| 2.5 * ((off - from).abs() - 0.5 * APART).max(0.0).powi(2) * 40.0);
                    back[i][k] = k as u8;
                } else {
                    let step = |j: usize| last[j] + 2.5 * (off - place(j)).powi(2);
                    let near = k.saturating_sub(FAST)..=(k + FAST).min(PLACES - 1);
                    let j = near.min_by(|a, b| step(*a).total_cmp(&step(*b))).unwrap_or(k);
                    (*sum, back[i][k]) = (step(j), j as u8);
                }
                if seen {
                    *sum += Self::costs(s, bounce, i, off);
                }
            }
        }
        let mut k = (0..PLACES).min_by(|a, b| sum[*a].total_cmp(&sum[*b])).unwrap_or(SIDE);
        let (mut way, least) = ([0.0; AHEAD], sum[k]);
        for i in (0..AHEAD).rev() {
            way[i] = place(k);
            k = back[i][k] as usize;
        }
        (way, least)
    }
    /// There is not always room for it: so large it may be without anything lying on it, now and in the next two moments.
    pub fn room(&self, s: &Sky, bounce: &Bounce) -> f32 {
        let fits = |i: usize| {
            let at = hangs(self.off, s.head[i], s.wall) + Vec2::Y * bounce[i].x;
            s.flies[i].iter().map(move |f| (((*f - at).abs() - s.snack) / s.half).max_element()).fold(1.0, f32::min)
        };
        (0..=NEXT).map(fits).fold(1.0, f32::min)
    }
    /// It goes along with its head for `dt` seconds.
    pub fn step(&mut self, s: &Sky, bounce: &Bounce, dt: f32) {
        let way = Self::way(s, bounce, Some(self.off)).0;
        let goal = way[NEXT];
        self.to = way[LATER];
        // (A spring that never swings past its goal.)
        let (off, k) = (self.off - goal, (-PULL * dt).exp());
        let both = self.v + PULL * off;
        (self.off, self.v) = (goal + (off + both * dt) * k, (self.v - PULL * both * dt) * k);
    }
    /// Something is about to lie on it, and it does not get out of there; if it went flat and came up once more, which takes `away`
    /// seconds, there would be room for it.
    pub fn shut_in(&self, s: &Sky, bounce: &Bounce, beside: &Bounce, away: f32) -> bool {
        let stays = Self::way(s, bounce, Some(self.off)).1;
        stays > SHUT && stays > SHUT + Self::way(&Sky { wait: away, head: s.head, flies: s.flies.clone(), ..*s }, beside, None).1
    }
    /// The next one comes. It would like to jump out of its head: true. But if something would lie on it then, it comes up beside that,
    /// where there is room. `head`, `beside`: how it would bounce then.
    pub fn jumps(&mut self, s: &Sky, head: &Bounce, beside: &Bounce) -> bool {
        let (inside, there) = (Self::way(s, head, Some(0.0)), Self::way(s, beside, None));
        let free = inside.1 < there.1 + 0.25;
        *self = Tied { off: if free { 0.0 } else { there.0[0] }, v: 0.0, to: if free { inside.0 } else { there.0 }[LATER] };
        free
    }
}

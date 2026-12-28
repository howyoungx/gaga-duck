//! From strokes to pixels.
//!
//! Small Chinese letters are mostly bars and stems. Where one falls between two rows of pixels it turns into two grey
//! rows, and a line of text looks dirty. So every bar and stem is moved onto whole pixels first, and the rest of the
//! letter goes along; then the exact share of each pixel that the ink covers is worked out.
use super::letters::Dot;
use glam::Vec2;

/// How far corners of strokes are rounded, in thousandths of the letter's size.
const ROUND: f32 = 60.0;

/// How much of each pixel is covered; `x`, `y`: the first one, from the pen (y down from the line letters stand on).
#[derive(Default)]
pub struct Mask {
    pub x: i32,
    pub y: i32,
    pub w: usize,
    pub a: Vec<u8>,
}

/// A bar (or a stem, with x and y swapped): two straight edges with ink between them.
struct Bar {
    /// Where its edges are in the font, lower one first, and from where to where it goes.
    lo: f32,
    hi: f32,
    from: f32,
    to: f32,
    /// Where they will be, in pixels.
    at: f32,
    thick: f32,
}

type Ring = Vec<(Vec2, bool)>;

/// Draws an outline `fat` units thicker on every side.
fn swell(ring: &Ring, fat: f32) -> Ring {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, (p, on), b) = (ring[(i + n - 1) % n].0, ring[i], ring[(i + 1) % n].0);
            let (u, v) = ((p - a).normalize_or_zero().perp(), (b - p).normalize_or_zero().perp());
            (p + (u + v) * (fat / (1.0 + u.dot(v)).max(0.35)), on)
        })
        .collect()
}

/// Bars that stand close must be thin, or there is no air left between them: the thickest they may be, in pixels.
fn room(bars: &[Bar], k: f32) -> f32 {
    let mut pitch = f32::MAX;
    for (i, a) in bars.iter().enumerate() {
        for b in &bars[i + 1..] {
            if a.to.min(b.to) - a.from.max(b.from) > 60.0 && b.lo > a.hi {
                pitch = pitch.min((b.hi + b.lo - a.hi - a.lo) * 0.5 * k);
            }
        }
    }
    (pitch * 0.56).max(1.0)
}

/// Finds the bars. `flip`: with x and y swapped, which also swaps the sides the ink is on.
fn bars(rings: &[Ring], flip: bool) -> Vec<Bar> {
    let turn = |p: Vec2| if flip { Vec2::new(p.y, p.x) } else { p };
    let mut out: Vec<Bar> = Vec::new();
    for r in rings {
        let n = r.len();
        // Level pieces: height, from, to, and whether the ink is below.
        let level: Vec<(f32, f32, f32, bool)> = (0..n)
            .filter_map(|i| {
                let ((a, on), (b, bn)) = (r[i], r[(i + 1) % n]);
                let (a, b) = (turn(a), turn(b));
                let d = b - a;
                (on && bn && d.x.abs() > 40.0 && d.y.abs() < d.x.abs() * 0.03).then(|| ((a.y + b.y) * 0.5, a.x.min(b.x), a.x.max(b.x), (d.x > 0.0) != flip))
            })
            .collect();
        for &(hi, a, b, over) in &level {
            if !over {
                continue;
            }
            let under = level.iter().filter(|l| !l.3 && l.0 < hi - 25.0 && l.0 > hi - 170.0 && l.2.min(b) - l.1.max(a) > 0.6 * (hi - l.0));
            let Some(&(lo, c, d, _)) = under.max_by(|p, q| p.0.total_cmp(&q.0)) else { continue };
            // As long as it is thick: the end of a stem, not a bar.
            if b.max(d) - a.min(c) < 1.35 * (hi - lo) {
                continue;
            }
            let bar = Bar { lo, hi, from: a.min(c), to: b.max(d), at: 0.0, thick: 0.0 };
            if let Some(o) = out.iter_mut().find(|o| (o.hi - hi).abs() < 9.0 && (o.lo - lo).abs() < 9.0) {
                (o.from, o.to) = (o.from.min(bar.from), o.to.max(bar.to));
                continue;
            }
            // A stroke that ends just inside of another one makes that look like two: only the longer one is true.
            match out.iter_mut().find(|o| o.lo < hi && lo < o.hi && o.to.min(bar.to) - o.from.max(bar.from) > 20.0) {
                Some(o) if bar.to - bar.from > o.to - o.from => *o = bar,
                Some(_) => {}
                None => out.push(bar),
            }
        }
    }
    out.sort_by(|p, q| p.lo.total_cmp(&q.lo));
    out
}

/// Gives every bar whole pixels, near where it belongs and with air between it and its neighbours.
fn settle(bars: &mut [Bar], k: f32, thick: impl Fn(f32) -> f32) {
    for b in bars.iter_mut() {
        b.thick = thick((b.hi - b.lo) * k);
        b.at = ((b.hi + b.lo) * 0.5 * k + b.thick * 0.5).round();
    }
    let n = bars.len();
    for _ in 0..5 {
        for i in 0..n {
            let me = &bars[i];
            let home = (me.hi + me.lo) * 0.5 * k + me.thick * 0.5;
            let cost = |at: f32| {
                let mut c = (at - home).powi(2);
                for (j, o) in bars.iter().enumerate() {
                    if j == i || o.to.min(me.to) - o.from.max(me.from) < 20.0 {
                        continue;
                    }
                    // Air between the two, now and in the font.
                    let (air, was) = if j < i { (at - me.thick - o.at, (me.lo - o.hi) * k) } else { (o.at - o.thick - at, (o.lo - me.hi) * k) };
                    let near = 1.0 / (0.6 + was.max(0.0));
                    c += (air - was).powi(2) * 0.5 * near + (1.0 - air).max(0.0).powi(2) * 6.0;
                }
                c
            };
            let (mut best, mut at) = (f32::MAX, me.at);
            for step in -2..=2 {
                let t = home.round() + step as f32;
                let c = cost(t);
                if c < best {
                    (best, at) = (c, t);
                }
            }
            bars[i].at = at;
        }
    }
}

/// Where a place goes when the bars have moved: with the bar it is on, between those above and below it.
fn follow(bars: &[Bar], v: f32, across: f32, k: f32) -> f32 {
    let (mut below, mut above): (Option<&Bar>, Option<&Bar>) = (None, None);
    for wide in [60.0, 2000.0] {
        for b in bars.iter().filter(|b| across > b.from - wide && across < b.to + wide) {
            if v >= b.lo - 1.0 && v <= b.hi + 1.0 {
                return b.at - b.thick * (1.0 - (v - b.lo) / (b.hi - b.lo));
            }
            if b.hi < v && below.is_none_or(|o| o.hi < b.hi) {
                below = Some(b);
            }
            if b.lo > v && above.is_none_or(|o| o.lo > b.lo) {
                above = Some(b);
            }
        }
        if below.is_some() || above.is_some() {
            break;
        }
    }
    match (below, above) {
        (Some(a), Some(b)) => a.at + (b.at - b.thick - a.at) * (v - a.hi) / (b.lo - a.hi),
        (Some(a), None) => a.at + (v - a.hi) * k,
        (None, Some(b)) => b.at - b.thick - (b.lo - v) * k,
        (None, None) => v * k,
    }
}

/// The strokes of a letter as rings of short straight pieces, corners rounded, in pixels (y up).
fn line(ring: &Ring, round: f32) -> Vec<Vec2> {
    // Pieces: start, handle, end.
    let n = ring.len();
    let mut s: Vec<(Vec2, Option<Vec2>, Vec2)> = Vec::with_capacity(n);
    let mut at = ring[0].0;
    let mut i = 1;
    while i <= n {
        let (p, on) = ring[i % n];
        if on {
            s.push((at, None, p));
            at = p;
        } else {
            let (q, on) = ring[(i + 1) % n];
            let end = if on { q } else { (p + q) * 0.5 };
            s.push((at, Some(p), end));
            at = end;
            i += on as usize;
        }
        i += 1;
    }
    s.retain(|s| s.0.distance_squared(s.2) > 1e-6);
    let n = s.len();
    // What rounding takes off the beginning and the end of each piece, as a share of it.
    let mut cut = vec![[0.0f32; 2]; n];
    let mut corner = vec![false; n];
    for i in 0..n {
        let j = (i + n - 1) % n;
        let (a, b) = (s[j], s[i]);
        let u = (a.2 - a.1.unwrap_or(a.0)).normalize_or_zero();
        let v = (b.1.unwrap_or(b.2) - b.0).normalize_or_zero();
        // Outer corners only: they turn right.
        if u.perp_dot(v) < -0.26 {
            corner[i] = true;
            cut[j][1] = (round / a.0.distance(a.2)).min(0.5);
            cut[i][0] = (round / b.0.distance(b.2)).min(0.5);
        }
    }
    let spot = |i: usize, t: f32| {
        let (a, c, b) = s[i];
        match c {
            Some(c) => a.lerp(c, t).lerp(c.lerp(b, t), t),
            None => a.lerp(b, t),
        }
    };
    let mut out = Vec::with_capacity(n * 6);
    for i in 0..n {
        let (from, to) = (cut[i][0], 1.0 - cut[i][1]);
        if corner[i] {
            let j = (i + n - 1) % n;
            let (a, c, b) = (spot(j, 1.0 - cut[j][1]), s[i].0, spot(i, from));
            let m = ((a.distance(c) + c.distance(b)) * 1.2).clamp(2.0, 8.0) as i32;
            out.extend((1..m).map(|q| {
                let t = q as f32 / m as f32;
                a.lerp(c, t).lerp(c.lerp(b, t), t)
            }));
        }
        out.push(spot(i, from));
        if s[i].1.is_some() {
            let m = ((s[i].0.distance(s[i].2)) * 0.6).clamp(3.0, 12.0) as i32;
            out.extend((1..m).map(|q| spot(i, from + (to - from) * q as f32 / m as f32)));
        }
        if to - from > 1e-3 {
            out.push(spot(i, to));
        }
    }
    out
}

/// Adds the signed cover of an outline: what is left of `sum` when read from left to right is the share of each pixel.
fn cover(ring: &[Vec2], w: usize, sum: &mut [f32]) {
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if a.y == b.y {
            continue;
        }
        let (dir, a, b) = if a.y < b.y { (1.0, a, b) } else { (-1.0, b, a) };
        let slope = (b.x - a.x) / (b.y - a.y);
        let mut x = a.x;
        for y in a.y as usize..b.y.ceil() as usize {
            let row = y * w;
            let dy = ((y + 1) as f32).min(b.y) - (y as f32).max(a.y);
            let next = x + slope * dy;
            let d = dy * dir;
            let (x0, x1) = if x < next { (x, next) } else { (next, x) };
            let (first, last) = (x0.floor(), x1.ceil());
            let at = row + first as usize;
            if last <= first + 1.0 {
                let mid = 0.5 * (x0 + x1) - first;
                sum[at] += d - d * mid;
                sum[at + 1] += d * mid;
            } else {
                let s = 1.0 / (x1 - x0);
                let f = x0 - first;
                let a0 = 0.5 * s * (1.0 - f) * (1.0 - f);
                let g = x1 - last + 1.0;
                let am = 0.5 * s * g * g;
                sum[at] += d * a0;
                let n = (last - first) as usize;
                if n == 2 {
                    sum[at + 1] += d * (1.0 - a0 - am);
                } else {
                    let a1 = s * (1.5 - f);
                    sum[at + 1] += d * (a1 - a0);
                    for k in 2..n - 1 {
                        sum[at + k] += d * s;
                    }
                    let a2 = a1 + (n as f32 - 3.0) * s;
                    sum[at + n - 1] += d * (1.0 - a2 - am);
                }
                sum[at + n] += d * am;
            }
            x = next;
        }
    }
}

/// Added on every side of all strokes, in thousandths: between the font's Medium and its Bold.
const FAT: f32 = 12.0;
/// How thick bars and stems should be; and never thinner than this many pixels.
const EVEN: f32 = 96.0;
const LEAST: [f32; 2] = [1.2, 1.4];

fn rings<'a>(dots: impl Iterator<Item = &'a [Dot]>) -> Vec<Ring> {
    dots.map(|r| r.iter().map(|d| (Vec2::new(d.x as f32, d.y as f32), d.on)).collect()).collect()
}

/// A letter at `size` pixels, crisp.
pub fn mask<'a>(dots: impl Iterator<Item = &'a [Dot]>, size: f32) -> Mask {
    let k = size * 0.001;
    let mut rings: Vec<Ring> = rings(dots).iter().map(|r| swell(r, FAT)).collect();
    // The font draws simple letters with thicker strokes than crowded ones; here they come closer to each other.
    let thick = |t: f32| t * 0.4 + EVEN * k * 0.6;
    let mut lie = bars(&rings, false);
    let mut stand = bars(&rings, true);
    let most = room(&lie, k);
    settle(&mut lie, k, |t| thick(t).max(LEAST[0]).min(most));
    // Stems keep their left edge on a pixel; seen from the bars' code, that is the upper edge of a mirror image.
    for b in &mut stand {
        (b.lo, b.hi) = (-b.hi, -b.lo);
    }
    stand.reverse();
    let most = room(&stand, k);
    settle(&mut stand, k, |t| thick(t).max(LEAST[1]).min(most));
    for r in &mut rings {
        for (p, _) in r.iter_mut() {
            *p = Vec2::new(-follow(&stand, -p.x, p.y, k), follow(&lie, p.y, p.x, k));
        }
    }
    let mut lines: Vec<Vec<Vec2>> = rings.iter().map(|r| line(r, ROUND * k)).collect();
    let (mut a, mut b) = (Vec2::MAX, Vec2::MIN);
    for p in lines.iter().flatten() {
        (a, b) = (a.min(*p), b.max(*p));
    }
    if a.x > b.x {
        return Mask::default();
    }
    let (x, top) = (a.x.floor(), b.y.ceil());
    let (w, h) = ((b.x - x).ceil() as usize + 2, (top - a.y).ceil() as usize + 1);
    for p in lines.iter_mut().flatten() {
        *p = Vec2::new(p.x - x, top - p.y);
    }
    let mut all = vec![0.0f32; w * h];
    let mut one = vec![0.0f32; w * h + 2];
    let mut i = 0;
    while i < lines.len() {
        // A stroke and its holes, which turn the other way; then it is laid over the others.
        one.fill(0.0);
        cover(&lines[i], w, &mut one);
        i += 1;
        while i < lines.len() && turns(&lines[i]) < 0.0 {
            cover(&lines[i], w, &mut one);
            i += 1;
        }
        for y in 0..h {
            let mut sum = 0.0;
            for x in 0..w {
                sum += one[y * w + x];
                let o = &mut all[y * w + x];
                let c = sum.abs().min(1.0);
                *o += c - *o * c;
            }
        }
    }
    Mask { x: x as i32, y: -(top as i32), w, a: all.iter().map(|c| (c * 255.0 + 0.5) as u8).collect() }
}

/// Twice the area an outline goes around; y down, so outer rings are above zero.
fn turns(r: &[Vec2]) -> f32 {
    (0..r.len()).map(|i| r[i].perp_dot(r[(i + 1) % r.len()])).sum()
}

/// The same letter with a brim `r` pixels wide around it.
pub fn halo(m: &Mask, r: f32) -> Mask {
    if m.a.is_empty() {
        return Mask::default();
    }
    let e = r.ceil() as usize;
    let (h, w) = (m.a.len() / m.w, m.w + 2 * e);
    let mut a = vec![0u8; w * (h + 2 * e)];
    for dy in 0..=2 * e {
        for dx in 0..=2 * e {
            let d = Vec2::new(dx as f32 - e as f32, dy as f32 - e as f32).length();
            let k = ((r + 0.5 - d).clamp(0.0, 1.0) * 256.0) as u32;
            if k == 0 {
                continue;
            }
            for y in 0..h {
                let at = (y + dy) * w + dx;
                for (o, &c) in a[at..at + m.w].iter_mut().zip(&m.a[y * m.w..]) {
                    *o = (*o).max((c as u32 * k >> 8) as u8);
                }
            }
        }
    }
    Mask { x: m.x - e as i32, y: m.y - e as i32, w, a }
}

/// Pixels of a field for a letter's size, and how far around the letter it knows the way (pixels, too).
const FIELD: f32 = 64.0;
const REACH: f32 = 12.0;

/// How far every place is from the ink of a letter: it can be drawn from this at any size, as fat as one likes, and
/// with a rim. Steps of 1/8 of its pixels; 128 is the edge, less is inside.
#[derive(Default)]
pub struct Field {
    /// The middle of the first pixel from the pen, y down.
    from: Vec2,
    w: usize,
    d: Vec<u8>,
}

impl Field {
    /// From the strokes of the font.
    pub fn of<'a>(dots: impl Iterator<Item = &'a [Dot]>) -> Self {
        let k = FIELD * 0.001;
        let lines: Vec<Vec<Vec2>> = rings(dots)
            .iter()
            .map(|r| {
                let r = r.iter().map(|&(p, on)| (p * Vec2::new(k, -k), on)).collect();
                line(&r, ROUND * k)
            })
            .collect();
        let mut f = Field::around(lines.iter().flatten(), 0.0);
        let mut i = 0;
        while i < lines.len() {
            let n = 1 + lines[i + 1..].iter().take_while(|l| turns(l) < 0.0).count();
            f.join(&lines[i..i + n], None);
            i += n;
        }
        f
    }
    /// From lines a round pen of radius `r` is drawn along (in letter sizes, y up).
    pub fn drawn(lines: &[Vec<Vec2>], r: f32) -> Self {
        let lines: Vec<Vec<Vec2>> = lines.iter().map(|l| l.iter().map(|p| *p * Vec2::new(FIELD, -FIELD)).collect()).collect();
        let mut f = Field::around(lines.iter().flatten(), r * FIELD);
        for l in &lines {
            f.join(std::slice::from_ref(l), Some(r * FIELD));
        }
        f
    }
    pub fn pixels(&self) -> usize {
        self.d.len()
    }
    fn around<'a>(all: impl Iterator<Item = &'a Vec2>, pen: f32) -> Self {
        let (a, b) = all.fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        if a.x > b.x {
            return Field::default();
        }
        let from = (a - REACH - pen).floor() + 0.5;
        let size = (b + REACH + pen - from).ceil() + 1.0;
        Field { from, w: size.x as usize, d: vec![255; size.x as usize * size.y as usize] }
    }
    /// Lays another stroke with its holes over it; or a line that is drawn with a round pen.
    fn join(&mut self, rings: &[Vec<Vec2>], pen: Option<f32>) {
        let reach = REACH + pen.unwrap_or(0.0);
        let mut near = vec![reach * reach; self.d.len()];
        let mut wind = vec![0i8; self.d.len()];
        let h = self.d.len() / self.w;
        for r in rings {
            for i in 0..r.len() - pen.is_some() as usize {
                let (a, b) = (r[i] - self.from, r[(i + 1) % r.len()] - self.from);
                let ab = b - a;
                let q = 1.0 / ab.length_squared().max(1e-9);
                let lo = (a.min(b) - reach).max(Vec2::ZERO);
                let hi = (a.max(b) + reach).min(Vec2::new(self.w as f32 - 1.0, h as f32 - 1.0));
                for y in lo.y.ceil() as usize..=hi.y as usize {
                    for x in lo.x.ceil() as usize..=hi.x as usize {
                        let p = Vec2::new(x as f32, y as f32) - a;
                        let d = (p - ab * (p.dot(ab) * q).clamp(0.0, 1.0)).length_squared();
                        let o = &mut near[y * self.w + x];
                        *o = o.min(d);
                    }
                }
                // Rows that the piece crosses: everything right of it is once more inside, or once less.
                if pen.is_none() && a.y != b.y {
                    let (dir, a, b) = if a.y < b.y { (1, a, b) } else { (-1, b, a) };
                    for y in a.y.ceil().max(0.0) as usize..(b.y.ceil() as usize).min(h) {
                        let x = a.x + (y as f32 - a.y) * (b.x - a.x) / (b.y - a.y);
                        for w in &mut wind[y * self.w + x.ceil().max(0.0) as usize..(y + 1) * self.w] {
                            *w += dir;
                        }
                    }
                }
            }
        }
        for ((o, d), w) in self.d.iter_mut().zip(near).zip(wind) {
            let d = d.sqrt() - pen.unwrap_or(0.0);
            let d = if w != 0 { -d } else { d };
            *o = (*o).min((128.0 + d * 8.0).clamp(0.0, 255.0) as u8);
        }
    }
    /// Calls `f` with every pixel that is nearer than `far` when the letter is `size` pixels high and its pen stands
    /// at `pen`; and with how near that is (pixels, below 0 inside).
    pub fn each(&self, pen: Vec2, size: f32, far: f32, clip: (usize, usize), mut f: impl FnMut(usize, usize, f32)) {
        if self.d.is_empty() {
            return;
        }
        let k = size / FIELD;
        let h = self.d.len() / self.w;
        // What the edge of the field knows is not enough for what lies beyond it.
        let far = far.min((REACH - 1.0) * k);
        let from = pen + self.from * k;
        let to = from + Vec2::new(self.w as f32 - 1.0, h as f32 - 1.0) * k;
        let (x0, x1) = ((from.x - 0.5).ceil().max(0.0) as usize, ((to.x - 0.5).floor().max(-1.0) + 1.0).min(clip.0 as f32) as usize);
        let (y0, y1) = ((from.y - 0.5).ceil().max(0.0) as usize, ((to.y - 0.5).floor().max(-1.0) + 1.0).min(clip.1 as f32) as usize);
        let (step, most) = (1.0 / k, self.w - 2);
        for y in y0..y1 {
            let v = (y as f32 + 0.5 - from.y) * step;
            let j = (v as usize).min(h - 2);
            let fv = v - j as f32;
            let (a, b) = (&self.d[j * self.w..][..self.w], &self.d[(j + 1) * self.w..][..self.w]);
            for x in x0..x1 {
                let u = (x as f32 + 0.5 - from.x) * step;
                let i = (u as usize).min(most);
                let fu = u - i as f32;
                let p = a[i] as f32 + (a[i + 1] as f32 - a[i] as f32) * fu;
                let q = b[i] as f32 + (b[i + 1] as f32 - b[i] as f32) * fu;
                let d = (p + (q - p) * fv - 128.0) * 0.125 * k;
                if d < far {
                    f(x, y, d);
                }
            }
        }
    }
}

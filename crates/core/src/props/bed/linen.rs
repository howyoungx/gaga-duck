//! Soft things that keep their shape: mattress, pillow, nightcap.
use super::clay::{self, block, curve};
use super::{Thing, FOOT, HALF, HEAD, TOP};
use crate::mesh::{Mesh, Texture};
use crate::raster::hex;
use crate::shape::wrap;
use crate::util::smooth;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

pub async fn mattress() -> Vec<Thing> {
    let mut m = block(Vec3::new(0.0, TOP - 0.15, (HEAD + FOOT) * 0.5), Vec3::new(HALF, 0.15, (FOOT - HEAD) * 0.5), 0.10, [14, 2, 18], 4);
    // It gives under pillow and sleeper.
    for p in &mut m.pos {
        let q = Vec2::new(p.x / 0.8, (p.z + 0.62) / 0.6);
        p.y -= 0.07 * (-q.length_squared() * 1.2).exp() * smooth(TOP - 0.15, TOP, p.y);
    }
    m.refresh();
    // A cord is sewn into its upper edge.
    let (x, z0, z1, r) = (HALF - 0.012, HEAD + 0.012, FOOT - 0.012, 0.10);
    let mut line = Vec::new();
    for (cx, cz, a) in [(x - r, z1 - r, 0.0f32), (r - x, z1 - r, 1.0), (r - x, z0 + r, 2.0), (x - r, z0 + r, 3.0)] {
        line.extend((0..=4).map(|k| {
            let w = (a + k as f32 / 4.0) * FRAC_PI_2;
            Vec3::new(cx + r * w.cos(), TOP - 0.030, cz + r * w.sin())
        }));
    }
    line.push(line[0]);
    let cord = Mesh::tube(&curve(&line, 3, false), &|_| 0.017, 6, &|_| Vec3::ONE);
    let sewn = Rc::new(super::prints::sewn().await);
    vec![Thing::of(m, 0xFFFFFF).wear(&sewn, |p, _| Vec2::new(p.x / 2.0 + 0.5, p.z / 2.4 + 0.5)).cloth(0.25), Thing::of(cord, 0xA9CBEA).cloth(0.3).slight()]
}

/// The pillow with the hollow of a head, and a frill all around. `skull`: how far a spot is outside the head.
pub fn pillow(skull: &dyn Fn(Vec3) -> f32, ticking: &Rc<Texture>) -> Vec<Thing> {
    let (n, m) = (34usize, 24usize);
    let (w, d, t) = (0.87, 0.51, 0.32);
    // A little to our side: beyond the head nothing of it peeps out.
    let mid = Vec3::new(-0.03, TOP + 0.34, -0.76);
    let lean = Quat::from_rotation_x(0.52);
    let up = lean * Vec3::Y;
    let sheet = |u: f32, v: f32, s: f32| {
        // Its corners are drawn out, its sides drawn in.
        let x = w * u * (1.0 - 0.08 * (1.0 - v * v));
        let y = d * v * (1.0 - 0.10 * (1.0 - u * u));
        let p = ((1.0 - u.abs().powf(2.6)) * (1.0 - v.abs().powf(2.6))).max(0.0).powf(0.5);
        // Gathers that run out from the corners.
        let c = Vec2::new(1.0 - u.abs(), 1.0 - v.abs());
        let gather = (c.y.atan2(c.x) * 11.0).sin() * 0.020 * (-(c.length() - 0.24).powi(2) / 0.02).exp();
        mid + lean * Vec3::new(x, s * (t * p + gather * p.min(0.6)), y)
    };
    let q = |k: usize, n: usize| ((k as f32 / n as f32 * 2.0 - 1.0) * FRAC_PI_2).sin();
    let (mut pos, mut uv, mut gone) = (Vec::new(), Vec::new(), Vec::new());
    for s in [1.0f32, -1.0] {
        for j in 0..=m {
            for i in 0..=n {
                let (u, v) = (q(i, n), q(j, m));
                let mut p = sheet(u, v, s);
                if s > 0.0 {
                    // The head sinks in; what it pushes aside swells up around it.
                    let far = skull(p);
                    p += up * (0.075 * (-far.max(0.0) / 0.13).exp() * smooth(1.0, 0.7, u.abs().max(v.abs())));
                    // Only so deep: the down below it is pressed flat, not gone.
                    let deep = (0.84 * (p - mid).dot(up)).max(0.0);
                    let mut d = 0.0f32;
                    while d < deep {
                        let e = -0.03 - skull(p - up * d);
                        if e <= 0.0 { break }
                        d += e.max(0.004);
                    }
                    gone.push(d.min(deep));
                }
                pos.push(p);
                uv.push(Vec2::new(u * 0.5 + 0.5, v * 0.5 + 0.5));
            }
        }
    }
    // Cloth has no steps: the hollow's edge is evened out.
    let w = n + 1;
    for _ in 0..3 {
        let g = gone.clone();
        for j in 1..m { for i in 1..n {
            let k = j * w + i;
            gone[k] = g[k] * 0.4 + (g[k - 1] + g[k + 1] + g[k - w] + g[k + w]) * 0.15;
        } }
    }
    for (p, d) in pos.iter_mut().zip(&gone) { *p -= up * *d }
    let half = ((n + 1) * (m + 1)) as u32;
    let over: Vec<u32> = clay::weave(n, m, false).chunks(3).flat_map(|t| [t[0], t[2], t[1]]).collect();
    let mut idx = over.clone();
    idx.extend(over.chunks(3).flat_map(|t| [t[0] + half, t[2] + half, t[1] + half]));
    let mut mesh = Mesh::new(pos, idx);
    mesh.uv = uv;
    let mut body = Thing::of(mesh, 0xF4F4F4).cloth(0.32);
    body.tex = Some(ticking.clone());

    // The frill.
    const F: usize = 3;
    let around = 252;
    let rim = |t: f32| {
        let t = t.rem_euclid(1.0) * 4.0;
        let k = |x: f32| (x * 2.0 - 1.0).clamp(-1.0, 1.0);
        match t as usize { 0 => (k(t), -1.0), 1 => (1.0, k(t - 1.0)), 2 => (-k(t - 2.0), 1.0), _ => (-1.0, -k(t - 3.0)) }
    };
    let mut line: Vec<Vec3> = (0..around).map(|i| { let (u, v) = rim(i as f32 / around as f32); sheet(u, v, 0.0) }).collect();
    for _ in 0..14 { line = (0..around).map(|i| line[i] * 0.5 + (line[(i + 1) % around] + line[(i + around - 1) % around]) * 0.25).collect() }
    let ways: Vec<(Vec3, Vec3)> = (0..around).map(|i| {
        let along = (line[(i + 1) % around] - line[(i + around - 1) % around]).normalize();
        (along, up.cross(along).normalize())
    }).collect();
    // Measured at its outer edge: at the corners it is gathered as closely as along the sides.
    const WIDE: f32 = 0.105;
    let mut way = vec![0.0f32];
    for i in 0..around {
        let end = |i: usize| line[i % around] + ways[i % around].1 * WIDE;
        way.push(way[i] + end(i).distance(end(i + 1)));
    }
    let (mut pos, mut dye) = (Vec::new(), Vec::new());
    for j in 0..=F {
        let k = j as f32 / F as f32;
        for i in 0..around {
            let (along, out) = ways[i];
            let a = way[i] / way[around] * TAU * 36.0;
            let a = a + 0.5 * (a * 0.23).sin();
            let wave = a.sin();
            pos.push(line[i] + out * (WIDE * (k * 1.2 - 0.2) + 0.008 * k * wave) + up * (wave * 0.026 * k.powf(0.7) + 0.004) + along * (a.cos() * 0.008 * k));
            // Darker in the folds, and where it is sewn on.
            dye.push(hex(0xB9D6F0) * (1.0 - (0.20 - 0.20 * wave) * (0.4 + 0.6 * k) - 0.16 * (1.0 - k)));
        }
    }
    let one = clay::weave(around, F, true);
    let mut frill = Mesh::new(pos.clone(), one.clone());
    let mut under = Mesh::new(pos.iter().zip(&frill.nrm).map(|(p, n)| *p - *n * 0.012).collect(), one.chunks(3).flat_map(|t| [t[0], t[2], t[1]]).collect());
    // Thin cotton lets the light through: it is as bright below as above.
    under.nrm.clone_from(&frill.nrm);
    frill.append(&under);
    let mut both = dye.clone();
    both.extend(dye);
    vec![body, Thing::new(frill, both).cloth(0.35).slight()]
}

/// The cord on the brim of the nightcap: how far up on it (0 out, a quarter turn up), and how thick (duck units).
const CORD: (f32, f32) = (1.05, 0.016);
/// Corners around the nightcap.
const SIDES: usize = 26;

/// The nightcap. `skull`: how far a spot is outside the head, in the duck's axes at rest; `top`: the top of its head;
/// `lie`: from those axes to the bed's: the tip falls down there, and rests on the pillow.
pub fn cap(skull: &dyn Fn(Vec3) -> f32, top: f32, lie: &Affine3A, stripes: &Rc<Texture>) -> Vec<Thing> {
    let back = lie.inverse();
    let v = Vec3::new;
    let brow = v(0.0, top - 0.34, -0.03);
    let peak = lie.transform_point3(v(-0.04, top + 0.06, -0.08));
    // From the brim over the top of the head; then its own weight takes it, over the pillow to the near side.
    let mut line = vec![brow, v(0.0, top - 0.18, -0.04), v(-0.01, top - 0.02, -0.06)];
    for d in [v(0.0, 0.0, 0.0), v(-0.19, 0.03, 0.02), v(-0.38, -0.07, 0.08), v(-0.52, -0.24, 0.16), v(-0.58, -0.40, 0.26)] {
        line.push(back.transform_point3(peak + d));
    }
    let tip = back.transform_point3(peak + v(-0.61, -0.49, 0.33));
    let line = curve(&line, 4, false);
    let n = line.len();
    let out = |c: Vec3, d: Vec3| {
        let mut r = 0.0;
        while skull(c + d * r) < 0.0 && r < 1.0 { r += (-skull(c + d * r)).max(0.004) }
        r
    };
    // The rings turn more slowly than the line bends: wide wool does not fold into itself.
    let mut ways: Vec<Vec3> = (0..n).map(|i| (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).normalize()).collect();
    for _ in 0..10 { ways = (0..n).map(|i| (ways[i.saturating_sub(1)] + ways[i] * 2.0 + ways[(i + 1).min(n - 1)]).normalize()).collect() }
    ways[0] = Vec3::Y;
    let (mut pos, mut uv) = (Vec::new(), Vec::new());
    let mut way = 0.0;
    let mut side = Vec3::X;
    for i in 0..n {
        if i > 0 { way += line[i].distance(line[i - 1]) }
        let along = ways[i];
        side = (side - along * side.dot(along)).normalize();
        let up = along.cross(side);
        let t = i as f32 / (n - 1) as f32;
        const OWN: [f32; 8] = [0.60, 0.55, 0.44, 0.33, 0.245, 0.180, 0.125, 0.080];
        let f = t * 7.0;
        let k = (f as usize).min(6);
        let own = OWN[k] + (OWN[k + 1] - OWN[k]) * (f - k as f32);
        // Soft wool: a few dents where it bends.
        let limp = smooth(0.30, 0.5, t) * smooth(1.0, 0.8, t);
        for a in 0..=SIDES {
            let w = a as f32 / SIDES as f32 * TAU;
            let (s, c) = w.sin_cos();
            let d = side * c - up * s;
            // Close to the skin at the brim, its own shape further up.
            let near = out(line[i], d) + 0.030;
            let r = near + (own - near).max(-0.25 * smooth(0.25, 0.5, t)) * smooth(0.0, 0.36, t);
            // The first ring lies under the brim, as askew as that.
            let skew = Vec3::Y * ((0.055 * s + 0.03 * c) * smooth(0.12, 0.0, t));
            pos.push(line[i] + skew + d * r.max(near * smooth(0.45, 0.2, t)) * (1.0 + limp * 0.06 * (w * 3.0 + t * 9.0).sin()));
            uv.push(Vec2::new(a as f32 / SIDES as f32, way / 2.0));
        }
    }
    let idx = clay::weave(SIDES, n - 1, false).chunks(3).flat_map(|t| [t[0], t[2], t[1]]).collect();
    let mut m = Mesh::new(pos, idx);
    m.uv = uv;
    let mut body = Thing::of(m, 0xF2F2F2).cloth(0.34);
    body.tex = Some(stripes.clone());
    // The brim: a thick roll of fleece, higher over the face, a little askew. A blue cord is sewn on it all around, as thick
    // everywhere: on its upper side in front, where neither the roll nor the wool above hides it.
    let thick = |t: f32| 0.066 + 0.005 * (t * TAU * 13.0).sin();
    const ROUND: usize = 64;
    let ring = |k: usize, up: Vec2| {
        let t = k as f32 / ROUND as f32;
        let (s, c) = (t * TAU).sin_cos();
        let from = brow + Vec3::Y * (0.055 * s + 0.03 * c);
        let d = v(c, 0.0, s);
        from + d * (out(from, d) + 0.032) + (d * up.x + Vec3::Y * up.y) * thick(t)
    };
    let around = |up: Vec2| (0..=ROUND).map(|k| ring(k, up)).collect::<Vec<_>>();
    let mut brim = Mesh::tube(&around(Vec2::ZERO), &thick, 10, &|_| Vec3::ONE);
    brim.refresh();
    let mut cord = Mesh::tube(&around(Vec2::from_angle(CORD.0) * 1.05), &|_| CORD.1, 6, &|_| Vec3::ONE);
    cord.refresh();
    // Tufts of wool, evenly all around: light tips, darker between them.
    const TUFTS: usize = 62;
    let tufts: Vec<Vec3> = (0..TUFTS).map(|i| {
        let y = 1.0 - (i as f32 + 0.5) / TUFTS as f32 * 2.0;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        v(c * (1.0 - y * y).sqrt(), y, s * (1.0 - y * y).sqrt())
    }).collect();
    let tuft = |d: Vec3| ((tufts.iter().map(|t| d.dot(*t)).fold(-1.0f32, f32::max) - 1.0) / 0.030).exp();
    // It is sewn onto the end of the wool with a stalk that goes in there: or whoever looks at it from the side would see
    // between the two.
    let sewn = line[n - 1] - tip;
    let ball = |p: Vec3| {
        let (q, up) = (p - tip, sewn.normalize());
        let along = q.dot(up);
        (q.length() - 0.120 - 0.020 * tuft(q.normalize_or(Vec3::Y))).min(((q - up * along).length() - 0.076).max(along - sewn.length() - 0.03).max(-along))
    };
    let mut pom = Thing::of(wrap(&ball, tip, Vec3::ONE, 11, 0), 0xFFF6E6).cloth(0.7);
    for (c, p) in pom.dye.iter_mut().zip(&pom.m.pos) { *c *= 0.72 + 0.30 * tuft((*p - tip).normalize_or(Vec3::Y)) }
    vec![body, Thing::of(brim, 0xFBF0DC).cloth(0.5), Thing::of(cord, 0x8DB6E0).cloth(0.3).slight(), pom.slight()]
}

/// The inside of a nightcap that is on nobody's head. `wool`: its outside, ring after ring from the brim up. The deeper, the
/// darker it is in there; where it bends away nobody can look any more, and it is closed.
pub fn lining(wool: &Mesh) -> Thing {
    const RINGS: usize = 11;
    let mut pos: Vec<Vec3> = (0..RINGS * SIDES).map(|k| k / SIDES * (SIDES + 1) + k % SIDES).map(|k| wool.pos[k] - wool.nrm[k] * 0.02).collect();
    let last = &mut pos[(RINGS - 1) * SIDES..];
    let mid = last.iter().sum::<Vec3>() / SIDES as f32;
    last.fill(mid);
    let dye = (0..pos.len()).map(|k| hex(0xF3E8D2) * (0.80 - 0.40 * (k / SIDES) as f32 / (RINGS - 1) as f32)).collect();
    Thing::new(Mesh { col: vec![], ..Mesh::new(pos, clay::weave(SIDES, RINGS - 1, true)) }, dye).cloth(0.2)
}

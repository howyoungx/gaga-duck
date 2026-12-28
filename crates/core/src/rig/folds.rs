//! For tests: what bending has done to the skin of the duck. Folds, sharp edges, hidden feet.
use super::{Cam, Part, Rig, Vert};
use crate::look;
use glam::Vec3;

/// `over`: how much of its skin lies over skin that faces us as well (hundredths of a duck unit, squared). `edge`: the
/// sharpest edge between two triangles of it (degrees), and `spot`, where that is; `chin`: the same right under its chin,
/// where a duck that hangs its head has a crease anyway. `feet`: how much of them can be seen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Folds {
    pub over: usize,
    pub edge: f32,
    pub spot: Vec3,
    pub chin: f32,
    pub feet: [f32; 2],
}

impl Rig {
    pub(crate) fn folds(&self, cam: &Cam) -> Folds {
        const W: usize = 420;
        // 100 pixels to a duck unit, its feet low in the middle.
        let at = |v: &Vert| {
            let k = 100.0 / cam.unit;
            Vec3::new((v.pos[0] - cam.x) * k + W as f32 * 0.5, (v.pos[1] - cam.y) * k + W as f32 * 0.8, v.pos[2] * 100.0)
        };
        let mut near = vec![(f32::MIN, usize::MAX); W * W];
        let (mut skin, mut feet) = (vec![0u8; W * W], [vec![false; W * W], vec![false; W * W]]);
        let (mut sides, mut edges) = (std::collections::HashMap::new(), vec![]);
        let mut o = Folds { over: 0, edge: 0.0, spot: Vec3::ZERO, chin: 0.0, feet: [0.0; 2] };
        let mut first = 0;
        for b in &self.parts {
            for t in b.mesh.idx.chunks_exact(3) {
                let c = [t[0], t[1], t[2]].map(|i| at(&self.verts[first + i as usize]));
                let (u, v) = (c[1] - c[0], c[2] - c[0]);
                let area = u.y * v.x - u.x * v.y;
                if area <= 0.0 {
                    continue;
                }
                if b.part == Part::Skin {
                    let n = Vec3::new(u.z * v.y - u.y * v.z, u.z * v.x - u.x * v.z, area).normalize_or_zero();
                    for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        if let Some(m) = sides.insert((i.min(j), i.max(j)), n) {
                            // What is seen almost from its edge says little.
                            if n.z.min(m.z) > 0.15 {
                                let mid = (at(&self.verts[first + i as usize]) + at(&self.verts[first + j as usize])) * 0.5;
                                edges.push((n.dot(m).clamp(-1.0, 1.0).acos().to_degrees(), mid, b.mesh.pos[i as usize]));
                            }
                        }
                    }
                }
                let (lo, hi) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
                for y in lo.y.ceil().max(0.0) as usize..(hi.y.ceil().max(0.0) as usize).min(W) {
                    for x in lo.x.ceil().max(0.0) as usize..(hi.x.ceil().max(0.0) as usize).min(W) {
                        let q = Vec3::new(x as f32, y as f32, 0.0) - c[0];
                        let (s, r) = ((q.y * v.x - q.x * v.y) / area, (u.y * q.x - u.x * q.y) / area);
                        if s < 0.0 || r < 0.0 || s + r >= 1.0 {
                            continue;
                        }
                        let (k, z) = (y * W + x, c[0].z + u.z * s + v.z * r);
                        if z > near[k].0 {
                            near[k] = (z, b.part as usize);
                        }
                        match b.part {
                            Part::Skin => skin[k] += 1,
                            Part::FootL => feet[0][k] = true,
                            Part::FootR => feet[1][k] = true,
                            _ => {}
                        }
                    }
                }
            }
            first += b.mesh.pos.len();
        }
        o.over = skin.iter().filter(|n| **n > 1).count();
        // Behind the head or a wing nobody sees it.
        edges.retain(|(_, m, _)| near.get(m.y as usize * W + m.x as usize).is_none_or(|n| n.0 < m.z + 4.0));
        for (edge, _, spot) in edges {
            if spot.z > 0.2 && (spot.y - look::NECK.y).abs() < 0.13 {
                o.chin = o.chin.max(edge);
            } else if edge > o.edge {
                (o.edge, o.spot) = (edge, spot);
            }
        }
        for (i, part) in [Part::FootL, Part::FootR].into_iter().enumerate() {
            let all = feet[i].iter().filter(|f| **f).count();
            o.feet[i] = near.iter().filter(|n| n.1 == part as usize).count() as f32 / all.max(1) as f32;
        }
        o
    }
}

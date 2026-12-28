//! The renderer: nothing shines through, nothing is written where it should not be, whatever it is given.
use gaga_core::canvas::{unpremultiply, Canvas};
use gaga_core::glam::Vec3;
use gaga_core::pose::*;
use gaga_core::raster::{each, Raster, Spot, Vert};
use gaga_core::rig::{Cam, Region, Rig, TILT};
use gaga_core::soft::Soft;

fn corner(x: f32, y: f32, z: f32) -> Vert {
    Vert { pos: [x, y, z, 0.0], nrm: [0.0, 0.0, 1.0, 0.0], col: [x * 0.01, y * 0.01, 0.5, 0.0], ..Default::default() }
}

fn white(_: &Spot) -> [f32; 3] {
    [1.0; 3]
}

/// The whole canvas and some more, in crooked cells. Triangles face us if they turn left (y points down).
fn crooked(w: usize, h: usize, n: usize) -> (Vec<Vert>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let rim = i == 0 || j == 0 || i == n || j == n;
            let shift = |k: usize| if rim { 0.0 } else { ((i * 7 + j * 13 + k) as f32 * 1.7).sin() * 0.35 };
            let at = |i: usize, s: f32, size: usize| ((i as f32 + s) / n as f32 * 1.4 - 0.2) * size as f32;
            v.push(corner(at(i, shift(0), w), at(j, shift(5), h), (i + j) as f32 * 0.01));
            if i < n && j < n {
                let k = (j * (n + 1) + i) as u32;
                let d = k + n as u32 + 1;
                idx.extend([k, d, d + 1, k, d + 1, k + 1]);
            }
        }
    }
    (v, idx)
}

#[test]
fn a_full_sheet_has_no_seams() {
    // Few large cells, and cells smaller than a pixel.
    for (w, h, n) in [(64, 48, 1), (131, 77, 9), (60, 50, 120)] {
        let (v, idx) = crooked(w, h, n);
        let mats = vec![0; idx.len() / 3];
        let mut out = vec![[0; 4]; w * h];
        Raster::new(w, h).draw(&v, &idx, &mats, &[], None, &mut out, &each(white));
        assert!(out.iter().all(|p| *p == [255; 4]), "{n} cells");
        // Every triangle another piece: then each side is an edge between two surfaces, and still nothing is left out.
        let mats: Vec<u8> = (0..idx.len() / 3).map(|t| (t % 200) as u8).collect();
        out.fill([0; 4]);
        Raster::new(w, h).draw(&v, &idx, &mats, &[], None, &mut out, &each(white));
        assert!(out.iter().all(|p| *p == [255; 4]), "{n} cells of many pieces");
    }
}

#[test]
fn gentle_triangles_look_the_same() {
    let (w, h) = (90, 70);
    let (v, idx) = crooked(w, h, 6);
    let mats = vec![0; idx.len() / 3];
    let shade = |s: &Spot| [s.col[0].clamp(0.0, 1.0), s.col[1].clamp(0.0, 1.0), s.col[2]];
    let mut one = vec![[0; 4]; w * h];
    let mut two = one.clone();
    let mut r = Raster::new(w, h);
    r.draw(&v, &idx, &mats, &[], None, &mut one, &each(shade));
    // Some of them, so that both kinds meet.
    let gentle: Vec<bool> = (0..mats.len()).map(|t| t % 5 != 0).collect();
    r.draw(&v, &idx, &mats, &gentle, None, &mut two, &each(|s| s.col[..3].try_into().unwrap()));
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (one[y * w + x], two[y * w + x]);
            // Beyond 0 and 1 the first one is cut off between the corners, the second one after.
            assert!(a.iter().zip(&b).all(|(a, b)| a.abs_diff(*b) <= 1), "{x},{y}: {a:?} {b:?}");
        }
    }
}

#[test]
fn odd_triangles_do_no_harm() {
    let (w, h) = (50, 40);
    let (nan, inf) = (f32::NAN, f32::INFINITY);
    let odd = [
        [[5.0, 5.0], [5.0, 5.0], [5.0, 5.0]],
        [[5.0, 5.0], [15.0, 15.0], [25.0, 25.0]],
        [[nan, 5.0], [15.0, nan], [25.0, 5.0]],
        [[-inf, 5.0], [15.0, inf], [inf, 5.0]],
        [[-1e30, -1e30], [0.0, 1e30], [1e30, -1e30]],
        [[-900.0, -900.0], [-900.0, -800.0], [-800.0, -800.0]],
        [[900.0, 10.0], [900.0, 20.0], [980.0, 10.0]],
        [[10.0, -90.0], [10.0, -1.0], [20.0, -1.0]],
        [[10.0, 41.0], [10.0, 90.0], [20.0, 41.0]],
        // A splinter, thinner than anything that can be told apart.
        [[1.0, 1.0], [49.0, 39.01], [49.0, 39.0]],
    ];
    let mut r = Raster::new(w, h);
    for (i, t) in odd.iter().enumerate() {
        // From both sides, near and far.
        for (turn, z) in [([0, 1, 2], 0.0), ([0, 2, 1], 1e9), ([0, 1, 2], -1e9), ([0, 2, 1], nan)] {
            let v = t.map(|p| corner(p[0], p[1], z));
            let mut out = vec![[0; 4]; w * h];
            r.draw(&v, &turn, &[0], &[i % 2 == 0], None, &mut out, &each(|s| [s.col[0], s.nrm[2], s.rest[0]]));
            if (5..9).contains(&i) {
                assert!(out.iter().all(|p| *p == [0; 4]), "number {i} lies beside the canvas");
            }
        }
    }
    // Nothing at all, and a canvas of nothing.
    r.draw(&[], &[], &[], &[], None, &mut vec![[0; 4]; w * h], &each(white));
    let (v, idx) = crooked(9, 9, 2);
    Raster::new(0, 0).draw(&v, &idx, &[0; 8], &[], None, &mut [], &each(white));
}

/// A shape that reaches beyond the canvas is cut off there: it neither fades at the edge nor comes back on the other side.
#[test]
fn the_edge_of_the_canvas_is_no_edge_of_the_picture() {
    for (w, h) in [(33, 35), (1, 1), (3, 17), (64, 16)] {
        let (mw, mh) = (w as f32 * 0.5, h as f32 * 0.5);
        let mut r = Raster::new(w, h);
        // The right half, the lower half; far beyond the other three sides.
        for (t, inside) in [
            ([[mw, -300.0], [mw, 300.0], [700.0, 0.0]], (|p, m| p[0] > m[0]) as fn([f32; 2], [f32; 2]) -> bool),
            ([[-300.0, mh], [0.0, 700.0], [300.0, mh]], |p, m| p[1] > m[1]),
        ] {
            for gentle in [false, true] {
                let mut out = vec![[0; 4]; w * h];
                r.draw(&t.map(|p| corner(p[0], p[1], 0.0)), &[0, 1, 2], &[7], &[gentle], None, &mut out, &each(white));
                for (i, p) in out.iter().enumerate() {
                    let at = [(i % w) as f32 + 0.5, (i / w) as f32 + 0.5];
                    if (at[0] - mw).abs() > 0.6 && (at[1] - mh).abs() > 0.6 {
                        assert_eq!(p[3], if inside(at, [mw, mh]) { 255 } else { 0 }, "{w}x{h} at {at:?}");
                    }
                }
            }
        }
    }
}

/// 120 moments of a lively duck. A pixel that is not solid though all around it is lets the desktop shine through.
#[test]
fn there_are_no_pinholes() {
    let mut rig = Rig::new();
    let wave = |a: f32, k: f32| (a * k).sin();
    for (i, unit) in (0..120).flat_map(|i| [(i, 100.0f32), (i, 200.0)]) {
        let (w, h) = ((unit * 3.5) as usize, (unit * 3.2) as usize);
        let a = i as f32 / 120.0 * std::f32::consts::TAU;
        let p = Pose {
            yaw: wave(a, 2.0) * 1.3 + if i > 80 { 1.7 } else { 0.0 },
            roll: wave(a, 3.0) * 0.15,
            squash: 1.0 + wave(a, 5.0) * 0.12,
            head: Vec3::new(wave(a, 4.0) * 0.3, wave(a, 3.0) * 0.4, wave(a, 2.0) * 0.2),
            lean: Vec3::new(wave(a, 2.0) * 0.1, 0.0, wave(a, 5.0) * 0.1),
            beak: wave(a, 6.0).max(0.0),
            breath: wave(a, 7.0),
            wing: [Wing { raise: wave(a, 4.0).max(0.0) * 1.6, ..Default::default() }; 2],
            foot: [Foot { at: Vec3::new(0.0, wave(a, 6.0).max(0.0) * 0.1, 0.0), pitch: wave(a, 7.0) * 0.3, yaw: 0.0 }, Foot::default()],
            ..Pose::default()
        };
        let cam = Cam::new(w as f32 / 2.0 + a, h as f32 - 0.45 * unit + a * 0.5, unit, TILT);
        let (mut r, mut c) = (Raster::new(w, h), Canvas::new(w, h));
        rig.bend(&p, &Soft::default(), &cam);
        rig.draw(&mut r, &mut c.px, &p, true, unit);
        for (y, x) in (1..h - 1).flat_map(|y| (1..w - 1).map(move |x| (y, x))) {
            let solid = |x: usize, y: usize| c.px[y * w + x][3] == 255;
            let around = (0..9).filter(|k| *k != 4).all(|k| solid(x + k % 3 - 1, y + k / 3 - 1));
            if !solid(x, y) && around {
                // No hole but an opening: where the gap between two parts ends, and the eye of a curl.
                // (The outline lies around the parts: there is nothing to pick.)
                let near: Vec<_> = (0..25).filter_map(|k| rig.pick((x + k % 5) as f32 - 1.5, (y + k / 5) as f32 - 1.5)).collect();
                let part = |r: Region| match r {
                    Region::WingL | Region::WingR | Region::FootL | Region::FootR | Region::Beak | Region::Tuft => r,
                    _ => Region::Belly,
                };
                let two = near.iter().any(|n| part(n.0) != part(near[0].0));
                let curl = near.iter().any(|(r, p, _)| *r == Region::Tuft || p.y > 0.75 && p.z < -0.6);
                assert!(two || curl, "moment {i}, {unit} pixels per unit: a hole at {x},{y}");
            }
        }
    }
}

#[test]
fn colours_come_out_whole_again() {
    let from: Vec<[u8; 4]> = (0..=255u32).flat_map(|a| [0, 3, 100, 255].map(|v| [(v * a / 255) as u8, 0, a as u8, a as u8])).collect();
    let mut to = vec![[9; 4]; from.len()];
    unpremultiply(&from, &mut to);
    for (f, t) in from.iter().zip(&to) {
        assert_eq!(t[3], f[3]);
        for k in 0..3 {
            assert!((t[k] as i32 * f[3] as i32 - f[k] as i32 * 255).abs() <= 128, "{f:?} {t:?}");
        }
    }
}

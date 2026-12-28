//! The small calendar of New Year's Eve. Of a whole year one page is left; at midnight that is torn off, and under it
//! the new year begins. It stands on webbed feet of its own.
use super::bundle::clay::{biscuit, frame, moved, pieces, turned};
use crate::canvas::{ink, Canvas, SHADE};
use crate::look;
use crate::mesh::{Mesh, Texture};
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::{ellipsoid, round_cone, smin, wrap};
use crate::text;
use crate::util::{bump, lerp, part, smooth};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

/// The board: half its size and half its thickness, how far it leans back, how high above the ground it begins.
const BOARD: Vec3 = Vec3::new(0.335, 0.405, 0.035);
const LEAN: f32 = 0.14;
const LEGS: f32 = 0.055;
/// A page: its size, and how high on the board its upper edge is.
const PAGE: Vec2 = Vec2::new(0.55, 0.61);
const TOP: f32 = 0.695;
/// Cells of its mesh.
const CELLS: [usize; 2] = [8, 8];
/// How far its upper edge is raised when it lies on the ground (radians): from where we look nobody could read it else. And
/// where it comes to lie if there is room (see `Calendar::lands`).
const LIES: f32 = 0.30;
pub const LANDS: f32 = 0.26;

/// What happens to the page while `Calendar::tear` grows: its corner is lifted; from here on it rips along its upper
/// edge; it hangs by its last corner and swings; it sails down to the ground.
pub const RIPS: f32 = 0.25;
pub const HANGS: f32 = 0.55;
pub const FALLS: f32 = 0.72;

/// The calendar at a moment.
#[derive(Clone, Copy)]
pub struct Calendar {
    /// From its own axes to the stage: y up, its front to +z, origin on the ground under it. 0.7 wide and 0.9 high.
    pub place: Affine3A,
    /// The side where somebody pulls at the page: 1 right, -1 left. It comes off towards the other one, and needs room
    /// there: 0.95 from the middle.
    pub side: f32,
    /// 0: the page hangs there. Up to `RIPS` only its corner is lifted, by a draught or by somebody who cannot wait. To
    /// 1, evenly within some three seconds: it is torn off, and in the end lies on the ground. More: it is gone.
    pub tear: f32,
    /// So far to the side it comes to lie then, off the middle: at `LANDS` the new date stays free. It is 0.35 wide to both
    /// sides, and must not get off the screen.
    pub lands: f32,
}

impl Calendar {
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        KIT.with_borrow_mut(|k| {
            let k = k.get_or_insert_with(Kit::make);
            k.print(cam.unit);
            let board = self.place * board();
            rig.add(&k.feet, &self.place, Paint::SATIN, cam);
            rig.add(&k.board, &board, Paint::SOFT, cam);
            rig.add(&self.fresh(), &board, Paint::picture(k.pages[1].clone(), false), cam);
            rig.add(&k.stubs, &board, Paint::SOFT, cam);
            rig.add(&k.rod, &board, Paint::SATIN, cam);
            if self.tear <= 1.0 {
                rig.add(&self.last(), &self.place, Paint::picture(k.pages[0].clone(), false), cam);
            }
        });
    }
    /// The shade under it, for `Act::behind`.
    pub fn shadow(&self, c: &mut Canvas, cam: &Cam) {
        shade(c, cam, self.place.transform_point3(Vec3::new(0.0, 0.0, 0.04)), 0.42, 0.34);
        if (FALLS..=1.0).contains(&self.tear) {
            let at = self.page();
            let up = at.y - self.place.translation.y;
            shade(c, cam, Vec3::new(at.x, self.place.translation.y, at.z), 0.40, 0.30 * smooth(FALLS, 1.0, self.tear) * (1.0 - up).max(0.0));
        }
    }
    /// Where the middle of the page is just now, on the stage: for eyes that follow it.
    pub fn page(&self) -> Vec3 {
        self.place.transform_point3(self.goes()(Vec2::new(0.0, -PAGE.y * 0.5)))
    }

    /// The corner that is lifted first, and the one that comes off last. (Spots of a page: x from its middle, y up from
    /// its upper edge.)
    fn near(&self) -> Vec2 {
        Vec2::new(self.side * PAGE.x * 0.5, -PAGE.y)
    }
    fn far(&self) -> Vec2 {
        Vec2::new(-self.side * PAGE.x * 0.5, 0.0)
    }
    /// Which way the page is folded back, and how far beyond the fold a spot is. Below 0: it lies on the board as ever.
    fn fold(&self, p: Vec2) -> (Vec2, f32) {
        // From its corner the fold wanders up and across, and stands steeper all the time.
        let t = self.tear;
        let (s, c) = lerp(0.95, 0.60, smooth(0.0, HANGS, t)).sin_cos();
        let way = Vec2::new(self.side * c, -s);
        let done = lerp(0.14, 0.34, smooth(0.0, RIPS, t)) + 0.66 * smooth(RIPS * 0.7, HANGS, t) + 0.4 * smooth(HANGS, FALLS, t);
        (way, way.dot(p) - lerp(way.dot(self.near()), way.dot(self.far()), done))
    }
    /// The page rolled up along the fold, and curled a little for good once it is off; its last corner stays put.
    fn bent(&self, p: Vec2) -> Vec3 {
        const ROUND: f32 = 0.10;
        let t = self.tear;
        let steep = lerp(1.0, 2.1, smooth(0.0, HANGS * 0.8, t)) * (1.0 - smooth(HANGS * 0.9, lerp(HANGS, FALLS, 0.7), t));
        let roll = |p: Vec2| {
            let (way, q) = self.fold(p);
            let a = (q / ROUND).clamp(0.0, steep);
            let rest = q.max(0.0) - a * ROUND;
            let curl = 0.05 * smooth(HANGS, 1.0, t) * (p.x * 2.0 / PAGE.x).powi(2);
            (p + way * (ROUND * a.sin() + rest * a.cos() - q.max(0.0))).extend(ROUND * (1.0 - a.cos()) + rest * a.sin() + curl)
        };
        roll(p) + self.far().extend(0.0) - roll(self.far())
    }
    /// Its weight turns it around the corner that still holds, until its middle is right below. It is too long to hang
    /// straight down there: it swings out to the front, over the calendar's feet, and stays clear of the ground.
    fn hang(&self) -> Quat {
        let t = part(HANGS, FALLS, self.tear);
        let turn = (PAGE.x / PAGE.y).atan() * (1.0 - (-4.4 * t).exp() * ((9.0 * t).cos() + 0.49 * (9.0 * t).sin()));
        Quat::from_rotation_x(-0.36 * smooth(0.0, 0.5, t)) * Quat::from_rotation_z(-self.side * turn)
    }
    /// Where the spots of the page are, in the axes of the calendar.
    fn goes(&self) -> impl Fn(Vec2) -> Vec3 + '_ {
        let (s, hang) = (self.side, self.hang());
        let falls = part(FALLS, 1.0, self.tear);
        // While it hangs there: around the corner that still holds.
        let far = self.far().extend(0.0);
        let mut way = board() * Affine3A::from_translation(far + Vec3::new(0.0, TOP, BOARD.z + 0.011)) * Affine3A::from_quat(hang) * Affine3A::from_translation(-far);
        if falls > 0.0 {
            // Like a leaf: out, back in, and down before the calendar, a little to the side of the new date.
            let mid = Vec3::new(0.0, -PAGE.y * 0.5, 0.0);
            let sway = (falls * 1.5 * PI).sin() * (1.0 - falls);
            let ease = smooth(0.0, 1.0, falls);
            let lies = Quat::from_rotation_x(LIES - FRAC_PI_2) * Quat::from_rotation_z(-s * 0.22);
            let turn = Quat::from_rotation_z(-s * 0.55 * sway) * (Quat::from_rotation_x(-LEAN) * hang).slerp(lies, ease);
            let mut at = way.transform_point3(mid).lerp(Vec3::new(-s * self.lands, 0.0, 0.50), ease) + Vec3::new(-s * 0.24 * sway, 0.12 * bump(part(0.0, 0.5, falls)), 0.0);
            // The edge that is down first rests on the ground, and all the rest lies down behind it: nothing sinks in.
            let low = spots().map(|v| (turn * (self.bent(v.0) - mid)).y).fold(f32::MAX, f32::min);
            at.y += (0.005 - low - at.y).max(0.0) * smooth(0.0, 0.25, falls);
            way = Affine3A::from_rotation_translation(turn, at) * Affine3A::from_translation(-mid);
        }
        move |p| way.transform_point3(self.bent(p))
    }

    /// The last page of the old year, and its back.
    fn last(&self) -> Mesh {
        let mut m = sheet(&self.goes(), &|_| Vec3::ONE);
        let mut back = Mesh::new(m.pos.clone(), m.idx.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]).collect());
        // Nothing is printed there.
        back.uv = vec![Vec2::new(0.5, 0.98); back.pos.len()];
        m.append(&back);
        m
    }
    /// The first one of the new year. It is darker close to the page that is lifted from it, or hangs before it.
    fn fresh(&self) -> Mesh {
        let (far, back) = (self.far().extend(0.0), self.hang().inverse());
        let hangs = smooth(HANGS * 0.9, lerp(HANGS, FALLS, 0.4), self.tear);
        let left = 1.0 - smooth(FALLS, lerp(FALLS, 1.0, 0.5), self.tear);
        sheet(&|p| Vec3::new(p.x, TOP + p.y, BOARD.z + 0.004), &|p| {
            let lifted = (-self.fold(p).1.max(0.0) / 0.09).exp();
            let q = (back * (p.extend(0.0) - far) + far).truncate() + Vec2::Y * PAGE.y * 0.5;
            let beside = (q.abs() - PAGE * 0.5).max(Vec2::ZERO).length();
            Vec3::ONE.lerp(hex(0xC98F5A), 0.60 * left * lerp(lifted, (-beside / 0.07).exp(), hangs))
        })
    }
}

/// From the board's axes (origin in the middle of its lower edge) to those of the calendar.
fn board() -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_x(-LEAN), Vec3::Y * LEGS)
}

/// The spots of a page that make its mesh, row by row, and where they are in its picture. Its upper edge is torn.
fn spots() -> impl Iterator<Item = (Vec2, Vec2)> {
    let [n, rows] = CELLS;
    (0..=rows).flat_map(move |j| {
        (0..=n).map(move |i| {
            let torn = if j == 0 { 0.022 * ((i * 7 + 3) % 5) as f32 / 4.0 } else { 0.0 };
            let v = Vec2::new(i as f32 / n as f32, j as f32 / rows as f32 + torn);
            (Vec2::new(v.x - 0.5, -v.y) * PAGE, v)
        })
    })
}

/// The front of a page, its spots brought to their places.
fn sheet(at: &dyn Fn(Vec2) -> Vec3, tone: &dyn Fn(Vec2) -> Vec3) -> Mesh {
    let [n, rows] = CELLS;
    let (mut pos, mut uv, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (p, v) in spots() {
        pos.push(at(p));
        col.push(tone(p));
        uv.push(v);
    }
    for j in 0..rows {
        for i in 0..n {
            let a = (j * (n + 1) + i) as u32;
            let b = a + n as u32 + 1;
            idx.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    let mut m = Mesh::new(pos, idx);
    (m.uv, m.col) = (uv, col);
    m
}

fn shade(c: &mut Canvas, cam: &Cam, at: Vec3, wide: f32, dark: f32) {
    let r = Vec2::new(wide, 0.21 * wide) * cam.unit;
    c.wash(cam.at(at), r.x * 1.3, |p| (SHADE, (-(p / r).length_squared() * 2.2).exp() * dark));
}

/// Made when it is needed for the first time, then kept.
struct Kit {
    feet: Mesh,
    board: Mesh,
    /// What is left of all the pages that were torn off.
    stubs: Mesh,
    rod: Mesh,
    /// The last page of the old year and the first one of the new year, printed for so many pixels per duck unit.
    pages: [Rc<Texture>; 2],
    unit: f32,
}

thread_local!(static KIT: RefCell<Option<Kit>> = const { RefCell::new(None) });

impl Kit {
    fn make() -> Self {
        let rim = frame(Vec2::new(BOARD.x, BOARD.y), 0.075, 4);
        let red = |p: Vec2, front: bool| {
            let edge = smooth(0.80, 1.0, (p.x / BOARD.x).abs().max((p.y / BOARD.y).abs()));
            hex(0xF0705C).lerp(hex(0xD9503F), if front { edge } else { 1.0 })
        };
        let board = moved(biscuit(&rim, Vec2::ZERO, &[(0.0, BOARD.z), (0.88, BOARD.z), (0.97, 0.7 * BOARD.z), (1.0, 0.5 * BOARD.z)], &red), &Affine3A::from_translation(Vec3::Y * BOARD.y));
        // Three toes like the duck's, and the web between them.
        let foot = |p: Vec3| {
            let web = ellipsoid(p, Vec3::new(0.0, 0.026, 0.085), Vec3::new(0.095, 0.022, 0.095));
            [-0.62f32, 0.0, 0.62].iter().fold(web, |d, a| smin(d, round_cone(p, Vec3::Y * 0.036, Vec3::new(a.sin() * 0.155, 0.033, a.cos() * 0.155), 0.036, 0.033), 0.022))
        };
        let mut foot = wrap(&foot, Vec3::new(0.0, 0.03, 0.06), Vec3::new(1.0, 0.4, 1.0), 5, 14);
        foot.col = foot.nrm.iter().map(|n| look::horn(Vec3::ZERO, *n)).collect();
        let feet = pieces(2, &|i| {
            let s = i as f32 * 2.0 - 1.0;
            moved(foot.clone(), &Affine3A::from_rotation_translation(Quat::from_rotation_y(0.22 * s), Vec3::new(0.165 * s, 0.0, 0.0)))
        });
        let stubs = pieces(3, &|k| {
            const N: usize = 17;
            let (deep, tone) = [(0.084, 0xE9D3AC), (0.070, 0xFFF6E2), (0.056, 0xF1E0C0)][k];
            let (mut pos, mut idx) = (Vec::new(), Vec::new());
            for i in 0..=N {
                let (x, z) = ((i as f32 / N as f32 - 0.5) * PAGE.x, BOARD.z + 0.014 + 0.005 * k as f32);
                let low = deep - 0.026 * ((i * i * (3 + k) + 5 * i + 3 * k) % 11) as f32 / 10.0;
                pos.extend([Vec3::new(x, TOP + 0.02, z), Vec3::new(x, TOP - low, z)]);
                if i < N {
                    let a = 2 * i as u32;
                    idx.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
                }
            }
            let mut m = Mesh::new(pos, idx);
            m.col.fill(hex(tone));
            m
        });
        // A round knob on each end.
        let line = [(0.0, -0.392), (0.036, -0.378), (0.048, -0.355), (0.044, -0.335), (0.029, -0.325), (0.029, 0.325), (0.044, 0.335), (0.048, 0.355), (0.036, 0.378), (0.0, 0.392)];
        let rod = moved(turned(&line, 10, &|_| hex(0xF6C45E)), &Affine3A::from_rotation_translation(Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.0, TOP + 0.005, BOARD.z + 0.018)));
        Kit { feet, board, stubs, rod, pages: [(); 2].map(|_| Rc::new(Texture::new(2, 2, &[255; 12], 1.0))), unit: 0.0 }
    }
    /// Letters are sharp only at the size they were printed for.
    fn print(&mut self, unit: f32) {
        if (self.unit - unit).abs() > 0.5 {
            self.unit = unit;
            self.pages = [page(unit, 0xFFF2DA, "12 月", "31", [0x8A6448, 0x5B3B28]), page(unit, 0xFFFDF6, "1 月", "1", [0xE0503F, 0xE8453A])];
        }
    }
}

/// A page with the month, and the day in big fat numbers.
fn page(unit: f32, paper: u32, month: &str, day: &str, inks: [u32; 2]) -> Rc<Texture> {
    // Somewhat finer than the screen. Small letters would be fitted to whole pixels, which is lost on a page that leans:
    // they are drawn large, and the picture shrinks by itself.
    let k = unit * if unit < 135.0 { 2.8 } else { 1.4 };
    let mut c = Canvas::new((PAGE.x * k).round() as usize, (PAGE.y * k).round() as usize);
    c.px.fill([(paper >> 16) as u8, (paper >> 8) as u8, paper as u8, 255]);
    // Middle and size of the words, in duck units; down from the upper edge.
    let mut write = |words: &str, mid: Vec2, size: f32, rgb: u32| text::write_rimmed(&mut c, mid * k, size * k, ink(rgb, 1.0), ink(0, 0.0), words);
    write(month, Vec2::new(PAGE.x * 0.5, 0.165), 0.135, inks[0]);
    const BIG: f32 = 0.35;
    const SMALL: f32 = 0.115;
    let wide = [(day, BIG), ("日", SMALL)].map(|(w, size)| text::measure_rimmed(w, size * k).x / k);
    let left = (PAGE.x - wide[0] - wide[1]) * 0.5;
    write(day, Vec2::new(left + wide[0] * 0.5, 0.40), BIG, inks[1]);
    write("日", Vec2::new(left + wide[0] + wide[1] * 0.5, 0.40 + 0.37 * (BIG - SMALL)), SMALL, inks[0]);
    let rgb: Vec<u8> = c.px.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
    Rc::new(Texture::new(c.w, c.h, &rgb, PAGE.x))
}

/// Puts it on the turntable of acts/show.rs. `with`: "tear" tears the page off within three seconds, again and again;
/// a number shows it torn so far; else it only turns.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let (torn, tears) = (with.parse::<f32>().ok(), with == "tear");
    Box::new(move |rig, cam, t| {
        let turn = if torn.is_some() || tears { 0.0 } else { t * 1.05 };
        let tear = if tears { (t % 4.0 / 3.0).min(1.0) } else { torn.unwrap_or(0.0) };
        Calendar { place: Affine3A::from_rotation_y(turn), side: -1.0, tear, lands: LANDS }.draw(rig, cam);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners(side: f32, tear: f32) -> Vec<Vec3> {
        Calendar { place: Affine3A::IDENTITY, side, tear, lands: LANDS }.last().pos
    }

    #[test]
    fn it_is_small() {
        let k = Kit::make();
        let c = Calendar { place: Affine3A::IDENTITY, side: 1.0, tear: 0.4, lands: LANDS };
        let n: usize = [&k.feet, &k.board, &k.stubs, &k.rod, &c.last(), &c.fresh()].iter().map(|m| m.idx.len() / 3).sum();
        assert!(n <= 1500, "{n} triangles");
    }

    #[test]
    fn the_page_comes_off_without_a_jump_and_keeps_to_its_room() {
        const STEPS: usize = 180;
        for side in [-1.0, 1.0] {
            let mut was = corners(side, 0.0);
            for i in 1..=STEPS {
                let t = i as f32 / STEPS as f32;
                let now = corners(side, t);
                let far = was.iter().zip(&now).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                assert!(far < 0.075, "at {t} a corner jumps by {far}");
                for p in &now {
                    let x = p.x * side;
                    assert!((-0.95..0.45).contains(&x) && (-0.004..1.15).contains(&p.y) && (-0.2..0.85).contains(&p.z), "at {t}: {p}");
                }
                was = now;
            }
        }
    }

    /// All the way down it is a whole sheet of paper: the ground does not cut anything off, and the calendar's feet do not
    /// come through.
    #[test]
    fn nothing_cuts_into_the_page() {
        use crate::rig::TILT;
        let (feet, cam) = (Kit::make().feet.pos, Cam::new(0.0, 0.0, 1.0, TILT));
        let near = |p: Vec3| p.z * TILT.cos() + p.y * TILT.sin();
        let mut bad = Vec::new();
        for (side, lands) in [(-1.0, LANDS), (1.0, LANDS), (1.0, 0.08)] {
            for i in 0..=200 {
                let c = Calendar { place: Affine3A::IDENTITY, side, tear: i as f32 / 200.0, lands };
                let page = c.last();
                let low = page.pos.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                // Of all that is seen of the feet where the page is, nothing is before it.
                let through = page.idx[..page.idx.len() / 2].chunks_exact(3).map(|t| [0, 1, 2].map(|k| page.pos[t[k] as usize])).filter(|q| q.iter().any(|p| p.y < 0.1)).any(|q| {
                    let [a, b, c] = q.map(|p| cam.at(p));
                    let area = (b - a).perp_dot(c - a);
                    feet.iter().any(|f| {
                        let p = cam.at(*f) - a;
                        let (u, v) = (p.perp_dot(c - a) / area, (b - a).perp_dot(p) / area);
                        u > 0.0 && v > 0.0 && u + v < 1.0 && near(*f) > near(q[0] + (q[1] - q[0]) * u + (q[2] - q[0]) * v)
                    })
                });
                if low < 0.0045 || through {
                    bad.push(format!("{side} {:.3}: {low:.3}{}", c.tear, if through { ", a foot" } else { "" }));
                }
            }
        }
        assert!(bad.is_empty(), "the ground or a foot is in its way {} times: {bad:?}", bad.len());
    }

    /// In the end it lies on the ground, all of it: none of its rows has sunk in, and all that is printed there can be seen.
    #[test]
    fn the_page_comes_to_lie_on_the_ground() {
        let cam = Cam::new(0.0, 0.0, 1.0, crate::rig::TILT);
        for (side, lands) in [(-1.0, LANDS), (1.0, LANDS), (1.0, 0.08)] {
            for i in 0..=20 {
                // Once it sails, nothing is in the ground any more on its way either.
                let c = Calendar { place: Affine3A::IDENTITY, side, tear: lerp(lerp(FALLS, 1.0, 0.25), 1.0, i as f32 / 20.0), lands };
                let low = c.last().pos.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                assert!(low > 0.0045, "at {}: something is pressed flat on the ground", c.tear);
            }
            let c = Calendar { place: Affine3A::IDENTITY, side, tear: 1.0, lands };
            let (all, goes) = (c.last().pos, c.goes());
            let [low, high] = [f32::min, f32::max].map(|f| all.iter().map(|p| p.y).reduce(f).unwrap());
            assert!(low < 0.02 && high < 0.30, "it lies between {low} and {high}");
            let row = |j: usize| cam.at(goes(Vec2::new(0.0, -PAGE.y * j as f32 / CELLS[1] as f32))).y;
            for j in 0..CELLS[1] {
                let seen = (row(j + 1) - row(j)) / (PAGE.y / CELLS[1] as f32);
                assert!(seen > 0.3, "row {j}: only {seen} of its height can be seen");
            }
        }
    }
}

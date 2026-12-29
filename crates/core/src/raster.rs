//! A small triangle rasterizer for one job: a smooth toy on a transparent canvas.
//!
//! Nearly all pixels lie in the middle of some surface. So the picture is looked at twice, in bands of rows: first once
//! per pixel, at its middle. That tells where one surface ends and the next begins, and only there a second look takes
//! eight points of every pixel. Then each pixel is coloured once per surface it shows. Edges come out soft, and the
//! inside costs no more than a plain draw.
//!
//! A thing that stands about hardly moves from picture to picture. So the canvas is also divided into tiles, and only
//! those are drawn again in which something has moved far enough to be seen.
//!
//! Places are whole numbers, sixteenths of a pixel. So two triangles that share a side agree to the last bit about what
//! is on which side of it, and nothing shines through between them. The rest is plain arithmetic, without estimates or
//! fused steps: every computer draws the same picture.
use wide::{f32x4, i16x8, i32x4, u8x16, CmpGt};

/// A corner after all movement. `pos`: pixels right, pixels down, nearness (more is nearer).
#[derive(Clone, Copy, Default)]
#[repr(C, align(64))]
pub struct Vert {
    pub pos: [f32; 4],
    pub nrm: [f32; 4],
    pub col: [f32; 4],
    pub rest: [f32; 4],
}

/// What the colouring needs to know about a spot.
pub struct Spot {
    pub nrm: [f32; 4],
    pub col: [f32; 4],
    pub rest: [f32; 4],
    pub mat: u8,
}

/// For a picture that is still there, and is only to be brought up to date.
#[derive(Clone, Copy)]
pub struct Kept<'a> {
    /// How far each corner has moved since (pixels).
    pub moved: &'a [f32],
    /// What lies below it all: the same size as the picture. Empty: nothing.
    pub under: &'a [[u8; 4]],
}

/// A triangle that faces us, for finding its pixels.
#[derive(Clone, Copy)]
#[repr(C, align(64))]
struct Cover {
    /// How far inside of its three sides the middle of the pixel (x0, y0) is, and its nearness; then what one pixel to
    /// the right and one further down add to that.
    at: i32x4,
    right: i32x4,
    down: i32x4,
    /// The pixels whose middles it may cover.
    x0: i16,
    y0: i16,
    x1: i16,
    y1: i16,
    id: i32,
    /// It touches one more pixel at these sides: 1 left, 2 top, 4 right, 8 bottom.
    more: u8,
    /// Where it may end in the picture, one bit for the side opposite of each corner; or ALL.
    rims: u8,
}
/// It is a line: all of it is rim.
const ALL: u8 = 8;

/// The same triangle, for colouring them.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
struct Face {
    /// Its first corner in pixels: right, down, and the same again.
    from: f32x4,
    /// What the second corner weighs more one pixel to the right, and one further down; then the third.
    grow: f32x4,
    corners: [u32; 3],
    mat: u8,
}

/// A triangle that faces us, as it is found: its number, twice its area, and the box around it (left, top, right,
/// bottom), all in sixteenths of a pixel.
#[derive(Clone, Copy)]
struct Seen {
    t: u32,
    area: i32,
    at: [i32; 4],
}

/// A part of a band that is drawn in one go: its first row, how many rows, its first and last column.
#[derive(Clone, Copy)]
struct Run {
    top: i32,
    rows: usize,
    left: i32,
    right: i32,
}

/// Eight points of one pixel: the nearest thing there, and which triangle that is.
#[derive(Clone, Copy)]
struct Fine {
    depth: [i32x4; 2],
    ids: [i32x4; 2],
}

/// A pixel that gets a second look: where it is in the band, and what the first look saw.
struct Place {
    k: u32,
    id: i32,
}

/// A colour that is still to be found: of which triangle, where (pixels), and what for.
#[derive(Clone, Copy)]
struct Wish {
    id: i32,
    x: f32,
    y: f32,
    to: u32,
}

/// A pixel that shows several surfaces: the colours of its points added up, and how many points show nothing.
#[derive(Clone, Copy)]
struct Mix {
    sum: f32x4,
    at: u32,
    bare: u32,
}

#[derive(Clone, Default)]
struct Bin {
    left: i32,
    right: i32,
    /// The tiles something touches, one bit each.
    busy: u64,
    list: Vec<u32>,
    /// Those of the list that may end in the picture.
    rims: Vec<u32>,
}

const N: usize = 8;
const BAND: usize = 16;
/// A band sees one row more above and below, to know where its own edges are.
const ROWS: usize = BAND + 2;
/// Room beside each row for lanes that stick out.
const PAD: usize = 8;
/// The eight points, in sixteenths of a pixel from its middle.
const SX: [i32; N] = [1, -1, 5, -3, -5, -7, 3, 7];
const SY: [i32; N] = [-3, 3, 1, -5, 5, -1, 7, -7];
/// The number of a triangle: the lowest bits. Above them its material + 1 (0: nothing there); the highest bit says that
/// it is gentle.
const MAT: u32 = 23;
const NUMBER: i32 = (1 << MAT) - 1;
/// No side of a triangle may be longer (pixels): its area must fit into 32 bits.
const LARGE: i32 = 2000;
/// What a wish is for, in its highest bits. 0: a pixel of the canvas; 1 to 8: so many points of a pixel in `mixes`;
/// 15: a corner.
const KIND: u32 = 28;
const CORNER: u32 = 15;
/// Nearness 1 as a whole number.
const DEEP: f32 = (1 << 27) as f32;

#[derive(Default)]
pub struct Raster {
    pub w: usize,
    pub h: usize,
    /// Corners as whole numbers: right, down, nearness. Last, the ring of corners around it: one minus the next, added
    /// up over the triangles that face us. 0 if the ring is closed; else the surface ends there.
    grid: Vec<[i32; 4]>,
    /// Finished colours of the corners of gentle triangles, and which are done.
    lit: Vec<f32x4>,
    done: Vec<bool>,
    seen: Vec<Seen>,
    covers: Vec<Cover>,
    faces: Vec<Face>,
    bins: Vec<Bin>,
    /// How wide a tile is: 1 << tile. For each tile how far things may have moved there since it was drawn (pixels), and
    /// how far since the last picture. For each band the tiles that are to be drawn now, one bit each.
    tile: u32,
    stale: Vec<f32>,
    stir: Vec<f32>,
    fresh: Vec<u64>,
    /// What lay below each tile, in short (see `below`).
    below: Vec<u64>,
    /// So far (pixels) may things move in a tile before it is drawn again.
    pub still: f32,
    /// The material of outlines, if there are any: narrow ribbons around all that has a smaller number. Every pixel they
    /// touch gets the second look, so the first one passes them by. Their triangles must be gentle; the colour of a corner
    /// is final (red, green, blue, 0 to 255, and 255), and each has only that of its first one.
    pub line: Option<u8>,
    /// One bit for each material that the picture below shows already: it hides what is behind it, and is not coloured itself.
    pub holes: [u64; 4],
    /// The pixels of a band: nearness, triangle, material.
    depth: Vec<i32>,
    ids: Vec<i32>,
    mats: Vec<u8>,
    /// For every column the rows that get a second look, one bit each.
    marks: Vec<u16>,
    places: Vec<Place>,
    fine: Vec<Fine>,
    wishes: Vec<Wish>,
    mixes: Vec<Mix>,
    /// So many triangles faced us, and so many were to be drawn, when `tidy` gave their room back.
    room: [usize; 2],
}

/// Room for `n` more in a list that gets megabytes long: it grows by an eighth, and not to twice the length.
pub fn room_for<T>(v: &mut Vec<T>, n: usize) {
    if v.capacity() - v.len() < n {
        v.reserve_exact(n.max(v.len() / 8).max(1024));
    }
}

impl Raster {
    pub fn new(w: usize, h: usize) -> Self {
        let mut r = Raster { still: 0.2, ..Raster::default() };
        r.resize(w, h);
        r
    }
    pub fn resize(&mut self, w: usize, h: usize) {
        self.w = w;
        self.h = h;
        // A picture of another size is mostly another scene, with fewer things perhaps.
        self.tidy();
        self.room = [0; 2];
        let bands = h.div_ceil(BAND);
        self.bins.resize(bands, Bin::default());
        self.tile = 4;
        while w.div_ceil(1 << self.tile) > 64 {
            self.tile += 1;
        }
        let n = w.div_ceil(1 << self.tile) * bands;
        self.stale = vec![f32::INFINITY; n];
        self.stir = vec![0.0; n];
        self.below = vec![0; n];
        self.fresh = vec![0; bands];
        let n = self.stride() * ROWS;
        self.depth = vec![i32::MIN; n];
        self.ids = vec![0; n];
        self.mats = vec![0; n];
        self.marks = vec![0; self.stride()];
    }
    /// Gives back what the last picture has been worked out with: for whoever draws one only now and then. What it needs to
    /// know of that one stays.
    pub fn tidy(&mut self) {
        // As much again and a little more will do next time.
        self.room = [self.seen.len(), self.covers.len()].map(|n| n + n / 32);
        (self.grid, self.lit, self.done) = Default::default();
        (self.seen, self.covers, self.faces) = Default::default();
        self.bins.iter_mut().for_each(|b| (b.list, b.rims) = Default::default());
    }
    #[inline(always)]
    fn stride(&self) -> usize {
        self.w + 2 * PAD
    }

    /// Draws onto `out` (red, green, blue, alpha; colour already multiplied by alpha), over what is there.
    /// `mats` holds one material per triangle, below 255; triangles of one material are one smooth surface.
    /// `gentle`: triangles whose colour changes so slowly that `shade` is asked at their corners only, and blended in
    /// between; may be shorter than `mats`, or empty.
    /// `shade` colours four spots at once (red, green, blue, 0 to 1); see `each` for a plain one.
    /// `kept`: `out` still holds the last picture. Then only the tiles are drawn again where one can see a change. None:
    /// everything is drawn, over what is there.
    /// Gives the part of `out` that was drawn: left, top, right, bottom (all 0: nothing had to be).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, verts: &[Vert], idx: &[u32], mats: &[u8], gentle: &[bool], kept: Option<Kept>, out: &mut [[u8; 4]], shade: &dyn Fn(&[Spot; 4]) -> [f32x4; 4]) -> [usize; 4] {
        assert_eq!(out.len(), self.w * self.h);
        self.face(verts, idx, kept.map(|k| k.moved));
        let part = self.choose(kept.is_some());
        if part == [0; 4] {
            return part;
        }
        self.sort(verts, idx, mats, gentle);
        self.grant(verts, out, shade);
        for band in 0..self.bins.len() {
            let fresh = self.fresh[band];
            if let Some(k) = kept {
                for run in self.runs(band, fresh) {
                    for y in run.top as usize..run.top as usize + run.rows {
                        let row = y * self.w + run.left as usize..y * self.w + run.right as usize + 1;
                        match k.under.get(row.clone()) {
                            Some(p) => out[row].copy_from_slice(p),
                            None => out[row].fill([0; 4]),
                        }
                    }
                }
            }
            // Around a wide stage most tiles are empty.
            let Bin { left, right, busy, .. } = self.bins[band];
            for run in self.runs(band, (busy | busy << 1 & busy >> 1) & fresh) {
                let run = Run { left: run.left.max(left), right: run.right.min(right), ..run };
                if run.left > run.right {
                    continue;
                }
                self.look(band, run);
                self.mark(band, run);
                self.look_closer(band, run);
                self.edges(run);
                self.inside(run, out);
                self.grant(verts, out, shade);
                for m in self.mixes.drain(..) {
                    let px = &mut out[m.at as usize];
                    let under = f32x4::from(px.map(|v| v as f32)) * f32x4::splat(m.bare as f32);
                    *px = bytes((m.sum + under) * f32x4::splat(1.0 / N as f32));
                }
            }
        }
        part
    }

    /// The tiles of a band, those side by side in one piece.
    fn runs(&self, band: usize, mut tiles: u64) -> impl Iterator<Item = Run> {
        let (tile, w, rows) = (self.tile, self.w, BAND.min(self.h - band * BAND));
        std::iter::from_fn(move || {
            let from = tiles.trailing_zeros();
            let to = from + tiles.checked_shr(from)?.trailing_ones();
            tiles &= u64::MAX.checked_shl(to).unwrap_or(0);
            Some(Run { top: (band * BAND) as i32, rows, left: (from << tile) as i32, right: ((to as usize) << tile).min(w) as i32 - 1 })
        })
    }

    /// Finds the triangles that face us. If they have `moved`, they tell the tiles they lie on.
    fn face(&mut self, verts: &[Vert], idx: &[u32], moved: Option<&[f32]>) {
        // What is lost far away stays finite. The large number makes places positive: then cutting off the fraction
        // rounds down.
        const UP: i32 = 1 << 16;
        let far = f32x4::from([4000.0, 4000.0, 7.9, 0.0]);
        let scale = f32x4::from([16.0, 16.0, DEEP, 0.0]);
        let (up, back) = (f32x4::from([UP as f32 + 0.5, UP as f32 + 0.5, 0.0, 0.0]), i32x4::from([UP, UP, 0, 0]));
        // (With an outline there are not equally many corners in every picture.)
        let more = verts.len().saturating_sub(self.grid.len());
        room_for(&mut self.grid, more);
        self.grid.clear();
        self.grid.extend(verts.iter().map(|v| {
            let p = f32x4::from(v.pos).fast_max(-far).fast_min(far);
            ((p * scale + up).fast_trunc_int() - back).to_array()
        }));
        self.seen.clear();
        self.seen.reserve_exact(self.room[0]);
        let (w, h) = (self.w as i32, self.h as i32);
        let columns = self.w.div_ceil(1 << self.tile);
        self.stir.fill(0.0);
        for (n, k) in idx.chunks(12).enumerate() {
            // Four triangles at a time. The last ones may be fewer: between three times the same corner there is nothing.
            let k: [u32; 12] = k.try_into().unwrap_or_else(|_| std::array::from_fn(|i| if i < k.len() { k[i] } else { k[0] }));
            let at = |c: usize| i32x4::transpose([0, 3, 6, 9].map(|i| i32x4::from(self.grid[k[i + c] as usize])));
            // The other way round, so that those that face us have a positive area (y points down).
            let ([ax, ay, ..], [bx, by, ..], [cx, cy, ..]) = (at(0), at(2), at(1));
            let (bx, by, cx, cy) = (bx - ax, by - ay, cx - ax, cy - ay);
            let (l, r) = (bx.min(cx).min(i32x4::ZERO), bx.max(cx).max(i32x4::ZERO));
            let (u, d) = (by.min(cy).min(i32x4::ZERO), by.max(cy).max(i32x4::ZERO));
            // For larger ones this area would be wrong, but they are not drawn.
            let area = bx * cy - cx * by;
            let good = area.cmp_gt(i32x4::ZERO) & !(r - l).max(d - u).cmp_gt(i32x4::splat(LARGE * 16));
            let mut good = good.move_mask();
            if good == 0 {
                continue;
            }
            if let Some(m) = moved {
                // They tell the tiles they lie on. Where one was before is not further away than it has moved.
                let at = |c: usize| f32x4::from([0, 3, 6, 9].map(|i| m[k[i + c] as usize]));
                let m = at(0).fast_max(at(1)).fast_max(at(2));
                let more = (m * f32x4::splat(16.0)).fast_trunc_int() + i32x4::splat(17);
                let tile = |v: i32x4, end: i32, by: u32| (v.max(i32x4::ZERO).min(i32x4::splat(end * 16 - 1)) >> by as i32).to_array();
                let (x0, x1) = (tile(ax + l - more, w, 4 + self.tile), tile(ax + r + more, w, 4 + self.tile));
                let (y0, y1, m) = (tile(ay + u - more, h, 8), tile(ay + d + more, h, 8), m.to_array());
                for i in (0..4).filter(|i| good >> i & 1 != 0) {
                    let mut mark = |x: i32, y: i32| {
                        let s = &mut self.stir[y as usize * columns + x as usize];
                        if m[i] > *s {
                            *s = m[i];
                        }
                    };
                    if x1[i] - x0[i] < 2 && y1[i] - y0[i] < 2 {
                        // So it is with nearly all of them. To mark one twice is quicker than to find out which are the same.
                        mark(x0[i], y0[i]);
                        mark(x1[i], y0[i]);
                        mark(x0[i], y1[i]);
                        mark(x1[i], y1[i]);
                    } else {
                        (y0[i]..y1[i] + 1).for_each(|y| (x0[i]..x1[i] + 1).for_each(|x| mark(x, y)));
                    }
                }
            }
            let (area, boxes) = (area.to_array(), i32x4::transpose([ax + l, ay + u, ax + r, ay + d]));
            while good != 0 {
                let i = good.trailing_zeros() as usize;
                good &= good - 1;
                let at = boxes[i].to_array();
                let [l, u, r, d] = at;
                if r > -16 && l <= w * 16 && d > -16 && u <= h * 16 {
                    room_for(&mut self.seen, 1);
                    self.seen.push(Seen { t: (n * 4 + i) as u32, area: area[i], at });
                }
            }
        }
    }

    /// Before `draw`, if there are things below that may change: where they do, the tiles are drawn again. (Empty: there
    /// is nothing below.) Gives a number that is another one as soon as anything below is.
    pub fn below(&mut self, under: &[[u8; 4]]) -> u64 {
        const ODD: u64 = 0x517C_C1B7_2722_0A95;
        let mut all = 0u64;
        let columns = self.w.div_ceil(1 << self.tile).max(1);
        for (n, (was, stale)) in self.below.iter_mut().zip(&mut self.stale).enumerate() {
            // In short: a number that is another one as soon as a single pixel is.
            let mut sum = [0u64; 4];
            let (x, y) = (n % columns << self.tile, n / columns * BAND);
            if !under.is_empty() {
                for row in under.chunks_exact(self.w).skip(y).take(BAND) {
                    for some in row[x..(x + (1 << self.tile)).min(self.w)].chunks(8) {
                        for (s, two) in sum.iter_mut().zip(some.chunks(2)) {
                            let two = two.iter().fold(0, |t, p| t << 32 | u32::from_le_bytes(*p) as u64);
                            *s = (s.rotate_left(5) ^ two).wrapping_mul(ODD);
                        }
                    }
                }
            }
            let sum = sum.into_iter().fold(0u64, |a, s| (a.rotate_left(5) ^ s).wrapping_mul(ODD));
            if std::mem::replace(was, sum) != sum {
                *stale = f32::INFINITY;
            }
            all = (all.rotate_left(5) ^ sum).wrapping_mul(ODD);
        }
        all
    }

    /// Finds the tiles that are to be drawn, and the part of the canvas they lie in.
    fn choose(&mut self, some: bool) -> [usize; 4] {
        if !some {
            self.fresh.fill(u64::MAX);
            self.stale.fill(0.0);
            return [0, 0, self.w, self.h];
        }
        let columns = self.w.div_ceil(1 << self.tile).max(1);
        let (mut every, mut top, mut bottom) = (0, usize::MAX, 0);
        for (y, ((stale, stir), fresh)) in self.stale.chunks_exact_mut(columns).zip(self.stir.chunks_exact(columns)).zip(&mut self.fresh).enumerate() {
            let mut tiles = 0u64;
            for (x, (s, m)) in stale.iter_mut().zip(stir).enumerate() {
                *s += m;
                tiles |= ((*s > self.still) as u64) << x;
            }
            // A single one between two others is drawn along: that costs less than to begin anew.
            tiles |= tiles << 1 & tiles >> 1;
            *fresh = tiles;
            if tiles != 0 {
                for (x, s) in stale.iter_mut().enumerate() {
                    if tiles >> x & 1 != 0 {
                        *s = 0.0;
                    }
                }
                (every, top, bottom) = (every | tiles, top.min(y), y + 1);
            }
        }
        if every == 0 {
            return [0; 4];
        }
        let (left, right) = (every.trailing_zeros() as usize, 64 - every.leading_zeros() as usize);
        [left << self.tile, top * BAND, (right << self.tile).min(self.w), (bottom * BAND).min(self.h)]
    }

    /// Gets the triangles ready that touch those tiles, and finds the bands they lie in.
    fn sort(&mut self, verts: &[Vert], idx: &[u32], mats: &[u8], gentle: &[bool]) {
        let line = self.line.map_or(-1, |m| m as i32);
        self.covers.clear();
        self.faces.clear();
        self.covers.reserve_exact(self.room[1]);
        self.faces.reserve_exact(self.room[1]);
        for b in &mut self.bins {
            b.list.clear();
            b.rims.clear();
            (b.left, b.right, b.busy) = (i32::MAX, -1, 0);
        }
        let more = verts.len().saturating_sub(self.lit.len());
        room_for(&mut self.lit, more);
        self.lit.resize(verts.len(), f32x4::ZERO);
        self.done.clear();
        self.done.resize(verts.len(), false);
        let (w, h) = (self.w as i32, self.h as i32);
        let last = self.bins.len() - 1;
        for s in &self.seen {
            let (t, [l, u, r, d]) = (s.t as usize, s.at);
            // The pixels it touches. One beyond the canvas counts as well: the edge of the canvas is no edge of a surface.
            let (tx0, tx1) = ((l >> 4).max(-1), ((r - 1) >> 4).min(w));
            let (ty0, ty1) = ((u >> 4).max(-1), ((d - 1) >> 4).min(h));
            if tx0 > tx1 || ty0 > ty1 {
                continue;
            }
            // To know where a surface ends, each tile also sees the pixels around it.
            let tiles = u64::MAX << ((tx0 - 1).clamp(0, w - 1) >> self.tile) & u64::MAX >> (63 - ((tx1 + 1).clamp(0, w - 1) >> self.tile));
            let bands = (ty0 - 1).max(0) as usize / BAND..((ty1 + 1) as usize / BAND).min(last) + 1;
            if self.fresh[bands.clone()].iter().all(|f| f & tiles == 0) {
                continue;
            }
            let k = [idx[t * 3] as usize, idx[t * 3 + 2] as usize, idx[t * 3 + 1] as usize];
            let [a, b, c] = k.map(|k| self.grid[k]);
            let (bx, by, cx, cy) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
            let mat = mats[t];
            if mat as i32 > line {
                for e in 0..3 {
                    let r = &mut self.grid[k[e]][3];
                    *r = r.wrapping_add(k[(e + 1) % 3] as i32).wrapping_sub(k[(e + 2) % 3] as i32);
                }
            }
            // Those whose middles are within.
            let (x0, x1) = (((l + 7) >> 4).max(-1), ((r - 8) >> 4).min(w));
            let (y0, y1) = (((u + 7) >> 4).max(-1), ((d - 8) >> 4).min(h));
            let more = (tx0 < x0) as u8 | (ty0 < y0) as u8 * 2 | (tx1 > x1) as u8 * 4 | (ty1 > y1) as u8 * 8;
            let area = s.area;
            let (dx, dy) = (x0 * 16 + 8 - a[0], y0 * 16 + 8 - a[1]);
            let (eb, ec) = (dx * cy - cx * dy, bx * dy - dx * by);
            let grow = i32x4::from([cy, -cx, -by, bx]).round_float() * f32x4::splat(16.0 / area as f32);
            // Thinner than a sixteenth of a pixel, it has no slope to speak of.
            let (zb, zc) = if area > (r - l).max(d - u) { ((b[2] - a[2]) as f32, (c[2] - a[2]) as f32) } else { (0.0, 0.0) };
            let g = grow.to_array();
            let (zx, zy) = (g[0] * zb + g[2] * zc, g[1] * zb + g[3] * zc);
            let z = a[2] as f32 + (zx * dx as f32 + zy * dy as f32) * 0.0625;
            let z = f32x4::from([zx, zy, z, 0.0]).fast_trunc_int().to_array();
            // A point right on a side belongs to one of the two triangles there, as if it lay a trifle further right.
            let tie = |right: i32, down: i32| (right < 0 || right == 0 && down < 0) as i32;
            let id = self.covers.len();
            let soft = gentle.get(t).copied().unwrap_or(false);
            if mat as i32 == line {
                self.lit[k[0]] = verts[k[0]].col.into();
            } else if soft {
                for k in k {
                    if !self.done[k] {
                        self.done[k] = true;
                        self.wishes.push(Wish { id: id as i32, x: 0.0, y: 0.0, to: k as u32 | CORNER << KIND });
                    }
                }
            }
            room_for(&mut self.covers, 1);
            room_for(&mut self.faces, 1);
            self.covers.push(Cover {
                at: i32x4::from([area - eb - ec - tie(by - cy, cx - bx), eb - tie(cy, -cx), ec - tie(-by, bx), z[2]]),
                right: i32x4::from([(by - cy) * 16, cy * 16, -by * 16, z[0]]),
                down: i32x4::from([(cx - bx) * 16, -cx * 16, bx * 16, z[1]]),
                x0: x0 as i16,
                y0: y0 as i16,
                x1: x1 as i16,
                y1: y1 as i16,
                id: id as i32 & NUMBER | (mat as i32 + 1) << MAT | (soft as i32) << 31,
                more,
                rims: 0,
            });
            let (ax, ay) = ((a[0] - 8) as f32 * 0.0625, (a[1] - 8) as f32 * 0.0625);
            let grow = if mat as i32 == line { f32x4::ZERO } else { grow };
            self.faces.push(Face { from: f32x4::from([ax, ay, ax, ay]), grow, corners: k.map(|k| k as u32), mat });
            for b in bands {
                if self.fresh[b] & tiles != 0 {
                    let b = &mut self.bins[b];
                    b.list.push(id as u32);
                    b.busy |= tiles;
                    b.left = b.left.min(tx0);
                    b.right = b.right.max(tx1);
                }
            }
        }
        for (i, (s, f)) in self.covers.iter_mut().zip(&self.faces).enumerate() {
            s.rims = if f.mat as i32 > line {
                let [a, b, c] = f.corners.map(|k| (self.grid[k as usize][3] != 0) as u8);
                b & c | (c & a) << 1 | (a & b) << 2
            } else if f.mat as i32 == line { ALL } else { 0 };
            if s.rims != 0 {
                let (y0, y1) = (s.y0 as i32 - (s.more >> 1 & 1) as i32, s.y1 as i32 + (s.more >> 3) as i32);
                for b in y0.max(0) as usize / BAND..(y1 as usize / BAND).min(last) + 1 {
                    self.bins[b].rims.push(i as u32);
                }
            }
        }
    }

    /// The first look: one point per pixel.
    fn look(&mut self, band: usize, Run { top, rows, left, right }: Run) {
        let stride = self.stride();
        // One pixel more to each side: there may be another surface.
        let (left, right, first, last) = (left - 1, right + 1, top - 1, top + rows as i32);
        for r in 0..rows + 2 {
            let span = r * stride + (left + PAD as i32) as usize..r * stride + (right + PAD as i32) as usize + 4;
            self.depth[span.clone()].fill(i32::MIN);
            self.ids[span].fill(0);
        }
        for &i in &self.bins[band].list {
            let s = &self.covers[i as usize];
            if s.rims == ALL {
                continue;
            }
            let (x0, y0) = ((s.x0 as i32).max(left), (s.y0 as i32).max(first));
            let (wide, high) = ((s.x1 as i32).min(right) - x0, (s.y1 as i32).min(last) - y0);
            if wide < 0 || high < 0 {
                continue;
            }
            let p = s.at + s.right * i32x4::splat(x0 - s.x0 as i32) + s.down * i32x4::splat(y0 - s.y0 as i32);
            let q = p + s.right + s.right;
            let [mut a, mut b, mut c, mut z] = i32x4::transpose([p, p + s.right, q, q + s.right]);
            let [da, db, dc, dz] = s.down.to_array().map(i32x4::splat);
            let id = i32x4::splat(s.id);
            let mut k = (y0 - first) as usize * stride + (x0 + PAD as i32) as usize;
            // SAFETY: columns -1 to w and the rows of the band are there, and room for four more beside them.
            let mut put = |k: usize, a: i32x4, b: i32x4, c: i32x4, z: i32x4| unsafe {
                let old = get(&self.depth, k);
                let take = z.cmp_gt(old) & !((a | b | c) >> 31i32);
                let ids = take.blend(id, get(&self.ids, k));
                set(&mut self.depth, k, take.blend(z, old));
                set(&mut self.ids, k, ids);
            };
            if wide < 4 {
                for _ in 0..=high {
                    put(k, a, b, c, z);
                    (a, b, c, z, k) = (a + da, b + db, c + dc, z + dz, k + stride);
                }
                continue;
            }
            let [ra, rb, rc, rz] = (s.right << 2i32).to_array().map(i32x4::splat);
            for _ in 0..=high {
                let (mut ea, mut eb, mut ec, mut ez) = (a, b, c, z);
                for x in (0..=wide as usize).step_by(4) {
                    put(k + x, ea, eb, ec, ez);
                    (ea, eb, ec, ez) = (ea + ra, eb + rb, ec + rc, ez + rz);
                }
                (a, b, c, z, k) = (a + da, b + db, c + dc, z + dz, k + stride);
            }
        }
    }

    /// Finds the pixels that need a closer look: those beside another surface, and those that a rim touches.
    fn mark(&mut self, band: usize, Run { top, rows, left, right }: Run) {
        let stride = self.stride();
        let (from, to) = ((left + PAD as i32) as usize, (right + PAD as i32) as usize + 1);
        self.marks[from - 1..to + 1].fill(0);
        // The tip of something thin may lie between the middles of the pixels. So wherever a surface ends in the
        // picture, its last triangles say themselves which pixels they touch.
        for &i in &self.bins[band].rims {
            let s = &self.covers[i as usize];
            let (l, u) = ((s.more & 1) as i32, (s.more >> 1 & 1) as i32);
            let (x0, x1) = ((s.x0 as i32 - l).max(left), (s.x1 as i32 + (s.more >> 2 & 1) as i32).min(right));
            let (y0, y1) = ((s.y0 as i32 - u).max(top), (s.y1 as i32 + (s.more >> 3) as i32).min(top + rows as i32 - 1));
            let near = self.faces[i as usize].corners.iter().map(|&k| self.grid[k as usize][2]).max().unwrap_or(0);
            // The points lie up to seven sixteenths of a pixel from its middle.
            let reach = (s.right.abs() + s.down.abs()) >> 4i32;
            let reach = (reach << 3i32) - reach;
            for y in y0..=y1 {
                let mut p = s.at + s.right * i32x4::splat(x0 - s.x0 as i32) + s.down * i32x4::splat(y - s.y0 as i32);
                for x in x0..=x1 {
                    let k = (y - top + 1) as usize * stride + x as usize + PAD;
                    if (p + reach).move_mask() & 7 == 0 && (s.rims == ALL || (p - reach).move_mask() & s.rims as i32 != 0) && near >= self.depth[k] {
                        self.marks[x as usize + PAD] |= 1 << (y - top);
                    }
                    p += s.right;
                }
            }
        }
        for r in 0..rows + 2 {
            let span = r * stride + from - 1..r * stride + to + 1;
            for (m, id) in self.mats[span.clone()].iter_mut().zip(&self.ids[span]) {
                *m = (id >> MAT) as u8;
            }
        }
        let n = to - from;
        for r in 1..=rows {
            let row = r * stride + from;
            let (above, own, below) = (&self.mats[row - stride..][..n], &self.mats[row - 1..][..n + 2], &self.mats[row + stride..][..n]);
            for x in (0..n).step_by(16) {
                let m = (n - x).min(16);
                let (a, o, b) = (&above[x..x + m], &own[x..x + m + 2], &below[x..x + m]);
                let mut differs = [0u8; 16];
                for i in 0..m {
                    let own = o[i + 1];
                    differs[i] = (own ^ a[i]) | (own ^ b[i]) | (own ^ o[i]) | (own ^ o[i + 2]);
                }
                for (h, eight) in differs.chunks_exact(8).enumerate() {
                    let mut bits = u64::from_le_bytes(eight.try_into().unwrap());
                    while bits != 0 {
                        let i = bits.trailing_zeros() as usize / 8;
                        bits &= !(0xFF << (i * 8));
                        self.marks[from + x + h * 8 + i] |= 1 << (r - 1);
                    }
                }
            }
        }
        self.places.clear();
        self.fine.clear();
        for x in left as usize..=right as usize {
            let mut bits = self.marks[x + PAD];
            while bits != 0 {
                let k = (bits.trailing_zeros() as usize + 1) * stride + x + PAD;
                bits &= bits - 1;
                self.places.push(Place { k: k as u32, id: self.ids[k] });
                self.fine.push(Fine { depth: [i32x4::splat(i32::MIN); 2], ids: [i32x4::ZERO; 2] });
                self.ids[k] = self.fine.len() as i32 - 1;
            }
        }
    }

    /// The second look: eight points of each marked pixel.
    fn look_closer(&mut self, band: usize, Run { top, rows, left, right }: Run) {
        if self.places.is_empty() {
            return;
        }
        let stride = self.stride();
        // Right and down side by side, for multiplying in pairs.
        let pairs: [i16x8; 2] = [0, 4].map(|h| i16x8::from(std::array::from_fn::<i16, 8, _>(|i| if i % 2 == 0 { SX[h + i / 2] } else { SY[h + i / 2] } as i16)));
        let part = |s: [i32; N]| [0, 4].map(|h| f32x4::from(std::array::from_fn::<f32, 4, _>(|i| s[h + i] as f32 * 0.0625)));
        let (fx, fy) = (part(SX), part(SY));
        for &i in &self.bins[band].list {
            let s = &self.covers[i as usize];
            let (x0, x1) = ((s.x0 as i32 - (s.more & 1) as i32).max(left), (s.x1 as i32 + (s.more >> 2 & 1) as i32).min(right));
            let (y0, y1) = ((s.y0 as i32 - (s.more >> 1 & 1) as i32).max(top), (s.y1 as i32 + (s.more >> 3) as i32).min(top + rows as i32 - 1));
            if y0 > y1 {
                continue;
            }
            let rows = ((2u64 << (y1 - y0)) - 1) << (y0 - top);
            let rows = rows | rows << 16 | rows << 32 | rows << 48;
            let mut ready = false;
            let mut off = [[i32x4::ZERO; 2]; 4];
            for x in (x0..=x1).step_by(4) {
                let c = &self.marks[x as usize + PAD..][..4];
                let mut hits = (c[0] as u64 | (c[1] as u64) << 16 | (c[2] as u64) << 32 | (c[3] as u64) << 48) & rows;
                if x1 - x < 3 {
                    hits &= (1 << (16 * (x1 - x + 1))) - 1;
                }
                if hits == 0 {
                    continue;
                }
                if !ready {
                    ready = true;
                    let (r, d) = (s.right.to_array(), s.down.to_array());
                    for q in 0..3 {
                        let v: i16x8 = same_bits(i32x4::splat((r[q] >> 4) & 0xFFFF | (d[q] >> 4) << 16));
                        off[q] = pairs.map(|p| v.dot(p));
                    }
                    let (zx, zy) = (f32x4::splat(r[3] as f32), f32x4::splat(d[3] as f32));
                    off[3] = [0, 1].map(|h| (fx[h] * zx + fy[h] * zy).fast_trunc_int());
                }
                while hits != 0 {
                    let t = hits.trailing_zeros() as i32;
                    hits &= hits - 1;
                    let (px, row) = (x + (t >> 4), t & 15);
                    let (dx, dy) = (px - s.x0 as i32, top + row - s.y0 as i32);
                    let p = s.at + s.right * i32x4::splat(dx) + s.down * i32x4::splat(dy);
                    let [a, b, c, z] = p.to_array().map(i32x4::splat);
                    let slot = self.ids[(row + 1) as usize * stride + px as usize + PAD] as usize;
                    let f = &mut self.fine[slot];
                    let id = i32x4::splat(s.id);
                    for h in 0..2 {
                        let out = ((a + off[0][h]) | (b + off[1][h]) | (c + off[2][h])) >> 31i32;
                        let z = z + off[3][h];
                        let take = z.cmp_gt(f.depth[h]) & !out;
                        f.depth[h] = take.blend(z, f.depth[h]);
                        f.ids[h] = take.blend(id, f.ids[h]);
                    }
                }
            }
        }
    }

    /// Marked pixels that show one surface only go back to the others. The rest is coloured surface by surface.
    fn edges(&mut self, Run { top, .. }: Run) {
        let stride = self.stride();
        for (slot, p) in self.places.iter().enumerate() {
            let k = p.k as usize;
            let ids: [i32; N] = same_bits(self.fine[slot].ids);
            let mat = |id: i32| id >> MAT & 0xFF;
            let one = mat(ids[0]);
            if ids.iter().all(|&i| mat(i) == one) {
                self.ids[k] = if mat(p.id) == one { p.id } else { ids[0] };
                continue;
            }
            self.ids[k] = 0;
            let (x, y) = (k % stride - PAD, k / stride - 1 + top as usize);
            let mut done = [false; N];
            let mut m = Mix { sum: f32x4::ZERO, at: (y * self.w + x) as u32, bare: N as u32 };
            for i in 0..N {
                if done[i] || ids[i] == 0 || self.bares(ids[i]) {
                    continue;
                }
                let (mut n, mut sx, mut sy) = (0, 0, 0);
                for j in i..N {
                    if mat(ids[j]) == mat(ids[i]) {
                        done[j] = true;
                        n += 1;
                        sx += SX[j];
                        sy += SY[j];
                    }
                }
                let f = 0.0625 / n as f32;
                let (x, y) = (x as f32 + sx as f32 * f, y as f32 + sy as f32 * f);
                if ids[i] < 0 {
                    m.sum += self.blend(ids[i], x, y) * f32x4::splat(n as f32);
                } else {
                    self.wishes.push(Wish { id: ids[i], x, y, to: self.mixes.len() as u32 | n << KIND });
                }
                m.bare -= n;
            }
            self.mixes.push(m);
        }
    }

    /// Colours the pixels that lie well inside of a surface: gentle ones here, the others are wished for.
    fn inside(&mut self, Run { top, rows, left, right }: Run, out: &mut [[u8; 4]]) {
        let (left, right) = (left as usize, right as usize);
        for r in 0..rows {
            let row = (r + 1) * self.stride() + PAD;
            let y = top as usize + r;
            // What lies beyond was only for finding edges.
            self.ids[row + right + 1..][..4].fill(0);
            let line = &mut out[y * self.w..][..self.w];
            for x in (left..=right).step_by(4) {
                let ids: [i32; 4] = self.ids[row + x..][..4].try_into().unwrap();
                if ids == [0; 4] {
                    continue;
                }
                if ids[0] & ids[1] & ids[2] & ids[3] < 0 {
                    let f = ids.map(|id| &self.faces[(id & NUMBER) as usize]);
                    let k = weigh(f, std::array::from_fn(|i| [(x + i) as f32, y as f32]));
                    let c = std::array::from_fn(|i| mix(f[i].corners.map(|k| self.lit[k as usize]), k[i]));
                    line[x..x + 4].copy_from_slice(&four(c));
                    continue;
                }
                for (i, id) in ids.into_iter().enumerate() {
                    if id < 0 {
                        line[x + i] = bytes(self.blend(id, (x + i) as f32, y as f32));
                    } else if id > 0 && !self.bares(id) {
                        self.wishes.push(Wish { id, x: (x + i) as f32, y: y as f32, to: (y * self.w + x + i) as u32 });
                    }
                }
            }
        }
    }

    /// Finds the colours that were wished for, four at a time.
    fn grant(&mut self, verts: &[Vert], out: &mut [[u8; 4]], shade: &dyn Fn(&[Spot; 4]) -> [f32x4; 4]) {
        for some in self.wishes.chunks(4) {
            // The last ones may be less than four: then one is asked for more than once.
            let w: [Wish; 4] = std::array::from_fn(|i| some[i.min(some.len() - 1)]);
            let kind = w.map(|w| w.to >> KIND);
            let to = w.map(|w| (w.to & ((1 << KIND) - 1)) as usize);
            // SAFETY: `sort` made the triangles, and has looked up each of their corners in a list as long as `verts`.
            let f = w.map(|w| unsafe { self.faces.get_unchecked((w.id & NUMBER) as usize) });
            let k = weigh(f, w.map(|w| [w.x, w.y]));
            let spots = std::array::from_fn(|i| {
                // Between three times the same corner there is only this corner.
                let corners = if kind[i] == CORNER { [to[i] as u32; 3] } else { f[i].corners };
                let v = corners.map(|c| unsafe { verts.get_unchecked(c as usize) });
                let mix = |of: fn(&Vert) -> [f32; 4]| mix(v.map(|v| f32x4::from(of(v))), k[i]).to_array();
                Spot { nrm: mix(|v| v.nrm), col: mix(|v| v.col), rest: mix(|v| v.rest), mat: f[i].mat }
            });
            let c = shade(&spots).map(|c| c * f32x4::splat(255.0));
            if kind == [0; 4] {
                let c = four(c);
                (0..some.len()).for_each(|i| out[to[i]] = [c[i][0], c[i][1], c[i][2], 255]);
                continue;
            }
            for i in 0..some.len() {
                let [r, g, b, _] = c[i].to_array();
                let c = f32x4::from([r, g, b, 255.0]);
                match kind[i] {
                    0 => out[to[i]] = bytes(c),
                    CORNER => self.lit[to[i]] = c,
                    n => self.mixes[to[i]].sum += c * f32x4::splat(n as f32),
                }
            }
        }
        self.wishes.clear();
    }

    /// Is it one through which the picture below is seen?
    #[inline(always)]
    fn bares(&self, id: i32) -> bool {
        let m = ((id >> MAT & 0xFF) - 1) as usize;
        self.holes[m / 64] >> (m % 64) & 1 == 1
    }

    /// The colour of a gentle triangle at a place.
    #[inline(always)]
    fn blend(&self, id: i32, x: f32, y: f32) -> f32x4 {
        let f = &self.faces[(id & NUMBER) as usize];
        if Some(f.mat) == self.line {
            return self.lit[f.corners[0] as usize];
        }
        mix(f.corners.map(|k| self.lit[k as usize]), weigh([f; 4], [[x, y]; 4])[0])
    }
}

/// A `shade` for `Raster::draw` that colours each spot by itself.
pub fn each(shade: impl Fn(&Spot) -> [f32; 3]) -> impl Fn(&[Spot; 4]) -> [f32x4; 4] {
    move |s| s.each_ref().map(|s| { let c = shade(s); f32x4::from([c[0], c[1], c[2], 0.0]) })
}

/// How much their three corners weigh at four places in pixels (whole numbers are the middles), each on a triangle of
/// its own. A place may lie a little outside of it; the colour stays between those of the corners.
#[inline(always)]
fn weigh(f: [&Face; 4], at: [[f32; 2]; 4]) -> [[f32; 4]; 4] {
    let d = std::array::from_fn(|i| (f32x4::from([at[i][0], at[i][1], at[i][0], at[i][1]]) - f[i].from) * f[i].grow);
    let d = f32x4::transpose(d);
    let (b, c) = ((d[0] + d[1]).fast_max(f32x4::ZERO), (d[2] + d[3]).fast_max(f32x4::ZERO));
    let k = f32x4::ONE / (b + c).fast_max(f32x4::ONE);
    let (b, c) = (b * k, c * k);
    f32x4::transpose([f32x4::ONE - b - c, b, c, f32x4::ZERO]).map(|k| k.to_array())
}

#[inline(always)]
fn mix(v: [f32x4; 3], k: [f32; 4]) -> f32x4 {
    v[0] * f32x4::splat(k[0]) + v[1] * f32x4::splat(k[1]) + v[2] * f32x4::splat(k[2])
}

#[inline(always)]
pub(crate) fn same_bits<A: Copy, B: Copy>(a: A) -> B {
    const { assert!(size_of::<A>() == size_of::<B>()) };
    unsafe { std::mem::transmute_copy(&a) }
}

#[inline(always)]
unsafe fn get(v: &[i32], k: usize) -> i32x4 {
    debug_assert!(k + 4 <= v.len());
    i32x4::from(v.as_ptr().add(k).cast::<[i32; 4]>().read_unaligned())
}

#[inline(always)]
unsafe fn set(v: &mut [i32], k: usize, a: i32x4) {
    debug_assert!(k + 4 <= v.len());
    v.as_mut_ptr().add(k).cast::<[i32; 4]>().write_unaligned(a.to_array());
}

/// A colour up to 255 each, rounded.
#[inline(always)]
fn bytes(c: f32x4) -> [u8; 4] {
    four([c; 4])[0]
}

/// The same for four.
#[inline(always)]
fn four(c: [f32x4; 4]) -> [[u8; 4]; 4] {
    let c = c.map(|c| (c + f32x4::splat(0.5)).fast_trunc_int());
    let half = |a: i32x4, b: i32x4| i16x8::from_i32x8_saturate(same_bits([a, b]));
    same_bits(u8x16::narrow_i16x8(half(c[0], c[1]), half(c[2], c[3])))
}

/// Linear light to screen values, less than a quarter of a step off (above 0.002; what is darker is black to the eye).
#[inline(always)]
pub fn encode4(v: f32x4) -> f32x4 {
    let s = v.fast_max(f32x4::ZERO).fast_min(f32x4::ONE).sqrt();
    let k = f32x4::splat;
    ((((k(-0.316_734_1) * s + k(0.858_845_1)) * s + k(-0.956_927_4)) * s + k(1.451_326_7)) * s + k(-0.037_289_2)).fast_max(f32x4::ZERO)
}

/// The same for a single number.
#[inline(always)]
pub fn encode(v: f32) -> f32 {
    let s = v.clamp(0.0, 1.0).sqrt();
    ((((-0.316_734_1 * s + 0.858_845_1) * s - 0.956_927_4) * s + 1.451_326_7) * s - 0.037_289_2).max(0.0)
}

/// Screen values (as people write colours: 0xRRGGBB) to linear light.
pub fn hex(c: u32) -> glam::Vec3 {
    let f = |v: u32| {
        let v = (v & 255) as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    glam::Vec3::new(f(c >> 16), f(c >> 8), f(c))
}

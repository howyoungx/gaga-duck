//! A flip-book. Whoever sleeps only breathes, and one breath looks like the other. So its pictures are kept: what was
//! drawn once is not drawn again, the page that fits is turned up.
use crate::canvas::{join, Canvas, Block, Px};
use crate::rig::Shown;

/// How far things may be from where a page shows them (pixels on a screen of the usual fineness). At eight pictures a
/// second the quilt goes further than that from one picture to the next.
pub const NEAR: f32 = 0.3;
/// So many pages at most. A breath fills about a dozen.
const PAGES: usize = 16;
/// And never more bytes than this: on a very fine screen each page is large.
const ROOM: usize = 4_800_000;
/// So many pages turned up in a row are a whole breath.
const BREATH: u32 = 40;
/// A page that has come again makes room only when it has not been turned up for so many pictures.
const OLD: u32 = 3 * BREATH;
/// Nobody sees a difference of so many steps out of 255.
const SLIGHT: u8 = 2;

/// Some pixels of a picture: from which to which, and what is there.
#[derive(Default)]
struct Pieces {
    runs: Vec<[u32; 2]>,
    px: Vec<Px>,
}

impl Pieces {
    /// Those that are another colour than on `base`.
    fn of(px: &[Px], base: &[Px]) -> Pieces {
        let mut p = Pieces::default();
        // Of four side by side it is asked first whether they are the same: most are.
        for (k, (a, b)) in px.chunks(4).zip(base.chunks(4)).enumerate().filter(|(_, (a, b))| a != b) {
            for (i, _) in a.iter().zip(b).enumerate().filter(|(_, (a, b))| (0..4).any(|c| a[c].abs_diff(b[c]) > SLIGHT)) {
                let at = (k * 4 + i) as u32;
                match p.runs.last_mut() {
                    // A few more pixels cost less than one more run.
                    Some(r) if at - r[1] < 3 => r[1] = at + 1,
                    _ => p.runs.push([at, at + 1]),
                }
            }
        }
        p.px.reserve_exact(p.runs.iter().map(|r| (r[1] - r[0]) as usize).sum());
        p.runs.iter().for_each(|r| p.px.extend_from_slice(&px[r[0] as usize..r[1] as usize]));
        p.runs.shrink_to_fit();
        p
    }
    fn onto(&self, out: &mut [Px]) {
        let mut rest = &self.px[..];
        for &[a, b] in &self.runs {
            let (own, more) = rest.split_at((b - a) as usize);
            out[a as usize..b as usize].copy_from_slice(own);
            rest = more;
        }
    }
    /// The part around them all, in a picture `w` wide.
    fn part(&self, w: usize) -> Block {
        self.runs.iter().map(|r| r.map(|i| i as usize)).fold([0; 4], |p, [a, b]| {
            let (y, end) = (a / w, (b - 1) / w);
            join(p, if y == end { [a % w, y, (b - 1) % w + 1, y + 1] } else { [0, y, w, end + 1] })
        })
    }
    fn bytes(&self) -> usize {
        self.px.capacity() * 4 + self.runs.capacity() * 8
    }
}

struct Page {
    shows: Shown,
    /// What lay below it all (see `Raster::below`).
    below: u64,
    /// Where it is another one than the first picture.
    own: Pieces,
    part: Block,
    /// It has come again; and when it was turned up last.
    again: bool,
    last: u32,
}

#[derive(Default)]
pub struct Book {
    first: Pieces,
    pages: Vec<Page>,
    /// The page that people see now, if they see one.
    open: Option<usize>,
    /// Pixels of a picture.
    size: usize,
    /// Pictures since it was begun; and how many pages in a row have been turned up.
    now: u32,
    row: u32,
}

impl Book {
    /// Turns up the page that comes closest to what there is now, if there is one closer than `near` pixels. `far` tells
    /// how far one is, if it is closer than so much (see `Rig::far`). Gives the part of the picture that may be another
    /// one than before.
    pub fn turn(&mut self, out: &mut Canvas, below: u64, near: f32, far: &dyn Fn(&Shown, f32) -> Option<f32>) -> Option<Block> {
        self.now += 1;
        let was = self.open.take();
        let (mut best, mut most) = (None, near);
        for (i, p) in self.pages.iter().enumerate().filter(|p| p.1.below == below) {
            if let Some(d) = far(&p.shows, most) {
                (best, most) = (Some(i), d);
            }
        }
        let i = best.filter(|_| self.size == out.px.len())?;
        (self.open, self.row) = (best, self.row + 1);
        (self.pages[i].again, self.pages[i].last) = (true, self.now);
        out.px.fill([0; 4]);
        self.first.onto(&mut out.px);
        self.pages[i].own.onto(&mut out.px);
        Some(match was {
            Some(k) if k == i => [0; 4],
            Some(k) if self.pages[k].below == below => join(self.pages[k].part, self.pages[i].part),
            _ => [0, 0, out.w, out.h],
        })
    }
    /// People see one of its pages now.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }
    /// For a whole breath now nothing had to be drawn. Told once.
    pub fn goes_by_itself(&self) -> bool {
        self.row == BREATH
    }

    /// Keeps a picture that has just been drawn.
    pub fn keep(&mut self, shows: Shown, below: u64, c: &Canvas) {
        let px = &c.px[..];
        self.row = 0;
        let mut base = vec![[0; 4]; px.len()];
        let mut own = Pieces::default();
        if self.size == px.len() {
            self.first.onto(&mut base);
            own = Pieces::of(px, &base);
        }
        if self.size != px.len() || own.px.len() > self.first.px.len() / 5 * 2 {
            // All looks different now (it has drawn up its quilt, the lamp has gone out), much more than by a breath: this is
            // the first one of others.
            base.fill([0; 4]);
            *self = Book { first: Pieces::of(px, &base), size: px.len(), ..Book::default() };
            own = Pieces::default();
        }
        while self.pages.len() == PAGES || !self.pages.is_empty() && self.size().1 + own.bytes() > ROOM {
            // First those go that have never come again, the oldest of them.
            let (i, p) = self.pages.iter().enumerate().min_by_key(|p| (p.1.again, p.1.last)).unwrap();
            if p.again && self.now - p.last < OLD {
                return;
            }
            self.pages.swap_remove(i);
        }
        self.pages.push(Page { shows, below, part: own.part(c.w.max(1)), own, again: false, last: self.now });
    }

    /// Empties it.
    pub fn close(&mut self) {
        *self = Book::default();
    }
    /// How many pages there are, and how many bytes all of it takes. For measuring.
    pub fn size(&self) -> (usize, usize) {
        (self.pages.len(), self.first.bytes() + self.pages.iter().map(|p| p.own.bytes() + p.shows.bytes()).sum::<usize>())
    }
}

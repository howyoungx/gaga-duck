//! How people get about in the menu that we draw ourselves (panel.rs of the Windows shell: how it looks, and where its parts go).
//! Nothing of macOS in here: menu.rs brings what the hand does, and shows what comes of it. So all of it can be tried anywhere
//! (crates/studio/examples/macmenu.rs).
use crate::panel::{beside, first, seat, Marks, Panel};
use crate::screens::Rect;
use gaga_core::glam::Vec2;
use gaga_core::menu::Item;

/// Seconds a pointer has to rest on a line before its menu opens: long enough to cross a neighbour on the way into the open one.
const RESTS: f64 = 0.13;
/// One that would not fit on the screen may be made a little smaller, before it has to be scrolled.
const SMALLER: [f32; 3] = [1.0, 0.94, 0.88];

/// What becomes of the menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Then {
    Stays,
    Chosen(u32),
    Closes,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    First,
    Last,
    Take,
    Back,
    Away,
}

pub struct Menu {
    /// The first one, the one that is open behind it, and so on.
    pub panels: Vec<Panel>,
    screen: Rect,
    scale: f32,
    /// The duck's face: none of them is to lie on it.
    face: Option<Rect>,
    /// The marked line, and which panel it is in; it was marked with the keys.
    focus: Option<(usize, usize)>,
    ring: bool,
    /// Menus open to the right.
    right: bool,
    /// Where the pointer is, and on what line.
    pointer: Vec2,
    under: Option<(usize, usize)>,
    /// When a line will have been pointed at long enough.
    rests: Option<(f64, usize, usize)>,
    now: f64,
    /// The line that the duck has not read yet.
    over: Option<u32>,
}

/// A panel, and the scale it has come to.
fn panel(items: &[Item], scale: f32, screen: &Rect, t: f64) -> (Panel, f32) {
    // One that ends before the screen does is there as a whole.
    let whole = |p: &Panel, s: f32| (p.at.h() as f32) < screen.h() as f32 - 16.0 * s - 1.0;
    let new = |s: f32| (Panel::new(items.to_vec(), s, screen, t), s);
    SMALLER.iter().map(|k| new(scale * k)).find(|(p, s)| whole(p, *s)).unwrap_or_else(|| new(scale))
}

impl Menu {
    /// With its corner at `at`, or where there is room for it. `screen`: what may be covered of it. `clear`: it stands beside the
    /// face, should it come to lie on it.
    pub fn open(items: Vec<Item>, at: Vec2, scale: f32, screen: Rect, face: Option<Rect>, clear: bool, pointer: Vec2, t: f64) -> Self {
        let (mut p, scale) = panel(&items, scale, &screen, t);
        let (x, y, right) = beside(&p.at, &screen, scale, (at.x as i32, at.y as i32), face.filter(|_| clear));
        // It grows out of the place that was clicked: above the Dock that is upwards.
        p.put(x, y, at);
        Menu { panels: vec![p], screen, scale, face, focus: None, ring: false, right, pointer, under: None, rests: None, now: t, over: None }
    }

    /// Which panel is there, and which line of it.
    fn at(&self, p: Vec2) -> Option<(usize, Option<usize>)> {
        let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
        (0..self.panels.len()).rev().find(|i| self.panels[*i].holds(x, y)).map(|i| (i, self.panels[i].hit(x, y)))
    }
    pub fn holds(&self, p: Vec2) -> bool {
        self.at(p).is_some()
    }
    /// The line that the duck should read along with now, if it is another one.
    pub fn over(&mut self) -> Option<u32> {
        self.over.take()
    }

    /// The button has come up there.
    pub fn release(&mut self, p: Vec2) -> Then {
        if let Some((depth, Some(row))) = self.at(p) {
            self.mark(Some((depth, row)), false);
            return self.take(depth, row, false);
        }
        Then::Stays
    }

    /// `by`: so far down, in the pixels of the page.
    pub fn wheel(&mut self, p: Vec2, by: f32) {
        if let Some((depth, _)) = self.at(p) {
            self.panels[depth].wheel(by);
            self.pointed();
        }
    }

    fn pointed(&mut self) {
        let under = self.at(self.pointer).and_then(|(depth, row)| Some((depth, row?)));
        if under != self.under {
            self.under = under;
            if let Some((depth, row)) = under {
                self.mark(under, false);
                self.rests = Some((self.now + RESTS, depth, row));
            }
        }
    }

    fn mark(&mut self, to: Option<(usize, usize)>, ring: bool) {
        self.ring = ring;
        if self.focus != to {
            self.focus = to;
            if let Some((depth, row)) = to {
                self.over = Some(first(&self.panels[depth].items[row]));
            }
        }
    }

    fn take(&mut self, depth: usize, row: usize, keys: bool) -> Then {
        match &self.panels[depth].items[row] {
            Item::Do { id, .. } if *id != 0 => return Then::Chosen(*id),
            Item::Sub { .. } => {
                if self.panels[depth].open != Some(row) {
                    self.deeper(depth, row);
                }
                if let Some(start) = self.panels.get(depth + 1).filter(|_| keys).and_then(|p| p.start()) {
                    self.panels[depth + 1].reveal(start);
                    self.mark(Some((depth + 1, start)), true);
                }
            }
            _ => {}
        }
        Then::Stays
    }

    /// Closes all menus behind this one.
    fn cut(&mut self, depth: usize) {
        self.panels.truncate(depth + 1);
        self.panels[depth].open = None;
        self.focus = self.focus.filter(|f| f.0 <= depth);
        self.under = self.under.filter(|u| u.0 <= depth);
    }

    /// Opens the menu behind a line.
    fn deeper(&mut self, depth: usize, row: usize) {
        self.rests = None;
        self.cut(depth);
        let Item::Sub { items, .. } = &self.panels[depth].items[row] else { return };
        // (As large as the first: that is what `scale` has become.)
        let (mut p, _) = panel(items, self.scale, &self.screen, self.now);
        let r = self.panels[depth].row(row);
        let from: Vec<Rect> = self.panels.iter().map(|p| p.at).collect();
        let (x, y, right) = seat(&p.at, &self.screen, self.scale, &r, &from, self.face, self.right);
        self.right = right;
        p.put(x, y, Vec2::new(if right { x } else { x + p.at.w() } as f32, (r.t + r.b) as f32 * 0.5));
        self.panels[depth].open = Some(row);
        self.panels.push(p);
    }

    pub fn key(&mut self, key: Key) -> Then {
        let last = self.panels.len() - 1;
        let here = self.focus.filter(|f| f.0 == last).map(|f| f.1);
        let p = &self.panels[last];
        let to = match (key, self.focus) {
            (Key::Down, _) => p.next(here, 1),
            (Key::Up, _) => p.next(here, -1),
            (Key::First, _) => p.next(None, 1),
            (Key::Last, _) => p.next(None, -1),
            (Key::Take, Some((depth, row))) => return self.take(depth, row, true),
            (Key::Right, Some((depth, row))) if matches!(self.panels[depth].items[row], Item::Sub { .. }) => return self.take(depth, row, true),
            (Key::Left | Key::Back, _) if last > 0 => {
                let from = self.panels[last - 1].open.map(|row| (last - 1, row));
                self.rests = None;
                self.cut(last - 1);
                self.mark(from, true);
                None
            }
            (Key::Back | Key::Away, _) => return Then::Closes,
            _ => None,
        };
        if let Some(row) = to {
            self.rests = None;
            self.panels[last].reveal(row);
            self.mark(Some((last, row)), true);
        }
        Then::Stays
    }

    /// Goes to a line as the keys would, and opens all that is on the way. Returns whether there is such a line.
    pub fn lead(&mut self, id: u32) -> bool {
        fn way(items: &[Item], id: u32) -> Option<Vec<usize>> {
            items.iter().enumerate().find_map(|(i, item)| match item {
                Item::Do { id: own, .. } => (*own == id).then(|| vec![i]),
                Item::Sub { items, .. } => way(items, id).map(|mut w| {
                    w.insert(0, i);
                    w
                }),
                Item::Line => None,
            })
        }
        let Some(all) = way(&self.panels[0].items, id) else { return false };
        for (depth, row) in all.iter().copied().enumerate() {
            self.panels[depth].reveal(row);
            if depth + 1 < all.len() {
                self.deeper(depth, row);
            } else {
                self.cut(depth);
                self.mark(Some((depth, row)), true);
            }
        }
        true
    }

    /// Time goes on. `out` of the panels is what is to be seen of them then; returned is which of these pictures are new.
    pub fn step(&mut self, t: f64, pointer: Vec2, face: Option<Rect>) -> Vec<bool> {
        let dt = (t - self.now).clamp(0.0, 0.05) as f32;
        (self.now, self.face) = (t, face);
        // A menu opens below a mouse that has kept still: nobody has pointed at that line.
        if pointer != self.pointer {
            self.pointer = pointer;
            self.pointed();
        }
        if let Some((_, depth, row)) = self.rests.filter(|r| t >= r.0) {
            self.rests = None;
            if self.panels.get(depth).is_some_and(|p| p.open != Some(row)) {
                if matches!(self.panels[depth].items[row], Item::Sub { .. }) {
                    self.deeper(depth, row);
                } else {
                    self.cut(depth);
                }
            }
        }
        if let Some((depth, _)) = self.at(self.pointer).filter(|_| !self.ring) {
            let p = &mut self.panels[depth];
            let way = p.more(self.pointer.x as i32, self.pointer.y as i32);
            if way != 0.0 {
                p.wheel(way * 420.0 * dt);
                self.pointed();
            }
        }
        let (focus, ring) = (self.focus, self.ring);
        self.panels
            .iter_mut()
            .enumerate()
            .map(|(i, p)| {
                let marks = Marks { focus: focus.filter(|f| f.0 == i).map(|f| f.1), open: p.open, ring };
                p.draw(t, marks)
            })
            .collect()
    }
}

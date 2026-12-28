//! Unpacks assets/letters.bin: the strokes of all letters. tools/letters/make.py writes it and tells how it is made;
//! the steps here must be the same as in its `tell`.

const FILE: &[u8] = include_bytes!("../../assets/letters.bin");
/// The grid that places are rounded to, in thousandths of the letter's size: fine for signs, coarse for characters.
const FINE: i16 = 2;
const COARSE: i16 = 6;

/// A place on an outline, or the handle of a curve. Places halfway between two handles are left out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    pub x: i16,
    pub y: i16,
    pub on: bool,
}

#[derive(Clone, Copy)]
struct Entry {
    code: u32,
    /// Width of the letter with its margins.
    advance: u16,
    rings: (u32, u32),
}

/// All letters, in thousandths of their size: y up from the line they stand on, ink on the right of the way.
#[derive(Default)]
pub struct Letters {
    all: Vec<Entry>,
    rings: Vec<(u32, u32)>,
    dots: Vec<Dot>,
}

/// Reads bits by odds that learn: what happened often costs little.
struct Pen<'a> {
    data: &'a [u8],
    range: u32,
    code: u32,
    odds: Vec<(u16, u8)>,
}

// Where the odds of each question are kept.
const START: usize = 0;
const DIGITS: usize = START + 16;
const HIGH: usize = DIGITS + 12 * 6 * 16;
const LOW: usize = HIGH + 12 * 16 * 4;
const WIDE: usize = LOW + 1;
const NEAR: usize = WIDE + 1;
const OFF: usize = NEAR + 16;
const WAY: usize = OFF + 4 * 32;
const END: usize = WAY + 19 * 3 * 10 * 32;

impl Pen<'_> {
    fn bit(&mut self, k: usize) -> usize {
        let (p, n) = &mut self.odds[k];
        let cut = (self.range >> 12) * (*p as u32 >> 4).max(1);
        let yes = self.code < cut;
        if yes {
            self.range = cut;
        } else {
            self.range -= cut;
            self.code -= cut;
        }
        // It learns fast at first, then calmly.
        let goal = if yes { 65535 } else { 0 };
        *p = (*p as i32 + ((goal - *p as i32) * (40960 / (10 * *n as i32 + 16)) >> 12)) as u16;
        *n = (*n + 1).min(62);
        while self.range < 1 << 24 {
            self.range <<= 8;
            let (b, rest) = self.data.split_first().unwrap_or((&0, &[]));
            self.code = self.code << 8 | *b as u32;
            self.data = rest;
        }
        yes as usize
    }
    fn tree(&mut self, k: usize, bits: u32) -> usize {
        let mut m = 1;
        for _ in 0..bits {
            m = m * 2 + self.bit(k + m);
        }
        m - (1 << bits)
    }
    /// A whole number from 1 up: how many digits, then the digits. `what` and `when` say which numbers are alike.
    fn size(&mut self, what: usize, when: usize) -> i16 {
        let n = self.tree(DIGITS + (what * 6 + when) * 16, 4);
        let (mut a, mut m) = (1, 1);
        for i in 0..n {
            let b = if i < 2 { self.bit(HIGH + (what * 16 + n) * 4 + m) } else { self.bit(LOW) };
            a = a * 2 + b;
            m = m * 2 + b;
        }
        a as i16
    }
}

fn way(v: i16) -> usize {
    (v.signum() + 1) as usize
}

impl Letters {
    pub fn unpack() -> Self {
        let mut pen = Pen { data: &FILE[2..], range: u32::MAX, code: 0, odds: vec![(1 << 15, 0); END] };
        for _ in 0..4 {
            pen.code = pen.code << 8 | pen.data[0] as u32;
            pen.data = &pen.data[1..];
        }
        let n = u16::from_le_bytes([FILE[0], FILE[1]]) as usize;
        let mut l = Letters { all: Vec::with_capacity(n), ..Default::default() };
        let mut code = 0;
        for _ in 0..n {
            code += pen.size(10, 0) as u32;
            let narrow = pen.bit(WIDE) == 0;
            let advance = if narrow { pen.size(11, 0) * FINE } else { 1000 };
            let first = l.rings.len() as u32;
            l.letter(&mut pen, if narrow { FINE } else { COARSE });
            l.all.push(Entry { code, advance: advance as u16, rings: (first, l.rings.len() as u32) });
        }
        l.dots.shrink_to_fit();
        l.rings.shrink_to_fit();
        l
    }

    fn letter(&mut self, pen: &mut Pen, grid: i16) {
        let mut last = [0i16; 2];
        for r in 0.. {
            let later = (r > 0) as usize;
            let first = self.dots.len();
            for a in 0..2 {
                let w = pen.tree(START + (a * 2 + later) * 4, 2) as i16;
                if w == 3 {
                    return;
                }
                if w != 1 {
                    last[a] += (w - 1) * pen.size(8 + a, later);
                }
            }
            let mut at = last;
            let mut put = |at: [i16; 2], on| self.dots.push(Dot { x: at[0] * grid, y: at[1] * grid, on });
            put(at, true);
            // The steps from place to place; the last end of a stroke; what the last step was.
            let mut steps = vec![[0i16; 2]];
            let (mut cap, mut was, mut length, mut was_on) = (0, 0, 0, true);
            loop {
                let i = steps.len();
                // Behind the end of a stroke its outline runs back beside the way it came.
                let back = if cap > 0 && 2 * cap > i { Some(steps[2 * cap - i]) } else { None };
                let hint = back.map_or(0, |b| 1 + way(-b[0]) * 3 + way(-b[1]));
                let sym = pen.tree(WAY + ((was * 3 + length) * 10 + hint) * 32, 5);
                if sym == 0 {
                    break;
                }
                let on = sym <= 9;
                let ways = [(sym - 1) % 9 / 3, (sym - 1) % 3].map(|w| w as i16 - 1);
                let kind = if !on { 3 } else if ways[1] == 0 { 0 } else if ways[0] == 0 { 1 } else { 2 };
                let mut step = [0i16; 2];
                for a in 0..2 {
                    if ways[a] == 0 {
                        continue;
                    }
                    let beside = back.map(|b| b[a]).filter(|b| b.signum() == -ways[a]).map(i16::abs);
                    let size = match beside {
                        Some(b) if pen.bit(NEAR + kind * 4 + (b as usize >> 3).min(3)) == 1 => b + pen.tree(OFF + kind * 32, 5) as i16 - 16,
                        _ => pen.size(a + 2 * kind.max(1) - 2, if kind < 2 { length } else { 3 + (was > 9) as usize }),
                    };
                    step[a] = ways[a] * size;
                    at[a] += step[a];
                }
                put(at, on);
                steps.push(step);
                let short = (step[0] as i32).pow(2) + (step[1] as i32).pow(2) <= 21 * 21;
                if on && short && i > 1 && was_on {
                    cap = i;
                }
                (was, length, was_on) = (sym, if short { 1 } else { 2 }, on);
            }
            self.rings.push((first as u32, self.dots.len() as u32));
        }
    }

    /// The number of a letter, if we have it.
    pub fn find(&self, c: char) -> Option<usize> {
        self.all.binary_search_by_key(&(c as u32), |e| e.code).ok()
    }
    pub fn advance(&self, i: usize) -> f32 {
        self.all[i].advance as f32 * 0.001
    }
    pub fn rings(&self, i: usize) -> impl Iterator<Item = &[Dot]> {
        let (a, b) = self.all[i].rings;
        self.rings[a as usize..b as usize].iter().map(|&(a, b)| &self.dots[a as usize..b as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_letters_in_a_small_file() {
        let l = Letters::unpack();
        assert!(l.all.len() > 2000 && FILE.len() <= 160 * 1024, "{} letters, {} bytes", l.all.len(), FILE.len());
        assert!(l.all.is_sorted_by_key(|e| e.code));
        for (i, e) in l.all.iter().enumerate() {
            assert!(l.rings(i).all(|r| r.len() > 2 && r[0].on), "{:?}", char::from_u32(e.code));
        }
    }
}

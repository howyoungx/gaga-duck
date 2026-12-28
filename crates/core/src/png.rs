//! Writes a picture as a PNG file, with its transparency: for the clipboard, for a download.
use crate::canvas::{unpremultiply, Canvas};

/// The file.
pub fn write(c: &Canvas) -> Vec<u8> {
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = [(c.w as u32).to_be_bytes(), (c.h as u32).to_be_bytes()].concat();
    // Eight bits a channel, red green blue alpha.
    head.extend([8, 6, 0, 0, 0]);
    chunk(&mut o, b"IHDR", &head);
    chunk(&mut o, b"IDAT", &zip(&rows(c)));
    chunk(&mut o, b"IEND", &[]);
    o
}

fn chunk(o: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    o.extend((data.len() as u32).to_be_bytes());
    let from = o.len();
    o.extend(name);
    o.extend(data);
    o.extend(crc(&o[from..]).to_be_bytes());
}

fn crc(data: &[u8]) -> u32 {
    !data.iter().fold(!0, |c, b| (0..8).fold(c ^ *b as u32, |c, _| c >> 1 ^ (c & 1) * 0xEDB8_8320))
}

/// Every row as what it differs by from what its neighbours let one expect: of five ways to guess, the best for the row.
fn rows(c: &Canvas) -> Vec<u8> {
    let mut px = vec![[0; 4]; c.px.len()];
    unpremultiply(&c.px, &mut px);
    let (wide, raw) = (c.w * 4, px.concat());
    let empty = vec![0; wide];
    let mut o = Vec::with_capacity((wide + 1) * c.h);
    for (y, row) in raw.chunks_exact(wide).enumerate() {
        let up = if y > 0 { &raw[(y - 1) * wide..y * wide] } else { &empty };
        let guess = |way: u8, i: usize| {
            let left = |r: &[u8]| if i >= 4 { r[i - 4] } else { 0 };
            let (a, b, d) = (left(row), up[i], left(up));
            match way {
                0 => 0,
                1 => a,
                2 => b,
                3 => ((a as u16 + b as u16) / 2) as u8,
                _ => {
                    // Whichever of the three is nearest to a plane through them.
                    let p = a as i32 + b as i32 - d as i32;
                    [a, b, d].into_iter().min_by_key(|v| (p - *v as i32).abs()).unwrap_or(0)
                }
            }
        };
        let cost = |way: u8| (0..wide).map(|i| (row[i].wrapping_sub(guess(way, i)) as i8).unsigned_abs() as u32).sum::<u32>();
        let way = (0..5).min_by_key(|w| cost(*w)).unwrap_or(0);
        o.push(way);
        o.extend((0..wide).map(|i| row[i].wrapping_sub(guess(way, i))));
    }
    o
}

/// Bits, the lowest first.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    held: u64,
    n: u32,
}

impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.held |= (v as u64) << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.held as u8);
            self.held >>= 8;
            self.n -= 8;
        }
    }
    /// A letter of the fixed alphabet; codes are written the highest bit first.
    fn letter(&mut self, l: u32) {
        let (code, n) = match l {
            0..=143 => (0x30 + l, 8),
            144..=255 => (0x190 + l - 144, 9),
            256..=279 => (l - 256, 7),
            _ => (0xC0 + l - 280, 8),
        };
        self.put(code.reverse_bits() >> (32 - n), n);
    }
    /// A number out of steps that get wider: which step, and how far into it. `more`: steps of the same width.
    fn step(v: u32, more: u32) -> (u32, u32, u32) {
        if v < 2 * more {
            return (v, 0, 0);
        }
        let wide = v.ilog2() - more.ilog2();
        (more * wide + (v >> wide), v & ((1 << wide) - 1), wide)
    }
}

/// Squeezes it: whatever has been there before is told as "so many bytes from so far back" (deflate, fixed alphabet).
fn zip(data: &[u8]) -> Vec<u8> {
    const FAR: usize = 32_768;
    const LONG: usize = 258;
    let mut b = Bits { out: vec![0x78, 0x5E], ..Bits::default() };
    b.put(0b011, 3);
    // Where three bytes like these were last seen, and before that.
    let (mut last, mut before) = (vec![usize::MAX; 1 << 15], vec![usize::MAX; data.len()]);
    let key = |i: usize| ((data[i] as u32 | (data[i + 1] as u32) << 8 | (data[i + 2] as u32) << 16).wrapping_mul(0x9E37_79B1) >> 17) as usize;
    let mut i = 0;
    while i < data.len() {
        let (mut long, mut far) = (0, 0);
        if i + 3 <= data.len() {
            let most = LONG.min(data.len() - i);
            let mut j = last[key(i)];
            for _ in 0..48 {
                if j == usize::MAX || i - j > FAR || long == most {
                    break;
                }
                let n = (0..most).take_while(|&k| data[j + k] == data[i + k]).count();
                if n > long {
                    (long, far) = (n, i - j);
                }
                j = before[j];
            }
        }
        let n = if long >= 3 {
            let (s, v, bits) = if long == LONG { (28, 0, 0) } else { Bits::step(long as u32 - 3, 4) };
            b.letter(257 + s);
            b.put(v, bits);
            let (s, v, bits) = Bits::step(far as u32 - 1, 2);
            b.put(s.reverse_bits() >> 27, 5);
            b.put(v, bits);
            long
        } else {
            b.letter(data[i] as u32);
            1
        };
        for i in i..(i + n).min(data.len().saturating_sub(2)) {
            let k = key(i);
            before[i] = std::mem::replace(&mut last[k], i);
        }
        i += n;
    }
    b.letter(256);
    b.put(0, 7);
    let (mut s, mut t) = (1u32, 0u32);
    for v in data {
        s = (s + *v as u32) % 65_521;
        t = (t + s) % 65_521;
    }
    b.out.extend((t << 16 | s).to_be_bytes());
    b.out
}

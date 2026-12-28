//! Fat round digits for the numbers in games, drawn with a thick round pen. The digits of the font are for reading.
use super::fit::Field;
use glam::Vec2;

/// Lines through these places (percent of a digit's height, y up), smooth all along; a corner is where one line ends and
/// the next begins. A line that ends where it began is a ring.
type Lines = &'static [&'static [(i8, i8)]];

const DIGITS: [Lines; 10] = [
    &[&[(35, 86), (52, 76), (57, 50), (52, 24), (35, 14), (18, 24), (13, 50), (18, 76), (35, 86)]],
    &[&[(15, 70), (32, 85)], &[(32, 85), (32, 14)]],
    &[&[(15, 68), (22, 81), (36, 86), (50, 79), (53, 65), (43, 47), (29, 30), (15, 14)], &[(15, 14), (56, 14)]],
    &[&[(16, 75), (25, 84), (37, 86), (49, 79), (50, 66), (42, 56), (31, 53)], &[(31, 53), (46, 50), (55, 39), (53, 25), (42, 16), (28, 14), (14, 23)]],
    &[&[(30, 86), (14, 42)], &[(14, 42), (72, 42)], &[(57, 70), (57, 14)]],
    &[&[(52, 86), (22, 86)], &[(22, 86), (18, 53)], &[(18, 53), (33, 58), (48, 53), (56, 38), (51, 23), (38, 14), (24, 15), (13, 24)]],
    &[&[(45, 86), (27, 70), (16, 50), (14, 34), (21, 19), (36, 14), (51, 20), (57, 34), (51, 48), (37, 54), (23, 48), (14, 34)]],
    &[&[(14, 86), (56, 86)], &[(56, 86), (42, 58), (33, 36), (28, 14)]],
    &[&[(35, 87), (49, 81), (54, 70), (48, 59), (35, 54), (22, 59), (16, 70), (21, 81), (35, 87)],
      &[(35, 54), (50, 48), (56, 34), (50, 20), (35, 14), (20, 20), (14, 34), (20, 48), (35, 54)]],
    &[&[(26, 14), (44, 30), (55, 50), (57, 66), (50, 81), (35, 86), (20, 80), (14, 66), (20, 52), (34, 46), (48, 52), (57, 66)]],
];

/// Half as thick as the lines are.
const PEN: f32 = 12.8;
/// How high a digit is, and how far it reaches below the line letters stand on (in sizes of a letter): a little higher
/// than capitals, as high as the Chinese letters beside it.
const HIGH: f32 = 0.84;
const LOW: f32 = 0.045;

/// A digit, and how wide it is. Everything else is written with the font.
pub fn draw(c: char) -> Option<(Field, f32)> {
    let lines = DIGITS[c.to_digit(10)? as usize];
    let k = HIGH * 0.01;
    let spot = |p: (i8, i8)| Vec2::new(p.0 as f32, p.1 as f32);
    let smooth: Vec<Vec<Vec2>> = lines
        .iter()
        .map(|l| {
            let n = l.len();
            let ring = l[0] == l[n - 1];
            let at = |i: isize| match i {
                -1 if ring => spot(l[n - 2]),
                i if i as usize == n && ring => spot(l[1]),
                i => spot(l[i.clamp(0, n as isize - 1) as usize]),
            };
            let mut out = vec![at(0)];
            for i in 0..n as isize - 1 {
                let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
                let steps = if n == 2 { 1 } else { 6 };
                out.extend((1..=steps).map(|s| {
                    // The curve that goes through all its points (Catmull-Rom).
                    let t = s as f32 / steps as f32;
                    b + ((c - a) + (a * 2.0 - b * 5.0 + c * 4.0 - d + (b * 3.0 - a - c * 3.0 + d) * t) * t) * (t * 0.5)
                }));
            }
            out.iter().map(|p| *p * k - Vec2::Y * LOW).collect()
        })
        .collect();
    let right = lines.iter().flat_map(|l| l.iter()).map(|p| p.0).max().unwrap_or(0) as f32;
    Some((Field::drawn(&smooth, PEN * k), (right + PEN + 7.0) * k))
}

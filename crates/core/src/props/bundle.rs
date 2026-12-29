//! Its trip to the pond: a bundle on a stick, a straw, a letter under a stone, reeds, the empty nest, a lamp, a plate,
//! a sign. `place` leads from a thing's own axes (y up, z towards us, origin on the ground in its middle unless said
//! otherwise) to the stage.
#[cfg(test)]
mod among;
pub(crate) mod clay;
mod cloth;
mod guest;
mod lamp;
mod letter;
mod nest;
mod post;
mod reeds;
mod sign;

use crate::rig::{Cam, Paint, Rig};
use crate::util::{lerp, smooth};
pub use clay::Shine;
pub use lamp::FLAME;
pub use post::Card;
pub use sign::{HALF as BOARD, MID as BOARD_MID, TOP as SIGN_TOP};
use glam::{Affine3A, Mat3, Quat, Vec3};

// Made when they are needed for the first time, then kept.
thread_local! {
    static BUNDLE: cloth::Bundle = cloth::Bundle::make();
    static STRAW: cloth::Foxtail = cloth::Foxtail::make();
    static LETTER: letter::Letter = letter::Letter::make();
    static REEDS: reeds::Reeds = reeds::Reeds::front();
    static BEHIND: [reeds::Reeds; 2] = [3, 4].map(reeds::Reeds::back);
    static NEST: nest::Nest = nest::Nest::make();
    static LAMP: lamp::Lamp = lamp::Lamp::make();
    static PLATE: lamp::Plate = lamp::Plate::make();
    static SIGN: sign::Sign = sign::Sign::make();
    static POST: post::Post = post::Post::make();
    static BIRD: guest::Ladybird = guest::Ladybird::make();
    static LEAF: clay::Lined = guest::leaf();
}

/// The outline of its webbed foot, toes up, counterclockwise around its middle; as wide and high as from -1 to 1.
pub(crate) const PRINT: [(f32, f32); 13] = [
    (0.10, -0.92), (0.30, -0.52), (0.62, -0.02), (0.92, 0.42), (0.78, 0.62), (0.40, 0.40), (0.16, 0.92),
    (-0.10, 0.94), (-0.38, 0.42), (-0.78, 0.62), (-0.92, 0.42), (-0.62, -0.02), (-0.18, -0.86),
];

/// Origin where the stick lies on the shoulder; the bundle hangs behind it (-z). About 0.8 long.
pub fn bundle(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    BUNDLE.with(|b| b.draw(rig, place, cam, &Shine::NONE));
}

/// A straw for its beak. Origin between the tips of the beak, lies across (x). About 0.7 long.
pub fn straw(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    STRAW.with(|s| s.draw(rig, place, cam));
}

/// A folded letter with a round stone on it, about 0.6 wide. `open` 0 to 1: the stone rolls aside, the letter lifts.
pub fn letter(rig: &mut Rig, place: &Affine3A, open: f32, cam: &Cam) {
    letter_by(rig, place, open, cam, &Shine::NONE);
}

/// Three clumps of reeds, dense enough to hide a duck: about 2 wide and 2.3 high. `up` 0 to 1: how far they have come out
/// of the ground. `sway`: they lean over (radians), their tips the most. `open` 0 to 1: parted in the middle; somebody goes
/// through, or looks out there. After `bend`: a plant that the duck stands on goes behind it.
pub fn stand(rig: &mut Rig, at: Vec3, up: f32, sway: f32, open: f32, cam: &Cam) {
    let duck = &reeds::Guest::duck(rig, at, cam);
    for (k, (x, z, size)) in [(-0.42f32, -0.34, 0.88), (0.40, -0.26, 0.94), (0.0, 0.0, 1.0)].into_iter().enumerate() {
        let up = up * 1.15 - 0.15 * size;
        if up <= 0.0 {
            continue;
        }
        // (Pressed flat they would still lie there as wide as they stand: the last bit of them gets narrow, too.)
        let shape = Vec3::new(size * lerp(0.55, 1.0, up.min(1.0)), size * up, size) * smooth(0.0, 0.12, up);
        let sway = sway * (1.1 - 0.2 * size);
        // Those behind lean away as a whole, stiff bulrushes and all; their feet stay on the ground.
        let (aside, open) = if k < 2 { (0.66 * x.signum() * open, 0.15 * open) } else { (0.0, 1.25 * open) };
        let lean = Mat3::from_cols(Vec3::X, Vec3::new(aside, 1.0 - 0.30 * aside * aside, 0.0), Vec3::Z);
        let place = Affine3A::from_mat3_translation(lean, at + Vec3::new(x + 0.12 * aside, 0.0, z)) * Affine3A::from_scale(shape);
        let mut put = |r: &reeds::Reeds| r.draw(rig, &place, sway, open, Some(duck), cam);
        if k < 2 { BEHIND.with(|b| put(&b[k])) } else { REEDS.with(put) }
    }
}

/// Its empty nest with a dent where it sat, about 1.5 wide.
pub fn nest(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    nest_by(rig, place, cam, &Shine::NONE);
}

/// A small lantern, about 0.7 high. `on` 0 to 1: how bright it burns.
pub fn lamp(rig: &mut Rig, place: &Affine3A, on: f32, cam: &Cam) {
    LAMP.with(|l| l.draw(rig, place, on, cam));
}

/// A small plate, about 0.7 wide, for something of props/food/ to lie on.
pub fn plate(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    plate_by(rig, place, cam, &Shine::NONE);
}

/// A small wooden sign on a post, about 0.9 high; its face (for words, see bubble.rs) is 0.8 by 0.35.
pub fn sign(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    sign_by(rig, place, cam, &Shine::NONE);
}

// The same, with the light of a lamp nearby falling on them.
pub fn letter_by(rig: &mut Rig, place: &Affine3A, open: f32, cam: &Cam, by: &Shine) {
    LETTER.with(|l| l.draw(rig, place, open, cam, by));
}
pub fn nest_by(rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    NEST.with(|n| n.draw(rig, place, cam, by));
}
pub fn plate_by(rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    PLATE.with(|p| p.draw(rig, place, cam, by));
}
pub fn sign_by(rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    SIGN.with(|s| s.draw(rig, place, cam, by));
}

/// A postcard, a note, an answer: about 0.33 by 0.24, upright, its front to us, origin in its middle.
pub fn card(which: Card, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    POST.with(|p| p.card(which, rig, place, cam, by));
}
/// A drop of red sealing wax with its foot pressed into it, 0.15 wide, upright, its front to us: mail that nobody read.
pub fn seal(rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    POST.with(|p| p.seal(rig, place, cam, by));
}
/// A letter folded to a boat: 0.6 long, sails along +x, the water at its origin.
pub fn boat(rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    POST.with(|p| p.boat(rig, place, cam, by));
}
/// A letter folded to a plane: 0.55 long, flies along +x.
pub fn plane(rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    POST.with(|p| p.plane(rig, place, cam, by));
}
/// About 0.13 long; sits on its origin and looks along +x.
pub fn ladybird(rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    BIRD.with(|b| b.draw(rig, place, cam, by));
}
/// A dry leaf of a reed, for the wind; 0.34 long, along x.
pub fn leaf(rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
    LEAF.with(|m| by.lined(rig, m, place, Paint::SOFT, cam));
}

/// For the turntable: a name; how high it hangs alone; where it is among all of them; how it is drawn after `t` seconds.
type Piece = (&'static str, f32, (f32, f32), fn(&mut Rig, &Affine3A, &Cam, f32));
const PIECES: [Piece; 7] = [
    ("nest", 0.0, (0.0, 0.0), |r, at, c, _| nest(r, at, c)),
    ("sign", 0.0, (-1.2, 0.0), |r, at, c, _| sign(r, at, c)),
    ("lamp", 0.0, (1.1, 0.0), |r, at, c, t| lamp(r, at, (t * 0.5).clamp(0.0, 1.0), c)),
    ("plate", 0.2, (1.0, -0.65), |r, at, c, _| plate(r, at, c)),
    ("letter", 0.2, (0.0, -0.65), |r, at, c, t| letter(r, at, (t * 0.5 - 1.5).clamp(0.0, 1.0), c)),
    ("straw", 0.5, (-1.0, -0.5), |r, at, c, _| straw(r, at, c)),
    ("bundle", 0.8, (-0.1, 1.1), |r, at, c, _| bundle(r, at, c)),
];
const MAIL: [Piece; 8] = [
    ("postcard", 0.0, (-0.42, 0.95), |r, at, c, _| card(Card::Postcard, r, at, c, &Shine::NONE)),
    ("aunt", 0.0, (0.0, 0.95), |r, at, c, _| card(Card::Aunt, r, at, c, &Shine::NONE)),
    ("reply", 0.0, (0.42, 0.95), |r, at, c, _| card(Card::Reply, r, at, c, &Shine::NONE)),
    ("seal", 0.0, (-0.55, 0.55), |r, at, c, _| seal(r, at, c, &Shine::NONE)),
    ("boat", 0.0, (-0.25, 0.05), |r, at, c, _| boat(r, at, c, &Shine::NONE)),
    ("plane", 0.0, (0.45, 0.15), |r, at, c, _| plane(r, at, c, &Shine::NONE)),
    ("ladybird", 0.0, (-0.2, 0.55), |r, at, c, _| ladybird(r, at, c, &Shine::NONE)),
    ("leaf", 0.0, (0.3, 0.55), |r, at, c, _| leaf(r, at, c, &Shine::NONE)),
];

/// Puts it on the turntable of acts/show.rs: called for every frame, with the seconds since it began.
/// `with`: one of them by its name, "reeds", or "post" for all the mail; nothing: all the others side by side.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let one = PIECES.iter().chain(&MAIL).find(|p| p.0 == with);
    let (mail, stands) = (with == "post", with == "reeds");
    Box::new(move |rig, cam, t| {
        // Seen as things on the ground are seen when it is away: a little from above.
        let turn = Quat::from_rotation_x(0.30) * Quat::from_rotation_y(t * 1.05);
        let mut put = |p: &Piece, at: (f32, f32)| p.3(rig, &Affine3A::from_rotation_translation(turn, Vec3::new(at.0, at.1, 0.0)), cam, t);
        match one {
            Some(p) => put(p, (0.0, p.1)),
            // They have no back.
            _ if stands => stand(rig, Vec3::ZERO, (t * 2.0).min(1.0), (t * 1.7).sin() * 0.22, (t * 0.4 - 1.4).clamp(0.0, 1.0), cam),
            _ => (if mail { &MAIL[..] } else { &PIECES }).iter().for_each(|p| put(p, p.2)),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use clay::tests::triangles;

    #[test]
    fn each_is_small() {
        let (at, by) = (&Affine3A::IDENTITY, &Shine::NONE);
        // (With their lines: of each about as many triangles again, but they cost less, nearly all of them lie hidden.)
        let few = |what: &str, most: usize, draw: &dyn Fn(&mut Rig, &Cam)| {
            let n = triangles(draw);
            println!("{what}: {n} triangles");
            assert!((4..=most).contains(&n), "{what}: {n} triangles");
        };
        few("bundle", 4700, &|r, c| bundle(r, at, c));
        few("straw", 900, &|r, c| straw(r, at, c));
        few("letter", 3300, &|r, c| letter(r, at, 1.0, c));
        // They are painted anew for every picture, all three clumps. Many short rows: they are cheaper than a few long ones
        // (see reeds.rs).
        few("reeds", 6600, &|r, c| stand(r, Vec3::ZERO, 1.0, 0.2, 0.5, c));
        few("nest", 6500, &|r, c| nest(r, at, c));
        few("lamp", 4600, &|r, c| lamp(r, at, 1.0, c));
        few("plate", 2400, &|r, c| plate(r, at, c));
        few("sign", 2200, &|r, c| sign(r, at, c));
        for which in [Card::Postcard, Card::Aunt, Card::Reply] {
            few("card", 500, &|r, c| card(which, r, at, c, by));
        }
        few("seal", 800, &|r, c| seal(r, at, c, by));
        few("boat", 600, &|r, c| boat(r, at, c, by));
        few("plane", 400, &|r, c| plane(r, at, c, by));
        few("ladybird", 900, &|r, c| ladybird(r, at, c, by));
        few("leaf", 500, &|r, c| leaf(r, at, c, by));
    }
}

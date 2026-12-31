//! Things 16 to 23 (grow/later.rs): what comes when it is grown, and what it makes itself.
use super::nest::Stir;
use super::souvenir;
use crate::rig::{Cam, Rig};
use glam::{Affine3A, Vec3};

/// Thing 16 + k on its foot at `place`, within 0.34 each way. (For now something from the pond stands there.)
pub fn draw(k: usize, rig: &mut Rig, place: &Affine3A, _s: &Stir, cam: &Cam) {
    souvenir::draw(k, rig, &(*place * Affine3A::from_translation(Vec3::Y * 0.15)), cam);
}

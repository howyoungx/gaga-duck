//! Things it lives with: food, bed, rope, egg, bundle, souvenirs, toys, sign; and the two chicks. Each file makes its meshes once and
//! knows how to put them on the stage; the acts say when and where.
pub mod bed;
pub mod bundle;
pub mod calendar;
pub mod chick;
pub mod egg;
#[cfg(test)]
mod family;
pub mod food;
pub mod headband;
pub(crate) mod line;
pub mod rope;
pub mod sign;
pub mod souvenir;
pub mod toys;

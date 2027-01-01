//! Things it lives with: food, bed, rope, egg, bundle, souvenirs, toys, sign; and the two chicks. Each file makes its meshes once and
//! knows how to put them on the stage; the acts say when and where.
pub mod bar;
pub mod bed;
pub mod board;
pub mod bundle;
pub mod calendar;
pub mod chick;
pub mod chute;
pub mod crate_box;
pub mod crayon;
pub mod cuckoo;
#[cfg(not(target_arch = "wasm32"))]
pub mod cup;
pub mod desk;
pub mod dress;
pub mod egg;
#[cfg(test)]
mod family;
pub mod foam;
pub mod food;
pub mod gifts;
pub mod headband;
pub mod later;
pub mod lift;
pub(crate) mod line;
pub mod nest;
pub mod parcel;
pub mod plate;
pub mod popup;
pub mod rope;
pub mod sign;
pub mod ski;
pub mod souvenir;
pub mod suds;
pub mod toys;
pub mod tub;

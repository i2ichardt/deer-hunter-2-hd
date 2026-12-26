//! The game logic of Deer Hunter II, rebuilt from the original program's own code.
//!
//! Numbers like 0x419c60 are the addresses of the original functions. Where the original does
//! something odd it is kept, and the comment says so. docs/ANIMALS.md is the overview, and says
//! what has been checked and what is a guess.
//!
//! Animals and bullets are placed in units of an eighth of a map unit: a map is 8192 wide.

pub mod calls;
pub mod deer;
pub mod gait;
pub mod pictures;
pub mod range;
mod rut;
pub mod shooting;
pub mod spawn;
pub mod trace;
pub mod vector;
pub mod weather;
pub mod wild;
pub mod wind;
pub mod world;

pub use dh2_formats::forest::Rand;

/// The original's random fractions, 0 to 1 (0x4a0d50 holds this rounded 1/32767).
pub fn fraction(rand: &mut Rand) -> f64 {
    rand.roll() as f64 * 3.051850947599719e-05
}

/// `rand() % n`.
pub fn below(rand: &mut Rand, n: u32) -> i32 {
    (rand.roll() % n) as i32
}

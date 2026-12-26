//! Readers for the data files of Deer Hunter II (Sunstorm Interactive, 1998).
//!
//! The layouts come from the original program's own loaders; docs/FORMATS.md describes them.
//! Everything is little-endian. Every reader takes the whole file and refuses one that
//! doesn't end where its contents do, so a misread can't go unnoticed.

pub mod animal;
pub mod catalog;
pub mod export;
pub mod forest;
pub mod map;
pub mod model;
pub mod pack;
pub mod read;
pub mod saves;
pub mod texture;
pub mod trails;
pub mod write;

pub use read::{Error, Result};

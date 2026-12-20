#![doc = include_str!("../README.md")]
#![no_std]

extern crate alloc;

pub mod biome;
pub mod state;
pub mod storage;
pub mod version;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    pub use crate::{
        biome::{Biome, BiomeType},
        state::GlobalBiomeId,
        version::BiomeVersion,
    };
}

#![doc = include_str!("../README.md")]
#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod entity;
pub mod id;
pub mod storage;
pub mod types;
pub mod version;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    pub use crate::{
        entity::{EntityAabb, EntityBundle, EntityType},
        id::{EntityId, EntityUuid},
        version::EntityVersion,
    };
}

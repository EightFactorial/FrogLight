#![doc = include_str!("../README.md")]
#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

mod generated;
pub use generated::{common::*, *};

mod types;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    #[cfg(feature = "v26_1")]
    pub use crate::v26_1::{self, V26_1};
    #[cfg(feature = "v26_2")]
    pub use crate::v26_2::{self, V26_2};
    pub use crate::{
        biome::biome,
        block::{attribute as block_attribute, block, shape as block_shape},
        entity::{component as entity_component, datatype as entity_datatype, entity},
        item::{component as item_component, item},
        types::*,
    };
}

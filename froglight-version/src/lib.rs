#![doc = include_str!("../README.md")]
#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

mod generated;
pub use generated::{common::*, *};

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    pub use crate::generated::common::{
        biome::biome,
        block::{attribute as block_attribute, block, shape as block_shape},
    };
    #[cfg(feature = "v26_1")]
    pub use crate::generated::v26_1::{self, V26_1};
    #[cfg(feature = "v26_2")]
    pub use crate::generated::v26_2::{self, V26_2};
}

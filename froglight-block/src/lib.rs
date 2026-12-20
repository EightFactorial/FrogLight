#![doc = include_str!("../README.md")]
#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod block;
pub mod state;
pub mod storage;
pub mod version;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    pub use crate::{
        block::{Block, BlockAttributes, BlockType},
        state::{GlobalBlockId, GlobalStateId, RelativeStateId},
        version::BlockVersion,
    };
}

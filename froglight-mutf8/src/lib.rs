#![doc = include_str!("../README.md")]
#![cfg_attr(feature = "nightly", feature(portable_simd))]
#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[doc(hidden)]
pub mod operations;
pub mod types;

mod macros;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    pub use crate::{mutf8, types::*};
}

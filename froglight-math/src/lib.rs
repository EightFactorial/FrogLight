#![doc = include_str!("../README.md")]
#![allow(unused_features, reason = "Depends on enabled features")]
#![expect(clippy::disallowed_types, reason = "Does not depend on `froglight-common`")]
#![cfg_attr(feature = "nightly", feature(core_float_math, portable_simd))]
#![no_std]

#[cfg(feature = "std")]
extern crate std;

pub mod functions;
pub mod table;
pub mod types;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    pub use crate::{functions::*, table::*, types::*};
}

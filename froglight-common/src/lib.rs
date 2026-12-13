#![doc = include_str!("../README.md")]
#![cfg_attr(feature = "nightly", allow(unused_features, reason = "Depends on enabled features"))]
#![cfg_attr(feature = "nightly", feature(core_float_math))]
#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod identifier;
pub mod impossible;
pub mod lpdvec3;
pub mod version;

mod macros;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    #[cfg(feature = "alloc")]
    pub use crate::identifier::Identifier;
    pub use crate::{ident, identifier::Ident, version::*};
}

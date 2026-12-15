#![doc = include_str!("../README.md")]
#![cfg_attr(feature = "nightly", feature(portable_simd))]
#![cfg_attr(feature = "nightly", feature(const_array, const_trait_impl))]
#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

/// A wrapper macro for [`tracing::trace!`].
#[expect(unused_macros, reason = "WIP")]
macro_rules! trace {
    ($($arg:tt)*) => {
        #[cfg(feature = "tracing")]
        tracing::trace!($($arg)*);
    };
}
/// A wrapper macro for [`tracing::trace!`].
macro_rules! trace_ext {
    ($($arg:tt)*) => {
        #[cfg(feature = "tracing_ext")]
        tracing::trace!($($arg)*);
    };
}

// -------------------------------------------------------------------------------------------------

pub mod ser;
#[cfg(feature = "alloc")]
pub use ser::to_vec;
pub use ser::to_writer;

pub mod de;
pub use de::{from_reader, from_reader_owned, from_slice, from_slice_owned};

pub mod varint;

#![doc = include_str!("../README.md")]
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
pub use ser::{to_vec, to_writer};

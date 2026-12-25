#![doc = include_str!("../README.md")]
#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

/// A wrapper macro for [`tracing::trace!`].
macro_rules! trace_ext {
    ($($arg:tt)*) => {
        #[cfg(feature = "tracing_ext")]
        tracing::trace!($($arg)*);
    };
}

// -------------------------------------------------------------------------------------------------

pub mod ser;
pub use ser::{to_string, to_vec, to_writer};

pub mod de;
pub use de::{from_reader, from_slice, from_str};

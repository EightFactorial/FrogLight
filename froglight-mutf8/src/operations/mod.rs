#![allow(clippy::inline_always, reason = "Performance")]
#![allow(clippy::many_single_char_names, reason = "Readability")]

#[doc(hidden)]
mod contains;
pub use contains::*;

#[cfg(feature = "alloc")]
mod reencode;
#[cfg(feature = "alloc")]
pub use reencode::*;

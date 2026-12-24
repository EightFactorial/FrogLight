#![doc = include_str!("../README.md")]
#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod text;
pub mod yansi;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    pub use crate::{
        text::{Text, TextColor, TextContent, TextStyle},
        yansi::{Color, Paint, Painted, Style},
    };
}

#![doc = include_str!("../README.md")]
#![cfg_attr(feature = "nightly", allow(unused_features, reason = "Depends on enabled features"))]
#![cfg_attr(feature = "nightly", feature(duration_millis_float))]
#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod bevy;
pub mod counter;
#[cfg(feature = "bevy_diagnostic")]
pub mod diagnostic;
pub mod disable;
pub mod event;
pub mod schedule;
pub mod timer;

pub mod prelude {
    //! Re-exports of common types, traits, and macros.

    pub use crate::{
        counter::TickCounter,
        disable::TickDisabled,
        event::Ticked,
        schedule::TickSchedule::{self, PostTick, PreTick, Tick, TickFirst, TickLast},
        timer::TickTimer,
    };
}

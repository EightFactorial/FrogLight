//! TODO
#![expect(clippy::result_unit_err, reason = "WIP")]

pub mod str;
use fearless_simd::Level;
pub use str::MStr;

cfg_select! {
    feature = "alloc" => {
        pub mod string;
        pub use string::MString;
    }
    _ => {}
}

/// Get the current [`Level`] for SIMD operations.
///
/// Falls back to [`Level::baseline`] without the `std` feature.
fn level() -> Level {
    cfg_select! {
        feature = "std" => Level::new(),
        _ => Level::baseline(),
    }
}

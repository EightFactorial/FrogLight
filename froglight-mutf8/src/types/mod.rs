//! TODO
#![expect(clippy::result_unit_err, reason = "WIP")]

use fearless_simd::Level;

mod str;
pub use str::MStr;

#[cfg(feature = "alloc")]
mod string;
#[cfg(feature = "alloc")]
pub use string::MString;

/// Get the current [`Level`] for SIMD operations.
///
/// Falls back to [`Level::baseline`] without the `std` feature.
fn level() -> Level {
    cfg_select! {
        feature = "std" => Level::new(),
        _ => Level::baseline(),
    }
}

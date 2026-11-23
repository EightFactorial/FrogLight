//! Common mathematical functions.

mod gcd;
pub use gcd::*;

mod lerp;
pub use lerp::*;

mod map;
pub use map::*;

mod rad;
pub use rad::*;

mod smoothstep;
pub use smoothstep::*;

/// Returns the fractional part of a floating point number.
#[inline]
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
pub const fn fract(x: f64) -> f64 {
    let int = x as i64 as f64;
    let floor = if x < int { int - 1.0 } else { int };
    x - floor
}

// -------------------------------------------------------------------------------------------------

/// Returns the base 2 logarithm of the number, rounded up.
///
/// Similar to [`u32::ilog2`], but rounds up instead of down.
#[inline]
#[must_use]
pub const fn ilog2_ceil(x: u32) -> u32 { x.saturating_sub(1).bit_width() }

// -------------------------------------------------------------------------------------------------

/// Returns the sign of a floating point number or zero.
///
/// Similar to [`f32::signum`], but returns `0.0` for `0.0`.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// assert_eq!(signumf(-1.0), -1.0);
/// assert_eq!(signumf(0.0), 0.0);
/// assert_eq!(signumf(1.0), 1.0);
/// ```
#[inline]
#[must_use]
pub const fn signumf(x: f32) -> f32 { if x == 0.0 { 0.0 } else { x.signum() } }

/// Returns the sign of a floating point number or zero.
///
/// Similar to [`f64::signum`], but returns `0.0` for `0.0`.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// assert_eq!(signum(-1.0), -1.0);
/// assert_eq!(signum(0.0), 0.0);
/// assert_eq!(signum(1.0), 1.0);
/// ```
#[inline]
#[must_use]
pub const fn signum(x: f64) -> f64 { if x == 0.0 { 0.0 } else { x.signum() } }

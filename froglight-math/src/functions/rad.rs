//! Conversions between degrees and radians.
#![expect(clippy::excessive_precision, reason = "Ignored")]

/// Convert degrees to radians.
///
/// Matches Java's standard library.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// assert_eq!(0f64.to_radians(), to_rad(0.));
/// assert_eq!(1f64.to_radians(), to_rad(1.));
/// assert_eq!(2f64.to_radians(), to_rad(2.));
/// // ...
/// assert_eq!(359f64.to_radians(), to_rad(359.));
/// assert_eq!(360f64.to_radians(), to_rad(360.));
/// assert_eq!(361f64.to_radians(), to_rad(361.));
/// ```
#[inline]
#[must_use]
pub const fn to_rad(deg: f64) -> f64 { deg * 0.017_453_292_519_943_295_f64 }

/// Convert degrees to radians.
///
/// Matches Java's standard library.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// assert_eq!(0f32.to_radians(), to_radf(0.));
/// assert_eq!(1f32.to_radians(), to_radf(1.));
/// assert_eq!(2f32.to_radians(), to_radf(2.));
/// // ...
/// assert_eq!(359f32.to_radians(), to_radf(359.));
/// assert_eq!(360f32.to_radians(), to_radf(360.));
/// assert_eq!(361f32.to_radians(), to_radf(361.));
/// ```
#[inline]
#[must_use]
pub const fn to_radf(deg: f32) -> f32 { deg * 0.017_453_292_519_943_295_f32 }

// -------------------------------------------------------------------------------------------------

/// Convert radians to degrees.
///
/// Matches Java's standard library.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// assert_eq!(0f64.to_degrees(), to_deg(0.));
/// assert_eq!(1f64.to_degrees(), to_deg(1.));
/// assert_eq!(2f64.to_degrees(), to_deg(2.));
/// // ...
/// assert_eq!(359f64.to_degrees(), to_deg(359.));
/// assert_eq!(360f64.to_degrees(), to_deg(360.));
/// assert_eq!(361f64.to_degrees(), to_deg(361.));
/// ```
#[inline]
#[must_use]
pub const fn to_deg(rad: f64) -> f64 { rad * 57.295_779_513_082_32_f64 }

/// Convert radians to degrees.
///
/// Matches Java's standard library.
/// # Examples
/// ```rust
/// use froglight_math::prelude::*;
///
/// assert_eq!(0f32.to_degrees(), to_degf(0.));
/// assert_eq!(1f32.to_degrees(), to_degf(1.));
/// assert_eq!(2f32.to_degrees(), to_degf(2.));
/// // ...
/// assert_eq!(359f32.to_degrees(), to_degf(359.));
/// assert_eq!(360f32.to_degrees(), to_degf(360.));
/// assert_eq!(361f32.to_degrees(), to_degf(361.));
/// ```
#[inline]
#[must_use]
pub const fn to_degf(rad: f32) -> f32 { rad * 57.295_779_513_082_32_f32 }

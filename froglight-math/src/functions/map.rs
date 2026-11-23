use core::range::Range;

use glam::{DVec2, Vec2};

use crate::prelude::*;

/// Map a value from one range to another.
///
/// # Examples
///
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let from = Range { start: 0.0, end: 10.0 };
/// let to = Range { start: 0.0, end: 100.0 };
///
/// assert_eq!(mapf_range(-1.0, from, to), -10.0);
/// assert_eq!(mapf_range(-0.5, from, to), -5.0);
/// assert_eq!(mapf_range(0.0, from, to), 0.0);
/// assert_eq!(mapf_range(0.5, from, to), 5.0);
/// assert_eq!(mapf_range(1.0, from, to), 10.0);
/// assert_eq!(mapf_range(1.5, from, to), 15.000001);
/// assert_eq!(mapf_range(2.0, from, to), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn mapf_range(val: f32, from: Range<f32>, to: Range<f32>) -> f32 {
    lerpf_range(lerpf_range_inv(val, from), to)
}

/// Map a value from one range to another,
/// clamping the result to the target range.
///
/// # Examples
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let from = Range { start: 0.0, end: 10.0 };
/// let to = Range { start: 0.0, end: 100.0 };
///
/// assert_eq!(mapf_range_clamped(-1.0, from, to), 0.0);
/// assert_eq!(mapf_range_clamped(-0.5, from, to), 0.0);
/// assert_eq!(mapf_range_clamped(0.0, from, to), 0.0);
/// assert_eq!(mapf_range_clamped(0.5, from, to), 5.0);
/// assert_eq!(mapf_range_clamped(1.0, from, to), 10.0);
/// assert_eq!(mapf_range_clamped(1.5, from, to), 15.000001);
/// assert_eq!(mapf_range_clamped(2.0, from, to), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn mapf_range_clamped(val: f32, from: Range<f32>, to: Range<f32>) -> f32 {
    lerpf_range_clamp(lerpf_range_inv(val, from), to)
}

/// Map a value from one range to another.
///
/// # Examples
///
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let from = Range { start: 0.0, end: 10.0 };
/// let to = Range { start: 0.0, end: 100.0 };
///
/// assert_eq!(map_range(-1.0, from, to), -10.0);
/// assert_eq!(map_range(-0.5, from, to), -5.0);
/// assert_eq!(map_range(0.0, from, to), 0.0);
/// assert_eq!(map_range(0.5, from, to), 5.0);
/// assert_eq!(map_range(1.0, from, to), 10.0);
/// assert_eq!(map_range(1.5, from, to), 15.0);
/// assert_eq!(map_range(2.0, from, to), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn map_range(val: f64, from: Range<f64>, to: Range<f64>) -> f64 {
    lerp_range(lerp_range_inv(val, from), to)
}

/// Map a value from one range to another,
/// clamping the result to the target range.
///
/// # Examples
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let from = Range { start: 0.0, end: 10.0 };
/// let to = Range { start: 0.0, end: 100.0 };
///
/// assert_eq!(map_range_clamped(-1.0, from, to), 0.0);
/// assert_eq!(map_range_clamped(-0.5, from, to), 0.0);
/// assert_eq!(map_range_clamped(0.0, from, to), 0.0);
/// assert_eq!(map_range_clamped(0.5, from, to), 5.0);
/// assert_eq!(map_range_clamped(1.0, from, to), 10.0);
/// assert_eq!(map_range_clamped(1.5, from, to), 15.0);
/// assert_eq!(map_range_clamped(2.0, from, to), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn map_range_clamped(val: f64, from: Range<f64>, to: Range<f64>) -> f64 {
    lerp_range_clamp(lerp_range_inv(val, from), to)
}

// -------------------------------------------------------------------------------------------------

/// Map a value from one range to another.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::Vec2;
///
/// let from = Vec2::new(0.0, 10.0);
/// let to = Vec2::new(0.0, 100.0);
///
/// assert_eq!(mapf_vec2(-1.0, from, to), -10.0);
/// assert_eq!(mapf_vec2(-0.5, from, to), -5.0);
/// assert_eq!(mapf_vec2(0.0, from, to), 0.0);
/// assert_eq!(mapf_vec2(0.5, from, to), 5.0);
/// assert_eq!(mapf_vec2(1.0, from, to), 10.0);
/// assert_eq!(mapf_vec2(1.5, from, to), 15.000001);
/// assert_eq!(mapf_vec2(2.0, from, to), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn mapf_vec2(val: f32, from: Vec2, to: Vec2) -> f32 {
    lerpf_vec2(lerpf_vec2_inv(val, from), to)
}

/// Map a value from one range to another,
/// clamping the result to the target range.
///
/// # Examples
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::Vec2;
///
/// let from = Vec2::new(0.0, 10.0);
/// let to = Vec2::new(0.0, 100.0);
///
/// assert_eq!(mapf_vec2_clamped(-1.0, from, to), 0.0);
/// assert_eq!(mapf_vec2_clamped(-0.5, from, to), 0.0);
/// assert_eq!(mapf_vec2_clamped(0.0, from, to), 0.0);
/// assert_eq!(mapf_vec2_clamped(0.5, from, to), 5.0);
/// assert_eq!(mapf_vec2_clamped(1.0, from, to), 10.0);
/// assert_eq!(mapf_vec2_clamped(1.5, from, to), 15.000001);
/// assert_eq!(mapf_vec2_clamped(2.0, from, to), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn mapf_vec2_clamped(val: f32, from: Vec2, to: Vec2) -> f32 {
    lerpf_vec2_clamp(lerpf_vec2_inv(val, from), to)
}

/// Map a value from one range to another.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::DVec2;
///
/// let from = DVec2::new(0.0, 10.0);
/// let to = DVec2::new(0.0, 100.0);
///
/// assert_eq!(map_vec2(-1.0, from, to), -10.0);
/// assert_eq!(map_vec2(-0.5, from, to), -5.0);
/// assert_eq!(map_vec2(0.0, from, to), 0.0);
/// assert_eq!(map_vec2(0.5, from, to), 5.0);
/// assert_eq!(map_vec2(1.0, from, to), 10.0);
/// assert_eq!(map_vec2(1.5, from, to), 15.0);
/// assert_eq!(map_vec2(2.0, from, to), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn map_vec2(val: f64, from: DVec2, to: DVec2) -> f64 {
    lerp_vec2(lerp_vec2_inv(val, from), to)
}

/// Map a value from one range to another,
/// clamping the result to the target range.
///
/// # Examples
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::DVec2;
///
/// let from = DVec2::new(0.0, 10.0);
/// let to = DVec2::new(0.0, 100.0);
///
/// assert_eq!(map_vec2_clamped(-1.0, from, to), 0.0);
/// assert_eq!(map_vec2_clamped(-0.5, from, to), 0.0);
/// assert_eq!(map_vec2_clamped(0.0, from, to), 0.0);
/// assert_eq!(map_vec2_clamped(0.5, from, to), 5.0);
/// assert_eq!(map_vec2_clamped(1.0, from, to), 10.0);
/// assert_eq!(map_vec2_clamped(1.5, from, to), 15.0);
/// assert_eq!(map_vec2_clamped(2.0, from, to), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn map_vec2_clamped(val: f64, from: DVec2, to: DVec2) -> f64 {
    lerp_vec2_clamp(lerp_vec2_inv(val, from), to)
}

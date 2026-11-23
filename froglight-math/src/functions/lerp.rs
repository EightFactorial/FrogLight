use core::range::Range;

use glam::{DMat2, DVec2, DVec3, Vec2};

macro_rules! implement {
    (
        $(
            $(#[$meta:meta])*
            pub const fn [$name_f32:ident | $name_f64:ident] ($( $args:ident ),*) $body:block
        )+
    ) => {
        $(
            $(#[$meta])*
            pub const fn $name_f32( $( $args: f32 ),* ) -> f32 $body
            $(#[$meta])*
            pub const fn $name_f64( $( $args: f64 ),* ) -> f64 $body
        )+
    };
}

implement! {
    /// Linearly interpolate between two values.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_math::prelude::*;
    ///
    /// assert_eq!(lerpf(-1.0, 0.0, 10.0), -10.0);
    /// assert_eq!(lerpf(-0.5, 0.0, 10.0), -5.0);
    /// assert_eq!(lerpf(0.0, 0.0, 10.0), 0.0);
    /// assert_eq!(lerpf(0.5, 0.0, 10.0), 5.0);
    /// assert_eq!(lerpf(1.0, 0.0, 10.0), 10.0);
    /// assert_eq!(lerpf(1.5, 0.0, 10.0), 15.0);
    /// assert_eq!(lerpf(2.0, 0.0, 10.0), 20.0);
    ///
    /// assert_eq!(lerp(-1.0, 0.0, 10.0), -10.0);
    /// assert_eq!(lerp(-0.5, 0.0, 10.0), -5.0);
    /// assert_eq!(lerp(0.0, 0.0, 10.0), 0.0);
    /// assert_eq!(lerp(0.5, 0.0, 10.0), 5.0);
    /// assert_eq!(lerp(1.0, 0.0, 10.0), 10.0);
    /// assert_eq!(lerp(1.5, 0.0, 10.0), 15.0);
    /// assert_eq!(lerp(2.0, 0.0, 10.0), 20.0);
    /// ```
    #[inline]
    #[must_use]
    pub const fn [lerpf | lerp](val, start, end) {
        start + (val * (end - start))
    }

    /// Returns the interpolation factor that would produce a given value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_math::prelude::*;
    ///
    /// assert_eq!(lerpf_inv(-10.0, 0.0, 10.0), -1.0);
    /// assert_eq!(lerpf_inv(-5.0, 0.0, 10.0), -0.5);
    /// assert_eq!(lerpf_inv(0.0, 0.0, 10.0), 0.0);
    /// assert_eq!(lerpf_inv(5.0, 0.0, 10.0), 0.5);
    /// assert_eq!(lerpf_inv(10.0, 0.0, 10.0), 1.0);
    /// assert_eq!(lerpf_inv(15.0, 0.0, 10.0), 1.5);
    /// assert_eq!(lerpf_inv(20.0, 0.0, 10.0), 2.0);
    ///
    /// assert_eq!(lerp_inv(-10.0, 0.0, 10.0), -1.0);
    /// assert_eq!(lerp_inv(-5.0, 0.0, 10.0), -0.5);
    /// assert_eq!(lerp_inv(0.0, 0.0, 10.0), 0.0);
    /// assert_eq!(lerp_inv(5.0, 0.0, 10.0), 0.5);
    /// assert_eq!(lerp_inv(10.0, 0.0, 10.0), 1.0);
    /// assert_eq!(lerp_inv(15.0, 0.0, 10.0), 1.5);
    /// assert_eq!(lerp_inv(20.0, 0.0, 10.0), 2.0);
    /// ```
    #[inline]
    #[must_use]
    pub const fn [lerpf_inv | lerp_inv](val, start, end) {
        (val - start) / (end - start)
    }
}

/// Linearly interpolate between two values,
/// clamping the interpolation factor to the range [0, 1].
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// assert_eq!(lerpf_clamp(-1.0, 0.0, 10.0), 0.0);
/// assert_eq!(lerpf_clamp(-0.5, 0.0, 10.0), 0.0);
/// assert_eq!(lerpf_clamp(0.0, 0.0, 10.0), 0.0);
/// assert_eq!(lerpf_clamp(0.5, 0.0, 10.0), 5.0);
/// assert_eq!(lerpf_clamp(1.0, 0.0, 10.0), 10.0);
/// assert_eq!(lerpf_clamp(1.5, 0.0, 10.0), 10.0);
/// assert_eq!(lerpf_clamp(2.0, 0.0, 10.0), 10.0);
///
/// assert_eq!(lerp_clamp(-1.0, 0.0, 10.0), 0.0);
/// assert_eq!(lerp_clamp(-0.5, 0.0, 10.0), 0.0);
/// assert_eq!(lerp_clamp(0.0, 0.0, 10.0), 0.0);
/// assert_eq!(lerp_clamp(0.5, 0.0, 10.0), 5.0);
/// assert_eq!(lerp_clamp(1.0, 0.0, 10.0), 10.0);
/// assert_eq!(lerp_clamp(1.5, 0.0, 10.0), 10.0);
/// assert_eq!(lerp_clamp(2.0, 0.0, 10.0), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerpf_clamp(val: f32, start: f32, end: f32) -> f32 {
    if val < 0.0 {
        start
    } else if val > 1.0 {
        end
    } else {
        lerpf(val, start, end)
    }
}

/// Linearly interpolate between two values,
/// clamping the interpolation factor to the range [0, 1].
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// assert_eq!(lerpf_clamp(-1.0, 0.0, 10.0), 0.0);
/// assert_eq!(lerpf_clamp(-0.5, 0.0, 10.0), 0.0);
/// assert_eq!(lerpf_clamp(0.0, 0.0, 10.0), 0.0);
/// assert_eq!(lerpf_clamp(0.5, 0.0, 10.0), 5.0);
/// assert_eq!(lerpf_clamp(1.0, 0.0, 10.0), 10.0);
/// assert_eq!(lerpf_clamp(1.5, 0.0, 10.0), 10.0);
/// assert_eq!(lerpf_clamp(2.0, 0.0, 10.0), 10.0);
///
/// assert_eq!(lerp_clamp(-1.0, 0.0, 10.0), 0.0);
/// assert_eq!(lerp_clamp(-0.5, 0.0, 10.0), 0.0);
/// assert_eq!(lerp_clamp(0.0, 0.0, 10.0), 0.0);
/// assert_eq!(lerp_clamp(0.5, 0.0, 10.0), 5.0);
/// assert_eq!(lerp_clamp(1.0, 0.0, 10.0), 10.0);
/// assert_eq!(lerp_clamp(1.5, 0.0, 10.0), 10.0);
/// assert_eq!(lerp_clamp(2.0, 0.0, 10.0), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_clamp(val: f64, start: f64, end: f64) -> f64 {
    if val < 0.0 {
        start
    } else if val > 1.0 {
        end
    } else {
        lerp(val, start, end)
    }
}

// -------------------------------------------------------------------------------------------------

/// Linearly interpolate between two values within a range.
///
/// This is equivalent to `lerp(val, range.start, range.end)`.
///
/// # Examples
///
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let range = Range { start: 0.0, end: 10.0 };
///
/// assert_eq!(lerpf_range(-1.0, range), -10.0);
/// assert_eq!(lerpf_range(-0.5, range), -5.0);
/// assert_eq!(lerpf_range(0.0, range), 0.0);
/// assert_eq!(lerpf_range(0.5, range), 5.0);
/// assert_eq!(lerpf_range(1.0, range), 10.0);
/// assert_eq!(lerpf_range(1.5, range), 15.0);
/// assert_eq!(lerpf_range(2.0, range), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn lerpf_range(val: f32, range: Range<f32>) -> f32 { lerpf(val, range.start, range.end) }

/// Linearly interpolate between two values,
/// clamping the interpolation factor to the range [0, 1].
///
/// This is equivalent to `lerpf_clamp(val, range.start, range.end)`.
///
/// # Examples
///
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let range = Range { start: 0.0, end: 10.0 };
///
/// assert_eq!(lerp_range_clamp(-1.0, range), 0.0);
/// assert_eq!(lerp_range_clamp(-0.5, range), 0.0);
/// assert_eq!(lerp_range_clamp(0.0, range), 0.0);
/// assert_eq!(lerp_range_clamp(0.5, range), 5.0);
/// assert_eq!(lerp_range_clamp(1.0, range), 10.0);
/// assert_eq!(lerp_range_clamp(1.5, range), 10.0);
/// assert_eq!(lerp_range_clamp(2.0, range), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerpf_range_clamp(val: f32, range: Range<f32>) -> f32 {
    lerpf_clamp(val, range.start, range.end)
}

/// Returns the interpolation factor that would produce a given value.
///
/// This is equivalent to `lerpf_inv(val, range.start, range.end)`.
///
/// # Examples
///
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let range = Range { start: 0.0, end: 10.0 };
///
/// assert_eq!(lerp_range_inv(-10.0, range), -1.0);
/// assert_eq!(lerp_range_inv(-5.0, range), -0.5);
/// assert_eq!(lerp_range_inv(0.0, range), 0.0);
/// assert_eq!(lerp_range_inv(5.0, range), 0.5);
/// assert_eq!(lerp_range_inv(10.0, range), 1.0);
/// assert_eq!(lerp_range_inv(15.0, range), 1.5);
/// assert_eq!(lerp_range_inv(20.0, range), 2.0);
/// ```
#[inline]
#[must_use]
pub const fn lerpf_range_inv(val: f32, range: Range<f32>) -> f32 {
    lerpf_inv(val, range.start, range.end)
}

/// Linearly interpolate between two values within a range.
///
/// This is equivalent to `lerp(val, range.start, range.end)`.
///
/// # Examples
///
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let range = Range { start: 0.0, end: 10.0 };
///
/// assert_eq!(lerp_range(-1.0, range), -10.0);
/// assert_eq!(lerp_range(-0.5, range), -5.0);
/// assert_eq!(lerp_range(0.0, range), 0.0);
/// assert_eq!(lerp_range(0.5, range), 5.0);
/// assert_eq!(lerp_range(1.0, range), 10.0);
/// assert_eq!(lerp_range(1.5, range), 15.0);
/// assert_eq!(lerp_range(2.0, range), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_range(val: f64, range: Range<f64>) -> f64 { lerp(val, range.start, range.end) }

/// Returns the interpolation factor that would produce a given value.
///
/// This is equivalent to `lerp_inv(val, range.start, range.end)`.
///
/// # Examples
///
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let range = Range { start: 0.0, end: 10.0 };
///
/// assert_eq!(lerp_range_inv(-10.0, range), -1.0);
/// assert_eq!(lerp_range_inv(-5.0, range), -0.5);
/// assert_eq!(lerp_range_inv(0.0, range), 0.0);
/// assert_eq!(lerp_range_inv(5.0, range), 0.5);
/// assert_eq!(lerp_range_inv(10.0, range), 1.0);
/// assert_eq!(lerp_range_inv(15.0, range), 1.5);
/// assert_eq!(lerp_range_inv(20.0, range), 2.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_range_inv(val: f64, range: Range<f64>) -> f64 {
    lerp_inv(val, range.start, range.end)
}

/// Linearly interpolate between two values,
/// clamping the interpolation factor to the range [0, 1].
///
/// This is equivalent to `lerp_clamp(val, range.start, range.end)`.
///
/// # Examples
///
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let range = Range { start: 0.0, end: 10.0 };
///
/// assert_eq!(lerp_range_clamp(-1.0, range), 0.0);
/// assert_eq!(lerp_range_clamp(-0.5, range), 0.0);
/// assert_eq!(lerp_range_clamp(0.0, range), 0.0);
/// assert_eq!(lerp_range_clamp(0.5, range), 5.0);
/// assert_eq!(lerp_range_clamp(1.0, range), 10.0);
/// assert_eq!(lerp_range_clamp(1.5, range), 10.0);
/// assert_eq!(lerp_range_clamp(2.0, range), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_range_clamp(val: f64, range: Range<f64>) -> f64 {
    lerp_clamp(val, range.start, range.end)
}

// -------------------------------------------------------------------------------------------------

/// Linearly interpolate between two values within a range.
///
/// This is equivalent to `lerp(val, range.x, range.y)`.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::Vec2;
///
/// let range = Vec2::new(0.0, 10.0);
///
/// assert_eq!(lerpf_vec2(-1.0, range), -10.0);
/// assert_eq!(lerpf_vec2(-0.5, range), -5.0);
/// assert_eq!(lerpf_vec2(0.0, range), 0.0);
/// assert_eq!(lerpf_vec2(0.5, range), 5.0);
/// assert_eq!(lerpf_vec2(1.0, range), 10.0);
/// assert_eq!(lerpf_vec2(1.5, range), 15.0);
/// assert_eq!(lerpf_vec2(2.0, range), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn lerpf_vec2(val: f32, range: Vec2) -> f32 { lerpf(val, range.x, range.y) }

/// Linearly interpolate between two values,
/// clamping the interpolation factor to the range [0, 1].
///
/// This is equivalent to `lerpf_clamp(val, range.x, range.y)`.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::DVec2;
///
/// let range = DVec2::new(0.0, 10.0);
///
/// assert_eq!(lerp_vec2_clamp(-1.0, range), 0.0);
/// assert_eq!(lerp_vec2_clamp(-0.5, range), 0.0);
/// assert_eq!(lerp_vec2_clamp(0.0, range), 0.0);
/// assert_eq!(lerp_vec2_clamp(0.5, range), 5.0);
/// assert_eq!(lerp_vec2_clamp(1.0, range), 10.0);
/// assert_eq!(lerp_vec2_clamp(1.5, range), 10.0);
/// assert_eq!(lerp_vec2_clamp(2.0, range), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerpf_vec2_clamp(val: f32, range: Vec2) -> f32 { lerpf_clamp(val, range.x, range.y) }

/// Returns the interpolation factor that would produce a given value.
///
/// This is equivalent to `lerpf_inv(val, range.x, range.y)`.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::DVec2;
///
/// let range = DVec2::new(0.0, 10.0);
///
/// assert_eq!(lerp_vec2_inv(-10.0, range), -1.0);
/// assert_eq!(lerp_vec2_inv(-5.0, range), -0.5);
/// assert_eq!(lerp_vec2_inv(0.0, range), 0.0);
/// assert_eq!(lerp_vec2_inv(5.0, range), 0.5);
/// assert_eq!(lerp_vec2_inv(10.0, range), 1.0);
/// assert_eq!(lerp_vec2_inv(15.0, range), 1.5);
/// assert_eq!(lerp_vec2_inv(20.0, range), 2.0);
/// ```
#[inline]
#[must_use]
pub const fn lerpf_vec2_inv(val: f32, range: Vec2) -> f32 { lerpf_inv(val, range.x, range.y) }

/// Linearly interpolate between two values within a range.
///
/// This is equivalent to `lerp(val, range.x, range.y)`.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::DVec2;
///
/// let range = DVec2::new(0.0, 10.0);
///
/// assert_eq!(lerp_vec2(-1.0, range), -10.0);
/// assert_eq!(lerp_vec2(-0.5, range), -5.0);
/// assert_eq!(lerp_vec2(0.0, range), 0.0);
/// assert_eq!(lerp_vec2(0.5, range), 5.0);
/// assert_eq!(lerp_vec2(1.0, range), 10.0);
/// assert_eq!(lerp_vec2(1.5, range), 15.0);
/// assert_eq!(lerp_vec2(2.0, range), 20.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_vec2(val: f64, range: DVec2) -> f64 { lerp(val, range.x, range.y) }

/// Returns the interpolation factor that would produce a given value.
///
/// This is equivalent to `lerp_inv(val, range.x, range.y)`.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::DVec2;
///
/// let range = DVec2::new(0.0, 10.0);
///
/// assert_eq!(lerp_vec2_inv(-10.0, range), -1.0);
/// assert_eq!(lerp_vec2_inv(-5.0, range), -0.5);
/// assert_eq!(lerp_vec2_inv(0.0, range), 0.0);
/// assert_eq!(lerp_vec2_inv(5.0, range), 0.5);
/// assert_eq!(lerp_vec2_inv(10.0, range), 1.0);
/// assert_eq!(lerp_vec2_inv(15.0, range), 1.5);
/// assert_eq!(lerp_vec2_inv(20.0, range), 2.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_vec2_inv(val: f64, range: DVec2) -> f64 { lerp_inv(val, range.x, range.y) }

/// Linearly interpolate between two values,
/// clamping the interpolation factor to the range [0, 1].
///
/// This is equivalent to `lerp_clamp(val, range.x, range.y)`.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::DVec2;
///
/// let range = DVec2::new(0.0, 10.0);
///
/// assert_eq!(lerp_vec2_clamp(-1.0, range), 0.0);
/// assert_eq!(lerp_vec2_clamp(-0.5, range), 0.0);
/// assert_eq!(lerp_vec2_clamp(0.0, range), 0.0);
/// assert_eq!(lerp_vec2_clamp(0.5, range), 5.0);
/// assert_eq!(lerp_vec2_clamp(1.0, range), 10.0);
/// assert_eq!(lerp_vec2_clamp(1.5, range), 10.0);
/// assert_eq!(lerp_vec2_clamp(2.0, range), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_vec2_clamp(val: f64, range: DVec2) -> f64 { lerp_clamp(val, range.x, range.y) }

// -------------------------------------------------------------------------------------------------

/// Bilinearly interpolate between four values in 2D space.
///
/// TODO: Check that this is correct.
///
/// # Examples
/// ```rust
/// use core::range::Range;
///
/// use froglight_math::prelude::*;
///
/// let start = Range { start: 0.0, end: 0.0 };
/// let end = Range { start: 10.0, end: 10.0 };
///
/// let val = Range { start: 0.0, end: 0.0 };
/// assert_eq!(lerp_range_bilinear(val, start, end), 0.0);
///
/// let val = Range { start: 0.5, end: 0.5 };
/// assert_eq!(lerp_range_bilinear(val, start, end), 5.0);
///
/// let val = Range { start: 0.0, end: 1.0 };
/// assert_eq!(lerp_range_bilinear(val, start, end), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_range_bilinear(val: Range<f64>, start: Range<f64>, end: Range<f64>) -> f64 {
    lerp(val.end, lerp_range(val.start, start), lerp_range(val.start, end))
}

/// Bilinearly interpolate between two points in 2D space.
///
/// TODO: Check that this is correct.
///
/// # Examples
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::DVec2;
///
/// let start = DVec2::new(0.0, 0.0);
/// let end = DVec2::new(10.0, 10.0);
///
/// let val = DVec2::new(0.0, 0.0);
/// assert_eq!(lerp_vec2_bilinear(val, start, end), 0.0);
///
/// let val = DVec2::new(0.5, 0.5);
/// assert_eq!(lerp_vec2_bilinear(val, start, end), 5.0);
///
/// let val = DVec2::new(0.0, 1.0);
/// assert_eq!(lerp_vec2_bilinear(val, start, end), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_vec2_bilinear(val: DVec2, start: DVec2, end: DVec2) -> f64 {
    lerp(val.y, lerp_vec2(val.x, start), lerp_vec2(val.x, end))
}

/// Bilinearly interpolate between two points in 2D space.
///
/// TODO: Check that this is correct.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::{DMat2, DVec2};
///
/// let x = DVec2::new(0.0, 0.0);
/// let y = DVec2::new(10.0, 10.0);
/// let mat = DMat2::from_cols(x, y);
///
/// let val = DVec2::new(0.0, 0.0);
/// assert_eq!(lerp_mat2_bilinear(val, mat), 0.0);
///
/// let val = DVec2::new(0.5, 0.5);
/// assert_eq!(lerp_mat2_bilinear(val, mat), 5.0);
///
/// let val = DVec2::new(0.0, 1.0);
/// assert_eq!(lerp_mat2_bilinear(val, mat), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_mat2_bilinear(val: DVec2, mat: DMat2) -> f64 {
    lerp_vec2_bilinear(val, mat.x_axis, mat.y_axis)
}

// -------------------------------------------------------------------------------------------------

/// Trilinearly interpolate between four points in 3D space.
///
/// TODO: Check that this is correct.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::{DVec2, DVec3};
///
/// let a = DVec2::new(0.0, 0.0);
/// let b = DVec2::new(10.0, 0.0);
/// let c = DVec2::new(0.0, 10.0);
/// let d = DVec2::new(10.0, 10.0);
///
/// let val = DVec3::new(0.0, 0.0, 0.0);
/// assert_eq!(lerp_vec2_trilinear(val, a, b, c, d), 0.0);
///
/// let val = DVec3::new(0.5, 0.5, 0.5);
/// assert_eq!(lerp_vec2_trilinear(val, a, b, c, d), 5.0);
///
/// let val = DVec3::new(0.0, 1.0, 1.0);
/// assert_eq!(lerp_vec2_trilinear(val, a, b, c, d), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_vec2_trilinear(val: DVec3, a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> f64 {
    lerp(
        val.z,
        lerp_vec2_bilinear(DVec2::new(val.x, val.y), a, b),
        lerp_vec2_bilinear(DVec2::new(val.x, val.y), c, d),
    )
}

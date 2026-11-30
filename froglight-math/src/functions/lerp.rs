use core::{
    ops::{Add, Div, Mul, Sub},
    range::Range,
};

use glam::{DMat2, DVec2, DVec3, DVec4, Vec2};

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

/// Linearly interpolate between two arrays of values.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// let start: [f32; 3] = [0.0, 0.0, 0.0];
/// let end: [f32; 3] = [10.0, 10.0, 10.0];
///
/// let val = [0.0, 0.5, 1.0];
/// assert_eq!(lerp_arr(val, start, end), [0.0, 5.0, 10.0]);
/// ```
#[inline]
#[must_use]
pub fn lerp_arr<T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T>, const N: usize>(
    val: [T; N],
    start: [T; N],
    end: [T; N],
) -> [T; N] {
    core::array::from_fn::<T, N, _>(|i| {
        let (val, start, end) = (val[i], start[i], end[i]);
        start + (val * (end - start))
    })
}

/// Linearly interpolate between two arrays of values,
/// clamping the interpolation factors to the provided range.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// let start: [f32; 3] = [0.0, 0.0, 0.0];
/// let end: [f32; 3] = [10.0, 10.0, 10.0];
///
/// let val = [-0.5, 0.5, 1.5];
/// assert_eq!(lerp_arr_clamp(val, 0.0, 1.0, start, end), [0.0, 5.0, 10.0]);
/// ```
#[inline]
#[must_use]
pub fn lerp_arr_clamp<
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T> + PartialOrd,
    const N: usize,
>(
    val: [T; N],
    clamp_start: T,
    clamp_end: T,
    start: [T; N],
    end: [T; N],
) -> [T; N] {
    core::array::from_fn::<T, N, _>(|i| {
        let (val, start, end) = (val[i], start[i], end[i]);
        if val < clamp_start {
            start
        } else if val > clamp_end {
            end
        } else {
            start + (val * (end - start))
        }
    })
}

/// Returns the array of interpolation factors that would produce a given
/// values.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
///
/// let start: [f32; 3] = [0.0, 0.0, 0.0];
/// let end: [f32; 3] = [10.0, 10.0, 10.0];
///
/// let val = [0.0, 5.0, 10.0];
/// assert_eq!(lerp_arr_inv(val, start, end), [0.0, 0.5, 1.0]);
/// ```
#[inline]
#[must_use]
pub fn lerp_arr_inv<T: Copy + Sub<Output = T> + Div<Output = T>, const N: usize>(
    val: [T; N],
    start: [T; N],
    end: [T; N],
) -> [T; N] {
    core::array::from_fn::<T, N, _>(|i| {
        let (val, start, end) = (val[i], start[i], end[i]);
        (val - start) / (end - start)
    })
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "nightly")]
pub use simd::*;

#[cfg(feature = "nightly")]
#[allow(clippy::wildcard_imports, reason = "Reimports")]
mod simd {
    use core::simd::{Mask, Simd, SimdElement, cmp::SimdPartialOrd};

    use super::*;

    /// Linearly interpolate between two SIMD vectors.
    ///
    /// # Examples
    ///
    /// ```rust
    /// #![feature(portable_simd)]
    /// use core::simd::Simd;
    ///
    /// use froglight_math::prelude::*;
    ///
    /// let start = Simd::from_array([0.0, 0.0, 0.0]);
    /// let end = Simd::from_array([10.0, 10.0, 10.0]);
    ///
    /// let val = Simd::from_array([0.0, 0.5, 1.0]);
    /// assert_eq!(lerp_simd(val, start, end).to_array(), [0.0, 5.0, 10.0]);
    /// ```
    #[inline]
    #[must_use]
    pub fn lerp_simd<T: SimdElement, const N: usize>(
        val: Simd<T, N>,
        start: Simd<T, N>,
        end: Simd<T, N>,
    ) -> Simd<T, N>
    where
        Simd<T, N>: Add<Output = Simd<T, N>> + Sub<Output = Simd<T, N>> + Mul<Output = Simd<T, N>>,
    {
        val * (end - start) + start
    }

    /// Linearly interpolate between two SIMD vectors,
    /// clamping the interpolation factors to the provided range.
    ///
    /// # Examples
    ///
    /// ```rust
    /// #![feature(portable_simd)]
    /// use core::simd::Simd;
    ///
    /// use froglight_math::prelude::*;
    ///
    /// let start = Simd::from_array([0.0, 0.0, 0.0]);
    /// let end = Simd::from_array([10.0, 10.0, 10.0]);
    ///
    /// let cstart = Simd::from_array([0.0, 0.0, 0.0]);
    /// let cend = Simd::from_array([1.0, 1.0, 1.0]);
    ///
    /// let val = Simd::from_array([-0.5, 0.5, 1.5]);
    /// assert_eq!(lerp_simd_clamp(val, cstart, cend, start, end).to_array(), [0.0, 5.0, 10.0]);
    /// ```
    #[inline]
    #[must_use]
    pub fn lerp_simd_clamp<T: SimdElement, const N: usize>(
        mut val: Simd<T, N>,
        clamp_start: Simd<T, N>,
        clamp_end: Simd<T, N>,
        start: Simd<T, N>,
        end: Simd<T, N>,
    ) -> Simd<T, N>
    where
        Simd<T, N>: Add<Output = Simd<T, N>>
            + Sub<Output = Simd<T, N>>
            + Mul<Output = Simd<T, N>>
            + SimdPartialOrd<Mask = Mask<<T as SimdElement>::Mask, N>>,
    {
        let start_mask = val.simd_lt(clamp_start);
        let end_mask = val.simd_gt(clamp_end);

        clamp_start.store_select(val.as_mut_array(), start_mask);
        clamp_end.store_select(val.as_mut_array(), end_mask);

        start + (val * (end - start))
    }

    /// Returns the SIMD vector of interpolation factors that would produce a
    /// given values.
    ///
    /// # Examples
    ///
    /// ```rust
    /// #![feature(portable_simd)]
    /// use core::simd::Simd;
    ///
    /// use froglight_math::prelude::*;
    ///
    /// let start = Simd::from_array([0.0, 0.0, 0.0]);
    /// let end = Simd::from_array([10.0, 10.0, 10.0]);
    ///
    /// let val = Simd::from_array([0.0, 5.0, 10.0]);
    /// assert_eq!(lerp_simd_inv(val, start, end).to_array(), [0.0, 0.5, 1.0]);
    /// ```
    #[inline]
    #[must_use]
    pub fn lerp_simd_inv<T: SimdElement, const N: usize>(
        val: Simd<T, N>,
        start: Simd<T, N>,
        end: Simd<T, N>,
    ) -> Simd<T, N>
    where
        Simd<T, N>: Sub<Output = Simd<T, N>> + Div<Output = Simd<T, N>>,
    {
        (val - start) / (end - start)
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

/// Bilinearly interpolate between two points in 2D space.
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
pub const fn lerp_bilinear(val_a: f64, val_b: f64, a1: f64, a2: f64, b1: f64, b2: f64) -> f64 {
    lerp(val_b, lerp(val_a, a1, a2), lerp(val_a, b1, b2))
}

/// Bilinearly interpolate between two points in 2D space.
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
    lerp_bilinear(val.start, val.end, start.start, start.end, end.start, end.end)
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
    lerp_bilinear(val.x, val.y, start.x, start.y, end.x, end.y)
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
/// let mat = DMat2::from_cols(DVec2::new(0.0, 0.0), DVec2::new(10.0, 10.0));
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
/// let a1 = 0.0;
/// let a2 = 0.0;
/// let a3 = 10.0;
/// let a4 = 0.0;
///
/// let b1 = 0.0;
/// let b2 = 10.0;
/// let b3 = 10.0;
/// let b4 = 10.0;
///
/// let val_a = 0.0;
/// let val_b = 0.0;
/// let val_c = 0.0;
/// assert_eq!(lerp_trilinear(val_a, val_b, val_c, a1, a2, a3, a4, b1, b2, b3, b4), 0.0);
///
/// let val_a = 0.5;
/// let val_b = 0.5;
/// let val_c = 0.5;
/// assert_eq!(lerp_trilinear(val_a, val_b, val_c, a1, a2, a3, a4, b1, b2, b3, b4), 5.0);
///
/// let val_a = 1.0;
/// let val_b = 1.0;
/// let val_c = 1.0;
/// assert_eq!(lerp_trilinear(val_a, val_b, val_c, a1, a2, a3, a4, b1, b2, b3, b4), 10.0);
/// ```
#[inline]
#[must_use]
#[expect(clippy::too_many_arguments, reason = "Yes")]
pub const fn lerp_trilinear(
    val_a: f64,
    val_b: f64,
    val_c: f64,
    a1: f64,
    a2: f64,
    b1: f64,
    b2: f64,
    c1: f64,
    c2: f64,
    d1: f64,
    d2: f64,
) -> f64 {
    lerp(
        val_c,
        lerp_bilinear(val_a, val_b, a1, a2, b1, b2),
        lerp_bilinear(val_a, val_b, c1, c2, d1, d2),
    )
}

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
    lerp_trilinear(val.x, val.y, val.z, a.x, a.y, b.x, b.y, c.x, c.y, d.x, d.y)
}

/// Trilinearly interpolate between four points in 3D space.
///
/// TODO: Check that this is correct.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::{DVec3, DVec4};
///
/// let a = DVec4::new(0.0, 0.0, 10.0, 0.0);
/// let b = DVec4::new(0.0, 10.0, 10.0, 10.0);
///
/// let val = DVec3::new(0.0, 0.0, 0.0);
/// assert_eq!(lerp_vec4_trilinear(val, a, b), 0.0);
///
/// let val = DVec3::new(0.5, 0.5, 0.5);
/// assert_eq!(lerp_vec4_trilinear(val, a, b), 5.0);
///
/// let val = DVec3::new(0.0, 1.0, 1.0);
/// assert_eq!(lerp_vec4_trilinear(val, a, b), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_vec4_trilinear(val: DVec3, a: DVec4, b: DVec4) -> f64 {
    lerp_trilinear(val.x, val.y, val.z, a.x, a.y, a.z, a.w, b.x, b.y, b.z, b.w)
}

/// Trilinearly interpolate between four points in 3D space.
///
/// TODO: Check that this is correct.
///
/// # Examples
///
/// ```rust
/// use froglight_math::prelude::*;
/// use glam::{DMat2, DVec2, DVec3};
///
/// let a = DMat2::from_cols(DVec2::new(0.0, 0.0), DVec2::new(10.0, 0.0));
/// let b = DMat2::from_cols(DVec2::new(0.0, 10.0), DVec2::new(10.0, 10.0));
///
/// let val = DVec3::new(0.0, 0.0, 0.0);
/// assert_eq!(lerp_mat2_trilinear(val, a, b), 0.0);
///
/// let val = DVec3::new(0.5, 0.5, 0.5);
/// assert_eq!(lerp_mat2_trilinear(val, a, b), 5.0);
///
/// let val = DVec3::new(0.0, 1.0, 1.0);
/// assert_eq!(lerp_mat2_trilinear(val, a, b), 10.0);
/// ```
#[inline]
#[must_use]
pub const fn lerp_mat2_trilinear(val: DVec3, a: DMat2, b: DMat2) -> f64 {
    lerp_vec2_trilinear(val, a.x_axis, a.y_axis, b.x_axis, b.y_axis)
}

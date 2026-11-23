//! Precomputed atan tables.

use core::f64::consts::PI;

use glam::DVec2;

use crate::types::LazyLock;

/// A precomputed atan table for angles in the range `[0, 2π)`.
///
/// Used by the [`atan2`] and [`atan2_vec2`] functions.
#[allow(clippy::large_unopt_stack_frames, reason = "Ignored")]
#[expect(clippy::cast_precision_loss, reason = "Desired behavior")]
static ATAN: LazyLock<[f64; 257]> = LazyLock::new(|| {
    core::array::from_fn(|i| {
        let v = i as f64 / 256.0;

        #[cfg(feature = "std")]
        {
            f64::atan(v)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::atan(v)
        }
    })
});

/// A precomputed cosine table for the values in the [`ATAN`] table.
///
/// Used by the [`atan2`] and [`atan2_vec2`] functions.
static ATAN_COS: LazyLock<[f64; 257]> = LazyLock::new(|| {
    core::array::from_fn(|i| {
        let v = ATAN[i];

        #[cfg(feature = "std")]
        {
            f64::cos(v)
        }
        #[cfg(all(not(feature = "std"), feature = "libm"))]
        {
            libm::cos(v)
        }
    })
});

// -------------------------------------------------------------------------------------------------

/// Calculate the `atan2` of the vector using the `ATAN` table.
#[inline]
#[must_use]
pub fn atan2_vec2(vec: DVec2) -> f64 { atan2(vec.x, vec.y) }

/// Calculate the `atan2` of the vector using the `ATAN` table.
#[must_use]
#[expect(clippy::cast_sign_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
pub fn atan2(mut x: f64, mut y: f64) -> f64 {
    const ONE_SIXTH: f64 = 0.166_666_666_666_666_66;
    const FRAC_BIAS: f64 = f64::from_bits(4_805_340_802_404_319_232);

    let d2 = (x * x) + (y * y);
    if d2.is_nan() {
        return f64::NAN;
    }

    let neg_y = y < 0.0;
    if neg_y {
        y = -y;
    }
    let neg_x = x < 0.0;
    if neg_x {
        x = -x;
    }
    let steep = y > x;
    if steep {
        core::mem::swap(&mut x, &mut y);
    }

    let rinv = fast_inv_sqrt(d2);
    x *= rinv;
    y *= rinv;

    // ---

    let yp = FRAC_BIAS + y;
    let index = (yp.to_bits() as i32) as usize;

    let phi = ATAN[index];
    let c_phi = ATAN_COS[index];
    let s_phi = yp - FRAC_BIAS;

    let sd = y * c_phi - x * s_phi;
    let d = (6.0 + sd * sd) * sd * ONE_SIXTH;

    let mut theta = phi + d;

    // ---

    if steep {
        theta = (PI / 2.0) - theta;
    }
    if neg_x {
        theta = PI - theta;
    }
    if neg_y {
        theta = -theta;
    }

    theta
}

/// Approximate `1 / √v` using the fast inverse square root method.
#[inline]
#[expect(clippy::cast_sign_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_wrap, reason = "Desired behavior")]
const fn fast_inv_sqrt(v: f64) -> f64 {
    let half = 0.5 * v;
    let bits = v.to_bits() as i64;
    let bits = 6_910_469_410_427_058_090_i64.wrapping_sub(bits >> 1);
    let estimate = f64::from_bits(bits as u64);

    estimate * (1.5 - half * estimate * estimate)
}

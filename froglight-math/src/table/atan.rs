//! Precomputed atan tables.
//!
//! TODO: Are these really 257 elements?

use core::f64::consts::PI;

use super::LazyLock;

/// A precomputed asin table for angles in the range `[0, 2π)`.
///
/// Used by the [`atan2`] function.
#[allow(clippy::large_unopt_stack_frames, reason = "Ignored")]
#[expect(clippy::cast_precision_loss, reason = "Desired behavior")]
static ASIN: LazyLock<[f64; 257]> = LazyLock::new(|| {
    core::array::from_fn(|i| {
        let v = i as f64 / 256.0;

        cfg_select! {
            feature = "std" => f64::asin(v),
            feature = "libm" => ::libm::asin(v),
            _ => compile_error!("Either the `std` or `libm` feature must be enabled!"),
        }
    })
});

/// A precomputed cosine table for the values in the [`ASIN`] table.
///
/// Used by the [`atan2`] function.
static ASIN_COS: LazyLock<[f64; 257]> = LazyLock::new(|| {
    core::array::from_fn(|i| {
        let v = ASIN[i];

        cfg_select! {
            feature = "std" => f64::cos(v),
            feature = "libm" => ::libm::cos(v),
            _ => compile_error!("Either the `std` or `libm` feature must be enabled!"),
        }
    })
});

// -------------------------------------------------------------------------------------------------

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

    let phi = ASIN[index];
    let c_phi = ASIN_COS[index];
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

//! Precomputed sine and cosine tables.

use core::{f64::consts::PI, mem::MaybeUninit};

use crate::types::LazyLock;

cfg_select! {
    all(feature = "nightly", feature = "std") => {
        /// A precomputed sine table for angles in the range `[0, 2π)`.
        ///
        /// Used by the [`sin`], [`cos`], and [`sin_cos`] functions.
        ///
        /// Uses SIMD intrinsics for better performance (generates roughly 64x
        /// faster).
        #[allow(clippy::large_unopt_stack_frames, reason = "Ignored")]
        #[expect(clippy::cast_precision_loss, reason = "Desired behavior")]
        #[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
        static SIN: LazyLock<[f32; 65536]> = LazyLock::new(|| {
            use core::simd::Simd;
            use std::simd::StdFloat;

            const BATCH: usize = 8;

            let mut array = [MaybeUninit::<f32>::uninit(); 65536];

            let (chunks, remainder) = array.as_chunks_mut::<BATCH>();
            assert!(remainder.is_empty(), "Array length must be a multiple of BATCH!");

            for (index, chunk) in chunks.iter_mut().enumerate() {
                // i..i+BATCH
                let mut simd = Simd::from_array(core::array::from_fn(|i| (i + (index * 8)) as f64));
                // (i*2π)/65536
                simd = (simd * Simd::splat(2.0) * Simd::splat(PI)) / Simd::splat(65536.0);
                // sin(i) as f32
                *chunk = simd.sin().to_array().map(|v| MaybeUninit::new(v as f32));
            }

            // SAFETY: All elements were initialized.
            unsafe { core::mem::transmute::<_, [f32; 65536]>(array) }
        });
    }
    _ => {
        /// A precomputed sine table for angles in the range `[0, 2π)`.
        ///
        /// Used by the [`sin`], [`cos`], and [`sin_cos`] functions.
        #[allow(clippy::large_unopt_stack_frames, reason = "Ignored")]
        #[expect(clippy::cast_precision_loss, reason = "Desired behavior")]
        #[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
        static SIN: LazyLock<[f32; 65536]> = LazyLock::new(|| {
            const BATCH: usize = 8;

            let mut array = [MaybeUninit::<f32>::uninit(); 65536];

            let (chunks, remainder) = array.as_chunks_mut::<BATCH>();
            assert!(remainder.is_empty(), "Array length must be a multiple of BATCH!");

            for (index, chunk) in chunks.iter_mut().enumerate() {
                // i..i+BATCH
                let mut simd = core::array::from_fn(|i| (i + (index * 8)) as f64);
                // (i*2π)/65536
                simd = simd.map(|i| (i * 2.0 * PI) / 65536.0);
                // sin(i) as f32
                *chunk = simd.map(|v| {
                    MaybeUninit::new({
                        #[cfg(feature = "std")]
                        {
                            f64::sin(v) as f32
                        }
                        #[cfg(all(not(feature = "std"), feature = "libm"))]
                        {
                            libm::sin(v) as f32
                        }
                    })
                });
            }

            // SAFETY: All elements were initialized.
            unsafe { core::mem::transmute::<_, [f32; 65536]>(array) }
        });
    }
}

// -------------------------------------------------------------------------------------------------

const SCALE: f64 = 10_430.378_350_470_453;
const WRAP: f64 = 16_384.0;
const MASK: usize = 0xFFFF;

/// Calculate the sine of an angle using the `SIN` table.
#[must_use]
#[expect(clippy::cast_sign_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
pub fn sin(rad: f64) -> f32 {
    let x = rad * SCALE;
    let index = (x as u32 as usize) & MASK;

    SIN[index]
}

/// Calculate the cosine of an angle using the `SIN` table.
#[must_use]
#[expect(clippy::cast_sign_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
pub fn cos(rad: f64) -> f32 {
    let x = (rad * SCALE) + WRAP;
    let index = (x as u32 as usize) & MASK;

    SIN[index]
}

/// Calculate the sine and cosine of an angle using the `SIN` table.
#[must_use]
#[expect(clippy::cast_sign_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
pub fn sin_cos(rad: f64) -> (f32, f32) {
    let x = rad * SCALE;
    let x_index = (x as u32 as usize) & MASK;

    let y = (rad * SCALE) + WRAP;
    let y_index = (y as u32 as usize) & MASK;

    (SIN[x_index], SIN[y_index])
}

#[cfg(test)]
mod tests {

    /// The acceptable error margin for table and non-table calculations.
    const EPSILON: f32 = 1.0e-15;

    /// Tests for the sine and cosine functions for common angles.
    #[test]
    #[allow(clippy::unreadable_literal, reason = "Ignore")]
    fn common() {
        use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8};

        fn assert(input: f64, expected: f32) {
            let sin = crate::prelude::sin(input);
            let diff = (sin - expected).abs();
            assert!(diff < EPSILON, "{sin} != {expected} (input: {input}, diff: {diff})");
        }

        // 0, 90, 180, 270, 360 degrees
        assert(0.0 * FRAC_PI_2, 0.0); // sin(0 degrees)
        assert(1.0 * FRAC_PI_2, 1.0); // sin(90 degrees)
        assert(2.0 * FRAC_PI_2, 0.0); // sin(180 degrees)
        assert(3.0 * FRAC_PI_2, -1.0); // sin(270 degrees)
        assert(4.0 * FRAC_PI_2, 0.0); // sin(360 degrees)

        // 45, 135, 225, 315 degrees
        assert(1.0 * FRAC_PI_4, 0.70710677); // sin(45 degrees)
        assert(3.0 * FRAC_PI_4, 0.70710677); // sin(135 degrees)
        assert(5.0 * FRAC_PI_4, -0.70710677); // sin(225 degrees)
        assert(7.0 * FRAC_PI_4, -0.70710677); // sin(315 degrees)

        // 22.5, 67.5, 112.5, 157.5, 202.5, 247.5, 292.5, 337.5 degrees
        assert(1.0 * FRAC_PI_8, 0.38268343); // sin(22.5 degrees)
        assert(3.0 * FRAC_PI_8, 0.9238795); // sin(67.5 degrees)
        assert(5.0 * FRAC_PI_8, 0.9238795); // sin(112.5 degrees)
        assert(7.0 * FRAC_PI_8, 0.38268343); // sin(157.5 degrees)
        assert(9.0 * FRAC_PI_8, -0.38268343); // sin(202.5 degrees)
        assert(11.0 * FRAC_PI_8, -0.9238795); // sin(247.5 degrees)
        assert(13.0 * FRAC_PI_8, -0.9238795); // sin(292.5 degrees)
        assert(15.0 * FRAC_PI_8, -0.38268343); // sin(337.5 degrees)
    }
}

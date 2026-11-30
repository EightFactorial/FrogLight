//! Precomputed sine and cosine tables.

use core::mem::MaybeUninit;

use super::LazyLock;

/// A precomputed sine table for angles in the range `[0, 2π)`.
///
/// Used by the [`sin`], [`cos`], and [`sin_cos`] functions.
#[allow(clippy::large_unopt_stack_frames, reason = "Ignored")]
#[expect(clippy::cast_precision_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
static SIN: LazyLock<[f32; 65536]> = LazyLock::new(|| {
    const BATCH: usize = 16;
    const __ASSERT: () = assert!(65536 % BATCH == 0, "65536 must be divisible by BATCH");
    const SCALAR: f64 = 10_430.378_350_470_453;

    #[inline]
    #[must_use]
    const fn const_float(i: usize, batch: usize) -> f64 { (i + (batch * BATCH)) as f64 }

    let mut array = [MaybeUninit::uninit(); _];
    let (chunks, _) = array.as_chunks_mut::<BATCH>();

    cfg_select! {
        // Use nightly SIMD if available for better performance.
        all(feature = "nightly", feature = "std") => {{
            use core::simd::Simd;
            use std::simd::StdFloat;

            for (batch, chunk) in chunks.iter_mut().enumerate() {
                // i..i+BATCH
                let mut simd = Simd::from_array(core::array::from_fn(|i| const_float(i, batch)));
                // (i*2π)/65536
                simd /= Simd::splat(SCALAR);
                // sin(i) as f32
                *chunk = simd.sin().to_array().map(|v| MaybeUninit::new(v as f32));
            }
        }}
        // Otherwise, rely on the compiler to auto-vectorize.
        _ => {{
            for (batch, chunk) in chunks.iter_mut().enumerate() {
                // i..i+BATCH
                let mut simd = core::array::from_fn(|i| const_float(i, batch));
                // (i*2π)/65536
                simd = simd.map(|i| i / SCALAR);
                // sin(i) as f32
                *chunk = simd.map(|v| {
                    cfg_select! {
                        feature = "std" => MaybeUninit::new(f64::sin(v) as f32),
                        feature = "libm" => MaybeUninit::new(::libm::sin(v) as f32),
                        _ => compile_error!("Either the `std` or `libm` feature must be enabled!"),
                    }
                });
            }
        }}
    };

    // SAFETY: All elements were initialized.
    unsafe { core::mem::transmute::<[MaybeUninit<f32>; 65536], [f32; 65536]>(array) }
});

// -------------------------------------------------------------------------------------------------

const SIN_SCALE: f64 = 10_430.378_350_470_453;
const SIN_WRAP: f64 = 16_384.0;
const SIN_MASK: usize = 0xFFFF;

/// Calculate the sine of an angle using the `SIN` table.
#[must_use]
#[expect(clippy::cast_sign_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
pub fn sin(rad: f64) -> f32 {
    let x = rad * SIN_SCALE;
    let index = (x as u32 as usize) & SIN_MASK;

    SIN[index]
}

/// Calculate the cosine of an angle using the `SIN` table.
#[must_use]
#[expect(clippy::cast_sign_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
pub fn cos(rad: f64) -> f32 {
    let x = (rad * SIN_SCALE) + SIN_WRAP;
    let index = (x as u32 as usize) & SIN_MASK;

    SIN[index]
}

/// Calculate the sine and cosine of an angle using the `SIN` table.
#[must_use]
#[expect(clippy::cast_sign_loss, reason = "Desired behavior")]
#[expect(clippy::cast_possible_truncation, reason = "Desired behavior")]
pub fn sin_cos(rad: f64) -> (f32, f32) {
    let x = rad * SIN_SCALE;
    let x_index = (x as u32 as usize) & SIN_MASK;

    let y = (rad * SIN_SCALE) + SIN_WRAP;
    let y_index = (y as u32 as usize) & SIN_MASK;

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
            let sin = crate::table::sin(input);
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

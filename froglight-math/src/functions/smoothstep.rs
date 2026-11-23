/// Smoothstep - quintic Hermite interpolation
///
/// Formula: `6x^5 - 15x^4 + 10x^3`
#[inline]
#[must_use]
pub fn smoothstep_f32(x: f32) -> f32 { x * x * x * (x * (x * 6.0 - 15.0) + 10.0) }

/// Smoothstep derivative for noise with derivatives.
///
/// Formula: `30x^2(x-1)^2`
#[inline]
#[must_use]
pub fn smoothstep_derivative_f32(x: f32) -> f32 { 30.0 * x * x * (x - 1.0) * (x - 1.0) }

// -------------------------------------------------------------------------------------------------

/// Smoothstep - quintic Hermite interpolation
///
/// Formula: `6x^5 - 15x^4 + 10x^3`
///
/// This is the standard smoothstep used in Perlin noise.
#[inline]
#[must_use]
pub fn smoothstep(x: f64) -> f64 { x * x * x * (x * (x * 6.0 - 15.0) + 10.0) }

/// Smoothstep derivative for noise with derivatives.
///
/// Formula: `30x^2(x-1)^2`
#[inline]
#[must_use]
pub fn smoothstep_derivative(x: f64) -> f64 { 30.0 * x * x * (x - 1.0) * (x - 1.0) }

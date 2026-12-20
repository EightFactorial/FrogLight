#![expect(
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "Ignored"
)]
#![expect(clippy::many_single_char_names, clippy::unreadable_literal, reason = "Readability")]

use glam::{DVec3, Vec3, Vec3A};

/// A low-precision, variable-length [`DVec3`]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LpDVec3(LpDVec3Inner);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
enum LpDVec3Inner {
    #[default]
    Zero,
    Normal {
        a: u8,
        b: u8,
        c: u32,
    },
    Extended {
        a: u8,
        b: u8,
        c: u32,
        d: u32,
    },
}

impl LpDVec3 {
    // <3 Azalea

    cfg_select! {
        any(feature = "std", feature = "nightly") => {
            /// Create a [`LpDVec3`] from a [`DVec3`].
            #[inline]
            #[must_use]
            pub const fn new(vec: DVec3) -> Self { Self::new_xyz(vec.x, vec.y, vec.z) }

            /// Create a [`LpDVec3`] from `x`, `y`, and `z` values.
            #[must_use]
            pub const fn new_xyz(mut x: f64, mut y: f64, mut z: f64) -> Self {
                x = Self::sanitize(x);
                y = Self::sanitize(y);
                z = Self::sanitize(z);

                let max = x.abs().max(y.abs()).max(z.abs());
                if max < 3.051944088384301E-5 {
                    return Self(LpDVec3Inner::Zero);
                }

                let divisor = Self::ceil_long(max);
                let is_extended = divisor & 3 != divisor;
                let packed_divisor =
                    if is_extended { (divisor as u64 & 3) | 4 } else { divisor as u64 };
                let packed_x = Self::pack(x / (divisor as f64)) << 3;
                let packed_y = Self::pack(y / (divisor as f64)) << 18;
                let packed_z = Self::pack(z / (divisor as f64)) << 33;
                let packed = packed_divisor | packed_x | packed_y | packed_z;

                let a = packed as u8;
                let b = (packed >> 8) as u8;
                let c = (packed >> 16) as u32;

                if is_extended {
                    let d = ((divisor as u64) >> 2) as u32;
                    Self(LpDVec3Inner::Extended { a, b, c, d })
                } else {
                    Self(LpDVec3Inner::Normal { a, b, c })
                }
            }

            /// Pack a [`f64`] into a [`u64`].
            #[inline]
            #[must_use]
            const fn pack(val: f64) -> u64 {
                cfg_select! {
                    feature = "std" => f64::round((val * 0.5 + 0.5) * 32766.) as u64,
                    _ => core::f64::math::round((val * 0.5 + 0.5) * 32766.) as u64,
                }
            }
        }
        _ => {
            /// Create a [`LpDVec3`] from a [`DVec3`].
            #[inline]
            #[must_use]
            pub fn new(vec: DVec3) -> Self { Self::new_xyz(vec.x, vec.y, vec.z) }

            /// Create a [`LpDVec3`] from `x`, `y`, and `z` values.
            #[must_use]
            pub fn new_xyz(mut x: f64, mut y: f64, mut z: f64) -> Self {
                x = Self::sanitize(x);
                y = Self::sanitize(y);
                z = Self::sanitize(z);

                let max = x.abs().max(y.abs()).max(z.abs());
                if max < 3.051944088384301E-5 {
                    return Self(LpDVec3Inner::Zero);
                }

                let divisor = Self::ceil_long(max);
                let is_extended = divisor & 3 != divisor;
                let packed_divisor =
                    if is_extended { (divisor as u64 & 3) | 4 } else { divisor as u64 };
                let packed_x = Self::pack(x / (divisor as f64)) << 3;
                let packed_y = Self::pack(y / (divisor as f64)) << 18;
                let packed_z = Self::pack(z / (divisor as f64)) << 33;
                let packed = packed_divisor | packed_x | packed_y | packed_z;

                let a = packed as u8;
                let b = (packed >> 8) as u8;
                let c = (packed >> 16) as u32;

                if is_extended {
                    let d = ((divisor as u64) >> 2) as u32;
                    Self(LpDVec3Inner::Extended { a, b, c, d })
                } else {
                    Self(LpDVec3Inner::Normal { a, b, c })
                }
            }

            /// Pack a [`f64`] into a [`u64`].
            #[inline]
            #[must_use]
            fn pack(val: f64) -> u64 {
                cfg_select! {
                    feature = "libm" => libm::round((val * 0.5 + 0.5) * 32766.) as u64,
                    _ => {
                        compile_error!(
                            "Either the `std`, `nightly`, or `libm` feature must be enabled!"
                        );
                        unreachable!();
                    }
                }
            }
        }
    }

    /// Unpack a [`u64`] into a [`f64`].
    #[inline]
    #[must_use]
    const fn unpack(val: u64) -> f64 { f64::min((val & 32767) as f64, 32766.) * 2. / 32766. - 1. }

    /// Handle `Nan` and out-of-range values.
    #[inline]
    #[must_use]
    const fn sanitize(val: f64) -> f64 {
        if val.is_nan() { 0.0 } else { val.clamp(-1.7179869183E10, 1.7179869183E10) }
    }

    /// Round up a [`f64`] to the nearest [`i64`].
    #[inline]
    #[must_use]
    const fn ceil_long(val: f64) -> i64 {
        let long = val as i64;
        if val > long as f64 { long + 1 } else { long }
    }

    /// Get the `x`, `y`, and `z` values of this [`LpDVec3`].
    #[must_use]
    pub const fn as_xyz(self) -> [f64; 3] {
        match self.0 {
            LpDVec3Inner::Zero => [0.0; 3],
            LpDVec3Inner::Normal { a, b, c } => {
                let packed: u64 = (c as u64) << 16 | (b as u64) << 8 | (a as u64);
                let multiplier = (a & 3) as u64 as f64;

                [
                    Self::unpack(packed >> 3) * multiplier,
                    Self::unpack(packed >> 18) * multiplier,
                    Self::unpack(packed >> 33) * multiplier,
                ]
            }
            LpDVec3Inner::Extended { a, b, c, d } => {
                let packed: u64 = (c as u64) << 16 | (b as u64) << 8 | (a as u64);
                let multiplier = (a & 3) as u64;
                let multiplier = multiplier | ((d as u64) << 2);
                let multiplier = multiplier as f64;

                [
                    Self::unpack(packed >> 3) * multiplier,
                    Self::unpack(packed >> 18) * multiplier,
                    Self::unpack(packed >> 33) * multiplier,
                ]
            }
        }
    }

    /// Create a [`Vec3`] from a [`LpDVec3`].
    #[must_use]
    pub const fn as_vec3(self) -> Vec3 {
        let [x, y, z] = self.as_xyz();
        Vec3::new(x as f32, y as f32, z as f32)
    }

    /// Create a [`Vec3A`] from a [`LpDVec3`].
    #[must_use]
    pub const fn as_vec3a(self) -> Vec3A {
        let [x, y, z] = self.as_xyz();
        Vec3A::new(x as f32, y as f32, z as f32)
    }

    /// Create a [`DVec3`] from a [`LpDVec3`].
    #[must_use]
    pub const fn as_dvec3(self) -> DVec3 {
        let [x, y, z] = self.as_xyz();
        DVec3::new(x, y, z)
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl serde_core::Serialize for LpDVec3 {
    fn serialize<S: serde_core::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        use serde_core::ser::SerializeTuple;

        if ser.is_human_readable() {
            <[f64; 3]>::serialize(&self.as_xyz(), ser)
        } else {
            let mut ser = ser.serialize_tuple(4)?;

            match &self.0 {
                LpDVec3Inner::Zero => ser.serialize_element(&0u8)?,
                LpDVec3Inner::Normal { a, b, c } => {
                    ser.serialize_element(a)?;
                    ser.serialize_element(b)?;
                    ser.serialize_element(c)?;
                }
                LpDVec3Inner::Extended { a, b, c, d } => {
                    ser.serialize_element(a)?;
                    ser.serialize_element(b)?;
                    ser.serialize_element(c)?;
                    ser.serialize_element(d)?;
                }
            }

            ser.end()
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde_core::Deserialize<'de> for LpDVec3 {
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        use serde_core::de::{Error, SeqAccess, Visitor};

        if de.is_human_readable() {
            <[f64; 3]>::deserialize(de).map(Self::from)
        } else {
            struct LpVisitor;

            impl<'de> Visitor<'de> for LpVisitor {
                type Value = LpDVec3;

                fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                    formatter.write_str("an LpDVec3")
                }

                fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                    let a = seq.next_element::<u8>()?;
                    let a = a.ok_or_else(|| Error::custom("Expected a u8 for LpDVec3"))?;
                    if a == 0 {
                        return Ok(LpDVec3(LpDVec3Inner::Zero));
                    }

                    let b = seq.next_element::<u8>()?;
                    let b = b.ok_or_else(|| Error::custom("Expected a u8 for LpDVec3"))?;

                    let c = seq.next_element::<u32>()?;
                    let c = c.ok_or_else(|| Error::custom("Expected a u32 for LpDVec3"))?;

                    if a & 4 == 4 {
                        let d = seq.next_element::<u32>()?;
                        let d = d.ok_or_else(|| Error::custom("Expected a u32 for LpDVec3"))?;

                        Ok(LpDVec3(LpDVec3Inner::Extended { a, b, c, d }))
                    } else {
                        Ok(LpDVec3(LpDVec3Inner::Normal { a, b, c }))
                    }
                }
            }

            de.deserialize_tuple_struct("LpDVec3", 4, LpVisitor)
        }
    }
}

// -------------------------------------------------------------------------------------------------

impl From<[f32; 3]> for LpDVec3 {
    #[inline]
    fn from(value: [f32; 3]) -> Self {
        LpDVec3::new_xyz(f64::from(value[0]), f64::from(value[1]), f64::from(value[2]))
    }
}
impl From<LpDVec3> for [f32; 3] {
    #[inline]
    fn from(value: LpDVec3) -> Self { value.as_xyz().map(|v| v as f32) }
}

impl From<[f64; 3]> for LpDVec3 {
    #[inline]
    fn from(value: [f64; 3]) -> Self { LpDVec3::new_xyz(value[0], value[1], value[2]) }
}
impl From<LpDVec3> for [f64; 3] {
    #[inline]
    fn from(value: LpDVec3) -> Self { value.as_xyz() }
}

impl From<Vec3> for LpDVec3 {
    #[inline]
    fn from(value: Vec3) -> Self { LpDVec3::new(value.as_dvec3()) }
}
impl From<LpDVec3> for Vec3 {
    #[inline]
    fn from(value: LpDVec3) -> Self { DVec3::from(value.as_xyz()).as_vec3() }
}

impl From<Vec3A> for LpDVec3 {
    #[inline]
    fn from(value: Vec3A) -> Self { LpDVec3::new(value.as_dvec3()) }
}
impl From<LpDVec3> for Vec3A {
    #[inline]
    fn from(value: LpDVec3) -> Self { Vec3A::from_array(value.as_xyz().map(|v| v as f32)) }
}

impl From<DVec3> for LpDVec3 {
    #[inline]
    fn from(value: DVec3) -> Self { LpDVec3::new(value) }
}
impl From<LpDVec3> for DVec3 {
    #[inline]
    fn from(value: LpDVec3) -> Self { DVec3::from(value.as_xyz()) }
}

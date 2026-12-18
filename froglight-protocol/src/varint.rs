//! [`VarInt`] trait implementations
#![allow(dead_code, reason = "May not be used depending on the platform")]
#![expect(clippy::cast_lossless, reason = "Intended behavior")]
#![expect(clippy::cast_possible_truncation, reason = "Intended behavior")]
#![expect(clippy::inline_always, reason = "Performance sensitive")]
#![expect(trivial_numeric_casts, reason = "Intended behavior")]

use core::{
    cmp::Ordering,
    fmt,
    ops::{Deref, DerefMut},
};

use serde_core::{Deserialize, Serialize};

use crate::{
    de::{DeError, Readable},
    ser::{SerError, Writable},
};

/// A wrapper type for variable-length integers.
#[repr(transparent)]
#[derive(Default, Clone, Copy, Eq, Ord, Hash)]
pub struct Var<I: VarIntType>(pub I);

impl<I: VarIntType> Var<I> {
    /// Create a new [`Var`] from the inner type.
    #[inline(always)]
    pub const fn new(value: I) -> Self { Self(value) }

    /// Get the inner type from the [`Var`].
    #[inline(always)]
    pub fn into_inner(self) -> I { self.0 }
}

impl<I: VarIntType> From<I> for Var<I> {
    #[inline(always)]
    fn from(value: I) -> Self { Self(value) }
}

impl<I: fmt::Debug + VarIntType> fmt::Debug for Var<I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "Var({:?})", self.0) }
}
impl<I: fmt::Display + VarIntType> fmt::Display for Var<I> {
    #[inline(always)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Display::fmt(&self.0, f) }
}

impl<I: VarIntType> AsRef<I> for Var<I> {
    #[inline(always)]
    fn as_ref(&self) -> &I { &self.0 }
}
impl<I: VarIntType> AsMut<I> for Var<I> {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut I { &mut self.0 }
}

impl<I: VarIntType> Deref for Var<I> {
    type Target = I;

    #[inline(always)]
    fn deref(&self) -> &Self::Target { &self.0 }
}
impl<I: VarIntType> DerefMut for Var<I> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl<I: VarIntType, T: PartialEq<I>> PartialEq<T> for Var<I> {
    #[inline(always)]
    fn eq(&self, other: &T) -> bool { <T as PartialEq<I>>::eq(other, self) }
}

impl<I: VarIntType, T: PartialOrd<I>> PartialOrd<T> for Var<I> {
    #[inline(always)]
    fn partial_cmp(&self, other: &T) -> Option<Ordering> {
        <T as PartialOrd<I>>::partial_cmp(other, self)
    }
}

impl<I: Serialize + VarIntType> Serialize for Var<I> {
    fn serialize<S: serde_core::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        if ser.is_human_readable() {
            I::serialize(&self.0, ser)
        } else {
            use serde_core::ser::SerializeTuple;

            let (bytes, len) = I::encode(self.0);
            let len = len as usize;

            let mut ser = ser.serialize_tuple(I::MAX_BYTES)?;
            for byte in bytes.into_iter().take(len) {
                ser.serialize_element(&byte)?;
            }

            ser.end()
        }
    }
}

impl<'de, I: Deserialize<'de> + VarIntType> Deserialize<'de> for Var<I> {
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        use core::marker::PhantomData;

        use serde_core::de::{SeqAccess, Visitor};

        if de.is_human_readable() {
            I::deserialize(de).map(Var)
        } else {
            struct VarVisitor<I: VarIntType>(PhantomData<I>);

            impl<'de, I: VarIntType> Visitor<'de> for VarVisitor<I> {
                type Value = Var<I>;

                fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                    formatter.write_str("a sequence of variable-length integer bytes")
                }

                fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                    let mut array = I::Encoded::default();
                    let mut index = 0u8;

                    while index < I::MAX_BYTES as u8
                        && let Some(byte) = seq.next_element::<u8>()?
                    {
                        array.as_mut()[index as usize] = byte;
                        if byte & 0x80 == 0 {
                            break;
                        }

                        index += 1;
                    }

                    let (v, _) = I::decode(array.as_ref());

                    Ok(Var(v))
                }
            }

            de.deserialize_tuple(I::MAX_BYTES, VarVisitor(PhantomData))
        }
    }
}

// -------------------------------------------------------------------------------------------------

/// A trait for variable-length types.
pub trait VarIntType: fmt::Debug + Copy + sealed::VarSealed + Sized {
    /// The maximum number of bytes required to encode this type.
    const MAX_BYTES: usize;

    /// The output type, which is an array with a length of [`Self::MAX_BYTES`]
    type Encoded: Default + AsRef<[u8]> + AsMut<[u8]> + IntoIterator<Item = u8>;

    /// Create a [`Self::Encoded`] array from a byte slice.
    fn slice_to_array(bytes: &[u8]) -> Self::Encoded;
    /// Create a [`u64`] from a [`Self::Encoded`] array.
    fn array_to_u64(array: Self::Encoded) -> u64;
    /// Create a [`[u64; 3]`] from a [`Self::Encoded`] array.
    fn array_to_3u64(array: Self::Encoded) -> [u64; 3];

    /// Encode the value into a byte array and return the number of bytes used.
    fn encode(self) -> (Self::Encoded, u8);
    /// Decode the value from a byte array and return the number of bytes read.
    fn decode(bytes: &[u8]) -> (Self, u8);

    /// Encode the value into a [`Writable`] and return the number of bytes
    /// written.
    ///
    /// # Errors
    ///
    /// Returns an error if the [`Writable`] does not have enough space to write
    /// the value.
    fn encode_into<W: Writable>(self, writer: &mut W) -> Result<usize, SerError>;
    /// Decode the value from a [`Readable`].
    ///
    /// # Errors
    ///
    /// Returns an error if the [`Readable`] does not contain enough bytes to
    /// decode the value.
    fn decode_from<'de, R: Readable<'de>>(reader: &mut R) -> Result<Self, DeError>;

    /// Create this type from a [`u8`].
    fn from_u8(value: u8) -> Self;
    /// Create this type from a [`u32`].
    fn from_u32(value: u32) -> Self;
    /// Create this type from a [`u64`].
    fn from_u64(value: u64) -> Self;
    /// Create this type from a [`u128`].
    fn from_u128(value: u128) -> Self;

    /// Convert this type to a [`u8`].
    fn to_u8(self) -> u8;
    /// Convert this type to a [`u32`].
    fn to_u32(self) -> u32;
    /// Convert this type to a [`u64`].
    fn to_u64(self) -> u64;
    /// Convert this type to a [`u128`].
    fn to_u128(self) -> u128;
}

/// A trait for types that may be variable-length integers.
pub trait MaybeVarInt: fmt::Debug + Copy + sealed::MaybeSealed + Sized {
    /// Whether this type is a variable-length integer.
    const VARIABLE_LENGTH: bool;

    /// Encode the value into a [`Writable`] and return the number of bytes
    /// written.
    ///
    /// # Errors
    ///
    /// Returns an error if the [`Writable`] does not have enough space to write
    /// the value.
    fn encode_into<W: Writable>(self, writer: &mut W) -> Result<usize, SerError>;

    /// Decode the value from a [`Readable`].
    ///
    /// # Errors
    ///
    /// Returns an error if the [`Readable`] does not contain enough bytes to
    /// decode the value.
    fn decode_from<'de, R: Readable<'de>>(reader: &mut R) -> Result<Self, DeError>;
}

macro_rules! implement {
    ($ty:ty, $N:expr, $encode:path, $decode:path, $encode_into:path, $decode_from:path) => {
        impl VarSealed for $ty {}
        impl VarIntType for $ty {
            type Encoded = [u8; $N];

            const MAX_BYTES: usize = $N;

            #[inline(always)]
            fn slice_to_array(bytes: &[u8]) -> Self::Encoded {
                core::array::from_fn(|i| bytes.get(i).copied().unwrap_or(0))
            }

            #[inline(always)]
            fn array_to_u64(array: Self::Encoded) -> u64 {
                let arr: [u8; 8] = core::array::from_fn(|i| array.get(i).copied().unwrap_or(0));

                u64::from_le_bytes(arr)
            }

            #[inline(always)]
            fn array_to_3u64(array: Self::Encoded) -> [u64; 3] {
                let arr: [u8; 24] = core::array::from_fn(|i| array.get(i).copied().unwrap_or(0));
                let [a, b, c]: [[u8; 8]; 3] = unsafe { core::mem::transmute(arr) };

                [u64::from_le_bytes(a), u64::from_le_bytes(b), u64::from_le_bytes(c)]
            }

            #[inline(always)]
            fn encode(self) -> (Self::Encoded, u8) { $encode(self) }

            #[inline(always)]
            fn decode(bytes: &[u8]) -> (Self, u8) { $decode(bytes) }

            #[inline(always)]
            fn encode_into<W: Writable>(self, writer: &mut W) -> Result<usize, SerError> {
                $encode_into(self, writer)
            }

            #[inline(always)]
            fn decode_from<'de, R: Readable<'de>>(reader: &mut R) -> Result<Self, DeError> {
                $decode_from(reader)
            }

            #[inline(always)]
            fn from_u8(value: u8) -> Self { value as Self }

            #[inline(always)]
            fn from_u32(value: u32) -> Self { value as Self }

            #[inline(always)]
            fn from_u64(value: u64) -> Self { value as Self }

            #[inline(always)]
            fn from_u128(value: u128) -> Self { value as Self }

            #[inline(always)]
            fn to_u8(self) -> u8 { self as u8 }

            #[inline(always)]
            fn to_u32(self) -> u32 { self as u32 }

            #[inline(always)]
            fn to_u64(self) -> u64 { self as u64 }

            #[inline(always)]
            fn to_u128(self) -> u128 { self as u128 }
        }

        impl MaybeSealed for $ty {}
        impl MaybeVarInt for $ty {
            const VARIABLE_LENGTH: bool = false;

            fn encode_into<W: Writable>(self, writer: &mut W) -> Result<usize, SerError> {
                W::write_bytes(writer, &self.to_be_bytes())
            }

            fn decode_from<'de, R: Readable<'de>>(reader: &mut R) -> Result<Self, DeError> {
                let mut bytes = [0u8; _];
                R::read_bytes(reader, &mut bytes)?;
                Ok(Self::from_be_bytes(bytes))
            }
        }

        impl MaybeSealed for Var<$ty> {}
        impl MaybeVarInt for Var<$ty> {
            const VARIABLE_LENGTH: bool = true;

            fn encode_into<W: Writable>(self, writer: &mut W) -> Result<usize, SerError> {
                <$ty as VarIntType>::encode_into(self.0, writer)
            }

            fn decode_from<'de, R: Readable<'de>>(reader: &mut R) -> Result<Self, DeError> {
                <$ty as VarIntType>::decode_from(reader).map(Var)
            }
        }
    };
    (@cast $ty:ty, $N:expr, $encode:path, $decode:path, $encode_into:path, $decode_from:path) => {
        impl VarSealed for $ty {}

        #[expect(clippy::cast_sign_loss, reason = "Intended behavior")]
        #[expect(clippy::cast_possible_wrap, reason = "Intended behavior")]
        impl VarIntType for $ty {
            type Encoded = [u8; $N];

            const MAX_BYTES: usize = $N;

            #[inline(always)]
            fn slice_to_array(bytes: &[u8]) -> Self::Encoded {
                core::array::from_fn(|i| bytes.get(i).copied().unwrap_or(0))
            }

            #[inline(always)]
            fn array_to_u64(array: Self::Encoded) -> u64 {
                let arr: [u8; 8] = core::array::from_fn(|i| array.get(i).copied().unwrap_or(0));

                u64::from_le_bytes(arr)
            }

            #[inline(always)]
            fn array_to_3u64(array: Self::Encoded) -> [u64; 3] {
                let arr: [u8; 24] = core::array::from_fn(|i| array.get(i).copied().unwrap_or(0));
                let [a, b, c]: [[u8; 8]; 3] = unsafe { core::mem::transmute(arr) };

                [u64::from_le_bytes(a), u64::from_le_bytes(b), u64::from_le_bytes(c)]
            }

            #[inline(always)]
            fn encode(self) -> (Self::Encoded, u8) { $encode(self as _) }

            #[inline(always)]
            fn decode(bytes: &[u8]) -> (Self, u8) {
                let (val, len) = $decode(bytes);
                (val as _, len)
            }

            #[inline(always)]
            fn encode_into<W: Writable>(self, writer: &mut W) -> Result<usize, SerError> {
                $encode_into(self as _, writer)
            }

            #[inline(always)]
            fn decode_from<'de, R: Readable<'de>>(reader: &mut R) -> Result<Self, DeError> {
                $decode_from(reader).map(|v| v as _)
            }

            #[inline(always)]
            fn from_u8(value: u8) -> Self { value as Self }

            #[inline(always)]
            fn from_u32(value: u32) -> Self { value as Self }

            #[inline(always)]
            fn from_u64(value: u64) -> Self { value as Self }

            #[inline(always)]
            fn from_u128(value: u128) -> Self { value as Self }

            #[inline(always)]
            fn to_u8(self) -> u8 { self as u8 }

            #[inline(always)]
            fn to_u32(self) -> u32 { self as u32 }

            #[inline(always)]
            fn to_u64(self) -> u64 { self as u64 }

            #[inline(always)]
            fn to_u128(self) -> u128 { self as u128 }
        }

        impl MaybeSealed for $ty {}
        impl MaybeVarInt for $ty {
            const VARIABLE_LENGTH: bool = false;

            #[inline(always)]
            fn encode_into<W: Writable>(self, writer: &mut W) -> Result<usize, SerError> {
                W::write_bytes(writer, &self.to_be_bytes())
            }

            fn decode_from<'de, R: Readable<'de>>(reader: &mut R) -> Result<Self, DeError> {
                let mut bytes = [0u8; _];
                R::read_bytes(reader, &mut bytes)?;
                Ok(Self::from_be_bytes(bytes))
            }
        }

        impl MaybeSealed for Var<$ty> {}
        impl MaybeVarInt for Var<$ty> {
            const VARIABLE_LENGTH: bool = true;

            #[inline(always)]
            fn encode_into<W: Writable>(self, writer: &mut W) -> Result<usize, SerError> {
                <$ty as VarIntType>::encode_into(self.0 as _, writer)
            }

            #[inline(always)]
            fn decode_from<'de, R: Readable<'de>>(reader: &mut R) -> Result<Self, DeError> {
                <$ty as VarIntType>::decode_from(reader).map(|v| Var(v as _))
            }
        }
    };
}

#[rustfmt::skip]
#[allow(clippy::wildcard_imports, reason = "Sealed")]
mod sealed {
    use super::*;
    use crate::{de::varint as de, ser::varint as ser};

    pub trait VarSealed {}
    pub trait MaybeSealed {}

    implement!(u8, 2, ser::encode_u8, de::decode_u8, ser::encode_u8_into, de::decode_u8_from);
    implement!(u16, 3, ser::encode_u16, de::decode_u16, ser::encode_u16_into, de::decode_u16_from);
    implement!(u32, 5, ser::encode_u32, de::decode_u32, ser::encode_u32_into, de::decode_u32_from);
    implement!(u64, 10, ser::encode_u64, de::decode_u64, ser::encode_u64_into, de::decode_u64_from);
    implement!(u128, 19, ser::encode_u128, de::decode_u128, ser::encode_u128_into, de::decode_u128_from);

    implement!(@cast i8, 2, ser::encode_u8, de::decode_u8, ser::encode_u8_into, de::decode_u8_from);
    implement!(@cast i16, 3, ser::encode_u16, de::decode_u16, ser::encode_u16_into, de::decode_u16_from);
    implement!(@cast i32, 5, ser::encode_u32, de::decode_u32, ser::encode_u32_into, de::decode_u32_from);
    implement!(@cast i64, 10, ser::encode_u64, de::decode_u64, ser::encode_u64_into, de::decode_u64_from);
    implement!(@cast i128, 19, ser::encode_u128, de::decode_u128, ser::encode_u128_into, de::decode_u128_from);
}

// -------------------------------------------------------------------------------------------------

/// Convert a 4-byte array to a 32-byte array by padding zeros to the end.
#[inline(always)]
pub(crate) const fn arr4_to_31(arr: [u8; 4]) -> [u8; 31] {
    [
        arr[0], arr[1], arr[2], arr[3], 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0,
    ]
}

/// Convert a 5-byte array to a 32-byte array by padding zeros to the end.
#[inline(always)]
pub(crate) const fn arr5_to_31(arr: [u8; 5]) -> [u8; 31] {
    [
        arr[0], arr[1], arr[2], arr[3], arr[4], 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0,
    ]
}

/// Convert an 8-byte array to a 32-byte array by padding zeros to the end.
#[inline(always)]
pub(crate) const fn arr8_to_31(arr: [u8; 8]) -> [u8; 31] {
    [
        arr[0], arr[1], arr[2], arr[3], arr[4], arr[5], arr[6], arr[7], 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ]
}

/// Convert a 16-byte array to a 32-byte array by padding zeros to the end.
#[inline(always)]
pub(crate) const fn arr16_to_31(arr: [u8; 16]) -> [u8; 31] {
    [
        arr[0], arr[1], arr[2], arr[3], arr[4], arr[5], arr[6], arr[7], arr[8], arr[9], arr[10],
        arr[11], arr[12], arr[13], arr[14], arr[15], 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ]
}

/// Convert a 24-byte array to a 32-byte array by padding zeros to the end.
#[inline(always)]
pub(crate) const fn arr24_to_31(arr: [u8; 24]) -> [u8; 31] {
    [
        arr[0], arr[1], arr[2], arr[3], arr[4], arr[5], arr[6], arr[7], arr[8], arr[9], arr[10],
        arr[11], arr[12], arr[13], arr[14], arr[15], arr[16], arr[17], arr[18], arr[19], arr[20],
        arr[21], arr[22], arr[23], 0, 0, 0, 0, 0, 0, 0,
    ]
}

/// Convert a 32-byte array to a 31-byte array by truncating the last byte.
#[inline(always)]
pub(crate) const fn arr32_to_31(arr: [u8; 32]) -> [u8; 31] {
    [
        arr[0], arr[1], arr[2], arr[3], arr[4], arr[5], arr[6], arr[7], arr[8], arr[9], arr[10],
        arr[11], arr[12], arr[13], arr[14], arr[15], arr[16], arr[17], arr[18], arr[19], arr[20],
        arr[21], arr[22], arr[23], arr[24], arr[25], arr[26], arr[27], arr[28], arr[29], arr[30],
    ]
}

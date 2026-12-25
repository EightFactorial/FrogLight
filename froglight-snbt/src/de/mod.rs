//! TODO
#![expect(unused, reason = "WIP")]

use core::marker::PhantomData;

use serde_core::{Deserialize, Deserializer as DeserializerTrait, de::Visitor};

mod container;
use container::{EnumDeserializer, MapDeserializer, SeqDeserializer};

mod error;
pub use error::DeError;

mod read;
pub use read::Readable;

struct Deserializer<'de, R: Readable<'de>> {
    reader: R,
    _phantom: PhantomData<&'de ()>,
}

#[expect(unused_variables, reason = "WIP")]
impl<'de, R: Readable<'de>> DeserializerTrait<'de> for &mut Deserializer<'de, R> {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_i128<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_u128<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_f64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!();
    }

    fn is_human_readable(&self) -> bool { true }
}

// -------------------------------------------------------------------------------------------------

/// Deserialize the given value from a reader, borrowing data where possible.
///
/// # Errors
///
/// Deserialization can fail if `T`'s implementation of [`Deserialize`] decides
/// to fail.
#[inline]
pub fn from_reader<'de, R: Readable<'de>, T: Deserialize<'de>>(reader: R) -> Result<T, DeError> {
    T::deserialize(&mut Deserializer { reader, _phantom: PhantomData })
}

/// Deserialize the given value from a [`&[u8]`].
///
/// # Errors
///
/// Deserialization can fail if `T`'s implementation of [`Deserialize`] decides
/// to fail.
#[inline]
pub fn from_slice<'de, T: Deserialize<'de>>(slice: &'de [u8]) -> Result<T, DeError> {
    match simdutf8::basic::from_utf8(slice) {
        Ok(str) => from_str::<T>(str),
        Err(_) => Err(DeError::Utf8Error),
    }
}

/// Deserialize the given value from a [`&str`].
///
/// # Errors
///
/// Deserialization can fail if `T`'s implementation of [`Deserialize`] decides
/// to fail.
#[inline]
pub fn from_str<'de, T: Deserialize<'de>>(str: &'de str) -> Result<T, DeError> {
    T::deserialize(&mut Deserializer { reader: str.chars(), _phantom: PhantomData })
}

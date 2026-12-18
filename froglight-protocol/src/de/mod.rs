//! TODO

use core::marker::PhantomData;

use serde_core::{
    Deserialize, Deserializer as DeserializerTrait,
    de::{DeserializeOwned, Visitor},
};

mod container;
use container::{EnumDeserializer, MapDeserializer, SeqDeserializer};

mod error;
pub use error::DeError;

pub mod varint;

mod read;
pub use read::Readable;

use crate::varint::VarIntType;

struct Deserializer<'de, R: Readable<'de>> {
    reader: R,
    _phantom: PhantomData<&'de ()>,
}

#[expect(unused_variables, reason = "WIP")]
impl<'de, R: Readable<'de>> DeserializerTrait<'de> for &mut Deserializer<'de, R> {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        trace_ext!("Deserialize `any`");
        Err(<Self::Error as serde_core::de::Error>::custom("data type must be specified"))
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let v = self.reader.read_byte()?;
        trace_ext!("Deserialize `bool`: {v}");
        match v {
            0 => visitor.visit_bool(false),
            1 => visitor.visit_bool(true),
            _ => Err(DeError::InvalidBool(v)),
        }
    }

    #[expect(clippy::cast_possible_wrap, reason = "Expected behavior")]
    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let v = self.reader.read_byte()? as i8;
        trace_ext!("Deserialize `i8`: {v}");
        visitor.visit_i8(v)
    }

    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 2];
        self.reader.read_bytes(&mut buf)?;

        let v = i16::from_be_bytes(buf);
        trace_ext!("Deserialize `i16`: {v}");
        visitor.visit_i16(v)
    }

    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 4];
        self.reader.read_bytes(&mut buf)?;

        let v = i32::from_be_bytes(buf);
        trace_ext!("Deserialize `i32`: {v}");
        visitor.visit_i32(v)
    }

    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 8];
        self.reader.read_bytes(&mut buf)?;

        let v = i64::from_be_bytes(buf);
        trace_ext!("Deserialize `i64`: {v}");
        visitor.visit_i64(v)
    }

    fn deserialize_i128<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 16];
        self.reader.read_bytes(&mut buf)?;

        let v = i128::from_be_bytes(buf);
        trace_ext!("Deserialize `i128`: {v}");
        visitor.visit_i128(v)
    }

    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let v = self.reader.read_byte()?;
        trace_ext!("Deserialize `u8`: {v}");
        visitor.visit_u8(v)
    }

    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 2];
        self.reader.read_bytes(&mut buf)?;

        let v = u16::from_be_bytes(buf);
        trace_ext!("Deserialize `u16`: {v}");
        visitor.visit_u16(v)
    }

    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 4];
        self.reader.read_bytes(&mut buf)?;

        let v = u32::from_be_bytes(buf);
        trace_ext!("Deserialize `u32`: {v}");
        visitor.visit_u32(v)
    }

    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 8];
        self.reader.read_bytes(&mut buf)?;

        let v = u64::from_be_bytes(buf);
        trace_ext!("Deserialize `u64`: {v}");
        visitor.visit_u64(v)
    }

    fn deserialize_u128<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 16];
        self.reader.read_bytes(&mut buf)?;

        let v = u128::from_be_bytes(buf);
        trace_ext!("Deserialize `u128`: {v}");
        visitor.visit_u128(v)
    }

    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 4];
        self.reader.read_bytes(&mut buf)?;

        let v = f32::from_be_bytes(buf);
        trace_ext!("Deserialize `f32`: {v}");
        visitor.visit_f32(v)
    }

    fn deserialize_f64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let mut buf = [0u8; 8];
        self.reader.read_bytes(&mut buf)?;

        let v = f64::from_be_bytes(buf);
        trace_ext!("Deserialize `f64`: {v}");
        visitor.visit_f64(v)
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        trace_ext!("Deserialize `char`");
        Err(<Self::Error as serde_core::de::Error>::custom("char deserialization is not supported"))
    }

    #[expect(clippy::cast_possible_truncation, reason = "TODO")]
    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let len = self.deserialize_varint::<u64>()?;
        let str = self.reader.take_bytes(len as usize)?;
        let str = simdutf8::basic::from_utf8(str)?;
        trace_ext!("Deserialize `str`: {str:?}");
        visitor.visit_borrowed_str(str)
    }

    #[expect(clippy::cast_possible_truncation, reason = "TODO")]
    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let len = self.deserialize_varint::<u64>()?;
        let str = self.reader.take_bytes(len as usize)?;
        let str = simdutf8::basic::from_utf8(str)?;
        trace_ext!("Deserialize `String`: {str:?}");
        visitor.visit_borrowed_str(str)
    }

    #[expect(clippy::cast_possible_truncation, reason = "TODO")]
    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let len = self.deserialize_varint::<u64>()?;
        let bytes = self.reader.take_bytes(len as usize)?;
        trace_ext!("Deserialize `[u8]`: {bytes:?}");
        visitor.visit_borrowed_bytes(bytes)
    }

    #[expect(clippy::cast_possible_truncation, reason = "TODO")]
    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let len = self.deserialize_varint::<u64>()?;
        let bytes = self.reader.take_bytes(len as usize)?;
        trace_ext!("Deserialize `Vec<u8>`: {bytes:?}");
        visitor.visit_borrowed_bytes(bytes)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let v = self.reader.read_byte()?;
        trace_ext!("Deserialize `Option`: {v}");
        match v {
            0 => visitor.visit_none(),
            1 => visitor.visit_some(self),
            _ => Err(DeError::InvalidBool(v)),
        }
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        trace_ext!("Deserialize `()`");
        visitor.visit_unit()
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        trace_ext!("Deserialize Unit `{name}`");
        visitor.visit_unit()
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        trace_ext!("Deserialize NewType `{name}`");
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        trace_ext!("Deserialize Struct `{name}`: {}", fields.len());
        self.deserialize_tuple(fields.len(), visitor)
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        trace_ext!("Deserialize Tuple: {len}");
        visitor.visit_seq(SeqDeserializer::new(self, Some(len)))
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        trace_ext!("Deserialize Tuple `{name}`: {len}");
        self.deserialize_tuple(len, visitor)
    }

    #[expect(clippy::cast_possible_truncation, reason = "TODO")]
    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let len = self.deserialize_varint::<u64>()?;
        trace_ext!("Deserialize Sequence: {len}");
        visitor.visit_seq(SeqDeserializer::new(self, Some(len as usize)))
    }

    #[expect(clippy::cast_possible_truncation, reason = "TODO")]
    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        let len = self.deserialize_varint::<u64>()?;
        trace_ext!("Deserialize Map: {len}");
        visitor.visit_map(MapDeserializer::new(self, Some(len as usize)))
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        let index = self.deserialize_varint::<u64>()?;

        #[cfg(feature = "tracing_ext")]
        #[allow(clippy::cast_possible_truncation, reason = "TODO")]
        if let Some(variant) = variants.get(index as usize) {
            trace_ext!("Deserialize Enum `{name}::{variant}`");
        } else {
            trace_ext!("Deserialize Enum `{name}::UNKNOWN` ({index})");
        }

        visitor.visit_enum(EnumDeserializer::new(self, index))
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!()
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!()
    }

    // It is if you stare long enough...
    fn is_human_readable(&self) -> bool { false }
}

impl<'de, R: Readable<'de>> Deserializer<'de, R> {
    /// Hint that the Deserialize type is expecting a variable-length integer.
    fn deserialize_varint<T: VarIntType>(&mut self) -> Result<T, DeError> {
        let var = T::decode_from(&mut self.reader)?;
        trace_ext!("Deserialize `Var<{}>`: {var:?}", core::any::type_name::<T>());
        Ok(var)
    }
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

/// Deserialize the given value from a reader.
///
/// # Errors
///
/// Deserialization can fail if `T`'s implementation of [`Deserialize`] decides
/// to fail.
#[inline]
pub fn from_reader_owned<'de, R: Readable<'de>, T: DeserializeOwned>(
    reader: R,
) -> Result<T, DeError> {
    T::deserialize(&mut Deserializer { reader, _phantom: PhantomData })
}

/// Deserialize the given value from a [`&[u8]`], borrowing data where possible.
///
/// # Errors
///
/// Deserialization can fail if `T`'s implementation of [`Deserialize`] decides
/// to fail.
#[inline]
pub fn from_slice<'de, T: Deserialize<'de>>(slice: &'de [u8]) -> Result<T, DeError> {
    T::deserialize(&mut Deserializer { reader: slice, _phantom: PhantomData })
}

/// Deserialize the given value from a reader.
///
/// # Errors
///
/// Deserialization can fail if `T`'s implementation of [`Deserialize`] decides
/// to fail.
#[inline]
pub fn from_slice_owned<T: DeserializeOwned>(slice: &[u8]) -> Result<T, DeError> {
    T::deserialize(&mut Deserializer { reader: slice, _phantom: PhantomData })
}

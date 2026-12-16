//! TODO

use serde_core::{
    Serialize,
    ser::{Error, Serializer as SerializerTrait},
};

mod container;
use container::{EnumSerializer, MapSerializer, SeqSerializer, StructSerializer};

mod error;
pub use error::SerError;

pub mod varint;

mod write;
pub use write::Writable;

use crate::varint::VarIntType;

struct Serializer<W: Writable> {
    writer: W,
}

#[allow(unused_variables, reason = "Used for extended tracing")]
impl<'a, W: Writable> SerializerTrait for &'a mut Serializer<W> {
    type Error = SerError;
    type Ok = usize;
    type SerializeMap = MapSerializer<'a, W>;
    type SerializeSeq = SeqSerializer<'a, W>;
    type SerializeStruct = StructSerializer<'a, W>;
    type SerializeStructVariant = EnumSerializer<'a, W>;
    type SerializeTuple = SeqSerializer<'a, W>;
    type SerializeTupleStruct = StructSerializer<'a, W>;
    type SerializeTupleVariant = EnumSerializer<'a, W>;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `bool`: {v}");
        self.writer.write_byte(u8::from(v))
    }

    #[expect(clippy::cast_sign_loss, reason = "Expected behavior")]
    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i8`: {v}");
        self.writer.write_byte(v as u8)
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i16`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i32`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i64`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_i128(self, v: i128) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i128`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u8`: {v}");
        self.writer.write_byte(v)
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u16`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u32`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u64`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_u128(self, v: u128) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u128`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `f32`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `f64`: {v}");
        self.writer.write_bytes(&v.to_be_bytes())
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `char`: {v:?}");
        Err(Self::Error::custom("char serialization is not supported"))
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `str`: {v:?}");
        let mut total = self.serialize_varint(v.len() as u64)?;
        total += self.serialize_bytes_unsized(v.as_bytes())?;
        Ok(total)
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `[u8]`: {v:?}");
        let mut total = self.serialize_varint(v.len() as u64)?;
        total += self.serialize_bytes_unsized(v)?;
        Ok(total)
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `Option::None`");
        self.serialize_bool(false)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `Option::Some`");
        let mut total = self.serialize_bool(true)?;
        total += value.serialize(self)?;
        Ok(total)
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize Unit `()`");
        Ok(0)
    }

    fn serialize_unit_struct(self, name: &'static str) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize Unit `{name}`");
        Ok(0)
    }

    fn serialize_unit_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize Unit Variant `{name}::{variant}`");
        self.serialize_varint(variant_index)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize NewType `{name}`");
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize NewType `{name}::{variant}`");
        let base = self.serialize_varint(u64::from(variant_index))?;
        let total = value.serialize(self)?;
        Ok(base + total)
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        trace_ext!("Serialize Sequence: {len:?}");

        let mut base = 0;
        if let Some(len) = len {
            base += self.serialize_varint(len as u64)?;
        }

        let mut ser = SeqSerializer::new(self);
        ser.add_total(base);
        Ok(ser)
    }

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        trace_ext!("Serialize Tuple: {len}");

        Ok(SeqSerializer::new(self))
    }

    fn serialize_tuple_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        trace_ext!("Serialize Tuple `{name}`: {len}");

        Ok(StructSerializer::new(name, self))
    }

    fn serialize_tuple_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        trace_ext!("Serialize Tuple `{name}::{variant}`: {len}");
        let base = self.serialize_varint(u64::from(variant_index))?;

        let mut ser = EnumSerializer::new(name, variant, self);
        ser.add_total(base);
        Ok(ser)
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        trace_ext!("Serialize Map: {len:?}");

        let mut base = 0;
        if let Some(len) = len {
            base += self.serialize_varint(len as u64)?;
        }

        let mut ser = MapSerializer::new(self, len);
        ser.add_total(base);
        Ok(ser)
    }

    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        trace_ext!("Serialize Struct `{name}`: {len}");
        Ok(StructSerializer::new(name, self))
    }

    fn serialize_struct_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        trace_ext!("Serialize Variant `{name}::{variant}`: {len}");
        let base = self.serialize_varint(u64::from(variant_index))?;

        let mut ser = EnumSerializer::new(name, variant, self);
        ser.add_total(base);
        Ok(ser)
    }

    #[cfg(not(any(feature = "std", feature = "alloc")))]
    fn collect_str<T: core::fmt::Display + ?Sized>(
        self,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        Err(Self::Error::custom("cannot collect_str without `std` or `alloc`"))
    }

    // It is if you stare long enough...
    fn is_human_readable(&self) -> bool { false }
}

impl<W: Writable> Serializer<W> {
    /// Serialize a slice of bytes without writing the length prefix.
    #[inline]
    fn serialize_bytes_unsized(&mut self, bytes: &[u8]) -> Result<usize, SerError> {
        self.writer.write_bytes(bytes)
    }

    /// Serialize a variable-length integer.
    #[inline]
    fn serialize_varint<T: VarIntType>(&mut self, val: T) -> Result<usize, SerError> {
        trace_ext!("Serialize `Var<{}>`: {val:?}", core::any::type_name::<T>());
        T::encode_into(val, &mut self.writer)
    }
}

// -------------------------------------------------------------------------------------------------

/// Serialize the given value into a writer.
///
/// # Errors
///
/// Serialization can fail if `T`'s implementation of [`Serialize`] decides to
/// fail.
#[inline]
pub fn to_writer<W: Writable, T: Serialize + ?Sized>(
    writer: W,
    value: &T,
) -> Result<usize, SerError> {
    value.serialize(&mut Serializer { writer })
}

/// Serialize the given value into a [`Vec`].
///
/// # Errors
///
/// Serialization can fail if `T`'s implementation of [`Serialize`] decides to
/// fail.
#[inline]
#[cfg(feature = "alloc")]
pub fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<alloc::vec::Vec<u8>, SerError> {
    let mut vec = alloc::vec::Vec::new();
    to_writer(&mut vec, value)?;
    Ok(vec)
}

//! TODO
#![expect(unused, reason = "WIP")]

use alloc::{string::String, vec::Vec};

use serde_core::{Serialize, ser::Serializer as SerializerTrait};

mod container;
use container::{EnumSerializer, MapSerializer, SeqSerializer, StructSerializer};

mod error;
pub use error::SerError;

mod write;
pub use write::Writable;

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

        todo!();
    }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i8`: {v}");

        todo!();
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i16`: {v}");

        todo!();
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i32`: {v}");

        todo!();
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i64`: {v}");

        todo!();
    }

    fn serialize_i128(self, v: i128) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `i128`: {v}");

        todo!();
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u8`: {v}");

        todo!();
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u16`: {v}");

        todo!();
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u32`: {v}");

        todo!();
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u64`: {v}");

        todo!();
    }

    fn serialize_u128(self, v: u128) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `u128`: {v}");

        todo!();
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `f32`: {v}");

        todo!();
    }

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `f64`: {v}");

        todo!();
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `char`: {v:?}");

        todo!();
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `str`: {v:?}");

        todo!();
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `[u8]`: {v:?}");

        todo!();
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `Option::None`");

        todo!();
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize `Option::Some`");

        todo!();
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

        todo!();
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize NewType `{name}`");

        todo!();
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        trace_ext!("Serialize NewType `{name}::{variant}`");

        todo!();
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        trace_ext!("Serialize Sequence: {len:?}");

        todo!();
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

        Ok(EnumSerializer::new(name, variant, self))
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        trace_ext!("Serialize Map: {len:?}");

        Ok(MapSerializer::new(self, len))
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

        Ok(EnumSerializer::new(name, variant, self))
    }

    fn is_human_readable(&self) -> bool { true }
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

/// Serialize the given value into a [`String`].
///
/// # Errors
///
/// Serialization can fail if `T`'s implementation of [`Serialize`] decides to
/// fail.
#[inline]
pub fn to_string<T: Serialize + ?Sized>(value: &T) -> Result<String, SerError> {
    let mut str = String::new();
    to_writer(crate::ser::write::StringWriter(&mut str), value)?;
    Ok(str)
}

/// Serialize the given value into a [`Vec`].
///
/// # Errors
///
/// Serialization can fail if `T`'s implementation of [`Serialize`] decides to
/// fail.
#[inline]
pub fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, SerError> {
    to_string::<T>(value).map(String::into_bytes)
}

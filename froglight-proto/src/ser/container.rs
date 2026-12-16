#![allow(unused_variables, reason = "Used for extended tracing")]
#![expect(dead_code, reason = "Helper functions may not be used")]

use serde_core::{
    Serialize,
    ser::{
        Error, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
        SerializeTupleStruct, SerializeTupleVariant,
    },
};

use crate::ser::{SerError, Serializer, Writable};

pub(super) struct StructSerializer<'a, W: Writable> {
    name: &'static str,
    ser: &'a mut Serializer<W>,
    total: usize,
}

impl<W: Writable> SerializeStruct for StructSerializer<'_, W> {
    type Error = SerError;
    type Ok = usize;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), SerError> {
        trace_ext!(target: "froglight_proto::ser", "Serialize `{}` field `{key}`", self.name);
        self.total += value.serialize(&mut *self.ser)?;
        Ok(())
    }

    fn end(self) -> Result<usize, SerError> {
        trace_ext!(target: "froglight_proto::ser", "Finish Struct `{}`", self.name);
        Ok(self.total)
    }
}

impl<W: Writable> SerializeTupleStruct for StructSerializer<'_, W> {
    type Error = SerError;
    type Ok = usize;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Self::Error> {
        self.total += value.serialize(&mut *self.ser)?;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> { Ok(self.total) }
}

impl<'a, W: Writable> StructSerializer<'a, W> {
    /// Create a new [`StructSerializer`] instance.
    #[inline]
    #[must_use]
    pub(super) const fn new(name: &'static str, ser: &'a mut Serializer<W>) -> Self {
        Self { name, ser, total: 0 }
    }

    /// Get the name of the struct being serialized.
    #[inline]
    #[must_use]
    pub(super) const fn name(&self) -> &'static str { self.name }

    /// Get the total number of bytes written.
    #[inline]
    #[must_use]
    pub(super) const fn total(&self) -> usize { self.total }

    /// Add to the total number of bytes written.
    #[inline]
    pub(super) const fn add_total(&mut self, total: usize) { self.total += total; }
}

// -------------------------------------------------------------------------------------------------

pub(super) struct EnumSerializer<'a, W: Writable> {
    name: &'static str,
    variant: &'static str,
    ser: &'a mut Serializer<W>,
    total: usize,
}

impl<W: Writable> SerializeStructVariant for EnumSerializer<'_, W> {
    type Error = SerError;
    type Ok = usize;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), SerError> {
        trace_ext!(target: "froglight_proto::ser", "Serialize `{}::{}` field `{key}`", self.name, self.variant);
        self.total += value.serialize(&mut *self.ser)?;
        Ok(())
    }

    fn skip_field(&mut self, key: &'static str) -> Result<(), Self::Error> {
        trace_ext!(target: "froglight_proto::ser", "Skip `{}::{}` field `{key}`", self.name, self.variant);
        Ok(())
    }

    fn end(self) -> Result<usize, SerError> {
        trace_ext!(target: "froglight_proto::ser", "Finish Enum `{}::{}`", self.name, self.variant);
        Ok(self.total)
    }
}

impl<W: Writable> SerializeTupleVariant for EnumSerializer<'_, W> {
    type Error = SerError;
    type Ok = usize;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Self::Error> {
        self.total += value.serialize(&mut *self.ser)?;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> { Ok(self.total) }
}

impl<'a, W: Writable> EnumSerializer<'a, W> {
    /// Create a new [`EnumSerializer`] instance.
    #[inline]
    #[must_use]
    pub(super) const fn new(
        name: &'static str,
        variant: &'static str,
        ser: &'a mut Serializer<W>,
    ) -> Self {
        Self { name, variant, ser, total: 0 }
    }

    /// Get the name of the enum being serialized.
    #[inline]
    #[must_use]
    pub(super) const fn name(&self) -> &'static str { self.name }

    /// Get the name of the variant being serialized.
    #[inline]
    #[must_use]
    pub(super) const fn variant(&self) -> &'static str { self.variant }

    /// Get the total number of bytes written.
    #[inline]
    #[must_use]
    pub(super) const fn total(&self) -> usize { self.total }

    /// Add to the total number of bytes written.
    #[inline]
    pub(super) const fn add_total(&mut self, total: usize) { self.total += total; }
}

// -------------------------------------------------------------------------------------------------

pub(super) struct SeqSerializer<'a, W: Writable> {
    ser: &'a mut Serializer<W>,
    total: usize,
}

impl<W: Writable> SerializeSeq for SeqSerializer<'_, W> {
    type Error = SerError;
    type Ok = usize;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Self::Error> {
        self.total += v.serialize(&mut *self.ser)?;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> { Ok(self.total) }
}

impl<W: Writable> SerializeTuple for SeqSerializer<'_, W> {
    type Error = SerError;
    type Ok = usize;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Self::Error> {
        self.total += value.serialize(&mut *self.ser)?;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> { Ok(self.total) }
}

impl<'a, W: Writable> SeqSerializer<'a, W> {
    /// Create a new [`SeqSerializer`] instance.
    #[inline]
    #[must_use]
    pub(super) const fn new(ser: &'a mut Serializer<W>) -> Self { Self { ser, total: 0 } }

    /// Get the total number of bytes written.
    #[inline]
    #[must_use]
    pub(super) const fn total(&self) -> usize { self.total }

    /// Add to the total number of bytes written.
    #[inline]
    pub(super) const fn add_total(&mut self, total: usize) { self.total += total; }
}

// -------------------------------------------------------------------------------------------------

pub(super) struct MapSerializer<'a, W: Writable> {
    ser: &'a mut Serializer<W>,
    state: bool,
    len: Option<usize>,
    index: usize,
    total: usize,
}

impl<W: Writable> SerializeMap for MapSerializer<'_, W> {
    type Error = SerError;
    type Ok = usize;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Self::Error> {
        if self.state {
            return Err(<SerError as Error>::custom("cannot serialize two keys in a row"));
        }
        self.state = true;

        self.total += key.serialize(&mut *self.ser)?;
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Self::Error> {
        if !self.state {
            return Err(<SerError as Error>::custom("cannot serialize two values in a row"));
        }
        self.state = false;

        self.total += value.serialize(&mut *self.ser)?;
        self.index += 1;
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> { Ok(self.total) }
}

impl<'a, W: Writable> MapSerializer<'a, W> {
    /// Create a new [`MapSerializer`] instance.
    #[inline]
    #[must_use]
    pub(super) const fn new(ser: &'a mut Serializer<W>, len: Option<usize>) -> Self {
        Self { ser, state: false, len, index: 0, total: 0 }
    }

    /// Get the current index of the map being serialized.
    #[inline]
    #[must_use]
    pub(super) const fn index(&self) -> usize { self.index }

    /// Get the length of the map being serialized.
    #[inline]
    #[must_use]
    pub(super) const fn len(&self) -> Option<usize> { self.len }

    /// Get the total number of bytes written.
    #[inline]
    #[must_use]
    pub(super) const fn total(&self) -> usize { self.total }

    /// Add to the total number of bytes written.
    #[inline]
    pub(super) const fn add_total(&mut self, total: usize) { self.total += total; }
}

#![expect(dead_code, reason = "Helper functions may not be used")]

use serde_core::de::{
    DeserializeSeed, Deserializer as DeserializerTrait, EnumAccess, Error, MapAccess, SeqAccess,
    VariantAccess, Visitor, value::U64Deserializer,
};

use crate::de::{DeError, Deserializer, Readable};

pub(super) struct EnumDeserializer<'a, 'de, R: Readable<'de>> {
    de: &'a mut Deserializer<'de, R>,
    index: u64,
}

impl<'de, R: Readable<'de>> EnumAccess<'de> for EnumDeserializer<'_, 'de, R> {
    type Error = DeError;
    type Variant = Self;

    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, Self::Variant), Self::Error> {
        seed.deserialize(U64Deserializer::new(self.index)).map(|v| (v, self))
    }
}

impl<'de, R: Readable<'de>> VariantAccess<'de> for EnumDeserializer<'_, 'de, R> {
    type Error = DeError;

    fn unit_variant(self) -> Result<(), Self::Error> {
        trace_ext!(target: "froglight_proto::de", "Deserializing Unit Variant");
        Ok(())
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(
        self,
        seed: T,
    ) -> Result<T::Value, Self::Error> {
        trace_ext!(target: "froglight_proto::de", "Deserializing NewType Variant");
        seed.deserialize(&mut *self.de)
    }

    fn tuple_variant<V: Visitor<'de>>(
        self,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        trace_ext!(target: "froglight_proto::de", "Deserializing Tuple Variant: {len}");
        self.de.deserialize_tuple(len, visitor)
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        trace_ext!(target: "froglight_proto::de", "Deserializing Struct Variant");
        self.de.deserialize_tuple(fields.len(), visitor)
    }
}

impl<'a, 'de, R: Readable<'de>> EnumDeserializer<'a, 'de, R> {
    /// Create a new [`EnumDeserializer`] instance.
    #[inline]
    #[must_use]
    pub(super) const fn new(de: &'a mut Deserializer<'de, R>, index: u64) -> Self {
        Self { de, index }
    }

    /// Get the index of the enum variant.
    #[inline]
    #[must_use]
    pub(super) const fn index(&self) -> u64 { self.index }
}

// -------------------------------------------------------------------------------------------------

pub(super) struct SeqDeserializer<'a, 'de, R: Readable<'de>> {
    de: &'a mut Deserializer<'de, R>,
    size: Option<usize>,
    index: usize,
}

impl<'de, R: Readable<'de>> SeqAccess<'de> for SeqDeserializer<'_, 'de, R> {
    type Error = DeError;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Self::Error> {
        if self.size.is_some_and(|size| self.index >= size) {
            Ok(None)
        } else {
            self.index += 1;
            seed.deserialize(&mut *self.de).map(Some)
        }
    }
}

impl<'a, 'de, R: Readable<'de>> SeqDeserializer<'a, 'de, R> {
    /// Create a new [`SeqSerializer`] instance.
    #[inline]
    #[must_use]
    pub(super) const fn new(de: &'a mut Deserializer<'de, R>, size: Option<usize>) -> Self {
        Self { de, size, index: 0 }
    }

    /// Get the size of the sequence, if known.
    #[inline]
    #[must_use]
    pub(super) const fn size(&self) -> Option<usize> { self.size }

    /// Get the current index of the sequence.
    #[inline]
    #[must_use]
    pub(super) const fn index(&self) -> usize { self.index }
}

// -------------------------------------------------------------------------------------------------

pub(super) struct MapDeserializer<'a, 'de, R: Readable<'de>> {
    de: &'a mut Deserializer<'de, R>,
    state: bool,
    size: Option<usize>,
    index: usize,
}

impl<'de, R: Readable<'de>> MapAccess<'de> for MapDeserializer<'_, 'de, R> {
    type Error = DeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        if self.size.is_some_and(|size| self.index >= size) {
            return Ok(None);
        } else if self.state {
            return Err(<DeError as Error>::custom("cannot deserialize two keys in a row"));
        }

        self.state = true;
        seed.deserialize(&mut *self.de).map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        if self.size.is_some_and(|size| self.index >= size) {
            return Err(<DeError as Error>::custom("cannot deserialize value from empty map"));
        } else if !self.state {
            return Err(<DeError as Error>::custom("cannot deserialize two values in a row"));
        }

        self.index += 1;
        self.state = false;
        seed.deserialize(&mut *self.de)
    }
}

impl<'a, 'de, R: Readable<'de>> MapDeserializer<'a, 'de, R> {
    /// Create a new [`MapDeserializer`] instance.
    #[inline]
    #[must_use]
    pub(super) const fn new(de: &'a mut Deserializer<'de, R>, size: Option<usize>) -> Self {
        Self { de, state: false, size, index: 0 }
    }

    /// Get the size of the map, if known.
    #[inline]
    #[must_use]
    pub(super) const fn size(&self) -> Option<usize> { self.size }

    /// Get the current index of the map.
    #[inline]
    #[must_use]
    pub(super) const fn index(&self) -> usize { self.index }
}

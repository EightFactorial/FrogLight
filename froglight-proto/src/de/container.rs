#![expect(dead_code, reason = "Helper functions may not be used")]

use serde_core::de::{DeserializeSeed, SeqAccess};

use crate::de::{DeError, Deserializer, Readable};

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

//! TODO

use crate::{biome::Biome, prelude::BiomeVersion};

/// A unique identifier for a biome, relative to all other biomes in the same
/// version.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, Eq, PartialOrd, Ord, Hash)]
pub struct GlobalBiomeId(u32);

impl GlobalBiomeId {
    /// Create a new [`GlobalBiomeId`].
    #[inline]
    #[must_use]
    pub const fn new(id: u32) -> Self { GlobalBiomeId(id) }

    /// Try to convert this [`GlobalBiomeId`] into a [`Biome`].
    ///
    /// See [`BlockStorage::get_biome_by_id`](crate::storage::BiomeStorage::get_biome_by_id).
    #[inline]
    #[must_use]
    pub fn try_into_block<V: BiomeVersion>(self) -> Option<Biome> {
        V::biomes().get_biome_by_id(self)
    }

    /// Get the inner [`u32`] value.
    #[inline]
    #[must_use]
    pub const fn into_inner(self) -> u32 { self.0 }

    /// Get the inner [`usize`] value.
    #[inline]
    #[must_use]
    pub const fn into_usize(self) -> usize { self.0 as usize }
}

impl<T: Into<u32>> From<T> for GlobalBiomeId {
    #[inline]
    fn from(value: T) -> Self { GlobalBiomeId(value.into()) }
}
impl From<Biome> for GlobalBiomeId {
    #[inline]
    fn from(value: Biome) -> Self { value.global_id() }
}

impl<T: PartialEq<u32>> PartialEq<T> for GlobalBiomeId {
    #[inline]
    fn eq(&self, other: &T) -> bool { other.eq(&self.0) }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl serde_core::Serialize for GlobalBiomeId {
    #[inline]
    fn serialize<S: serde_core::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        serde_core::Serialize::serialize(&self.0, ser)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde_core::Deserialize<'de> for GlobalBiomeId {
    #[inline]
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        serde_core::Deserialize::deserialize(de).map(GlobalBiomeId)
    }
}

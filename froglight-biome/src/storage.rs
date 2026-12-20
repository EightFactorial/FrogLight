//! TODO

use core::any::TypeId;

use crate::{
    biome::{Biome, BiomeMetadata},
    state::GlobalBiomeId,
    version::BiomeVersion,
};

/// A container for biome data storage.
#[derive(Debug, Clone)]
pub struct BiomeStorage {
    version: TypeId,
    ident_fn: fn(&str) -> Option<&'static BiomeMetadata>,
    metadata: &'static [BiomeMetadata],
}

impl BiomeStorage {
    /// Build a new [`BiomeStorage`] for the given [`BiomeVersion`].
    #[must_use]
    pub const fn build<V: BiomeVersion>(metadata: &'static [BiomeMetadata]) -> Self {
        Self { version: TypeId::of::<V>(), ident_fn: V::resolve_biome_identifier, metadata }
    }

    /// Get the [`Biome`] for a given [`GlobalBiomeId`].
    #[must_use]
    pub const fn get_biome_by_id(&self, id: GlobalBiomeId) -> Option<Biome> {
        if id.into_usize() < self.metadata.len() {
            Some(Biome::new_from(&self.metadata[id.into_usize()]))
        } else {
            None
        }
    }

    /// Get the [`Biome`] for a given [`Identifier`].
    #[must_use]
    pub fn get_biome_by_identifier(&self, identifier: &str) -> Option<Biome> {
        (self.ident_fn)(identifier).map(Biome::new_from)
    }

    /// Get the metadata of this [`BiomeStorage`].
    #[inline]
    #[must_use]
    pub const fn metadata(&self) -> &'static [BiomeMetadata] { self.metadata }

    /// Get the [`TypeId`] of the [`Version`] this storage is for.
    #[inline]
    #[must_use]
    pub const fn version_ty(&self) -> TypeId { self.version }
}

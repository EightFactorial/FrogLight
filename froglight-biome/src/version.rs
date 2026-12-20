//! TODO

use froglight_common::prelude::*;

use crate::{biome::BiomeMetadata, storage::BiomeStorage};

/// A [`BiomeStorage`] for a [`Version`].
pub trait BiomeVersion: Version {
    /// The [`BiomeStorage`] for this [`Version`].
    const BIOMES: &'static BiomeStorage;

    /// Get the [`BiomeStorage`] for this [`Version`].
    #[inline]
    #[must_use]
    fn biomes() -> &'static BiomeStorage { Self::BIOMES }

    /// Resolve a [`BiomeMetadata`] from it's [`Identifier`].
    #[must_use]
    fn resolve_biome_identifier(ident: &str) -> Option<&'static BiomeMetadata>;
}

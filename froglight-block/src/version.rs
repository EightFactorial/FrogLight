//! TODO

use froglight_common::prelude::*;

use crate::{block::BlockMetadata, storage::BlockStorage};

/// A [`BlockStorage`] for a [`Version`].
pub trait BlockVersion: Version {
    /// The [`BlockStorage`] for this [`Version`].
    const BLOCKS: &'static BlockStorage;

    /// Get the [`BlockStorage`] for this [`Version`].
    #[inline]
    #[must_use]
    fn blocks() -> &'static BlockStorage { Self::BLOCKS }

    /// Resolve a [`BlockMetadata`] it's [`Identifier`].
    #[must_use]
    fn resolve_block_identifier(ident: &str) -> Option<&'static BlockMetadata>;
}

//! TODO

use froglight_common::prelude::*;
pub use froglight_common::types::*;
pub use froglight_registry_template::version_implement;

use crate::{block::BlockMetadata, storage::BlockStorage};

/// A [`BlockStorage`] for a [`Version`].
pub trait BlockVersion: Version {
    /// The [`BlockStorage`] for this [`Version`].
    const BLOCKS: &'static BlockStorage;

    /// Get the [`BlockStorage`] for this [`Version`].
    #[inline]
    #[must_use]
    fn blocks() -> &'static BlockStorage { Self::BLOCKS }

    /// Resolve a [`BlockMetadata`] it's [`Ident`].
    #[must_use]
    fn resolve_block_identifier(ident: &Ident) -> Option<&'static BlockMetadata>;
}

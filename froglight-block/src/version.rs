//! TODO

use froglight_common::prelude::*;
pub use froglight_common::types::*;
pub use froglight_registry_template::version_implement;

use crate::{block::BlockMetadata, storage::BlockStorage};

/// A [`BlockStorage`] for a [`Version`].
pub trait BlockVersion: Version {
    /// The [`BlockStorage`] for this [`Version`].
    const BLOCKS: &'static OnceLock<BlockStorage>;

    /// Get the [`BlockStorage`] for this [`Version`].
    #[inline]
    #[must_use]
    fn blocks() -> &'static BlockStorage { Self::BLOCKS.get_or_init(Self::new_blocks) }

    /// Create a new [`BlockStorage`] for this [`Version`].
    ///
    /// # Warning
    /// This will create a new [`BlockStorage`] each time it is called!
    ///
    /// Unless you are modifying the global, you should probably be using
    /// [`BlockVersion::blocks`]!
    #[must_use]
    fn new_blocks() -> BlockStorage;

    /// Resolve a [`BlockMetadata`] it's [`Ident`].
    #[must_use]
    fn resolve_block_identifier(ident: &Ident) -> Option<&'static BlockMetadata>;
}

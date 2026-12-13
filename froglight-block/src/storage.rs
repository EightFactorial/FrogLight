//! TODO

use core::any::TypeId;

use froglight_common::prelude::*;

use crate::{
    block::{Block, BlockMetadata},
    prelude::BlockVersion,
    state::{GlobalBlockId, GlobalStateId},
};

/// A container for block data storage.
#[derive(Debug, Clone)]
pub struct BlockStorage {
    version: TypeId,
    ident_fn: fn(&Ident) -> Option<&'static BlockMetadata>,
    indexes: &'static [GlobalBlockId],
    metadata: &'static [BlockMetadata],
}

impl BlockStorage {
    /// Build a new [`BlockStorage`] for the given [`BlockVersion`].
    ///
    /// # Panics
    ///
    /// Panics in if the slices are different lengths.
    #[must_use]
    pub const fn build<V: BlockVersion>(
        indexes: &'static [GlobalBlockId],
        metadata: &'static [BlockMetadata],
    ) -> Self {
        let mut index = 0;
        while index < indexes.len() {
            assert!(
                indexes[index].into_usize() < metadata.len(),
                "GlobalBlockId index out of bounds!"
            );
            index += 1;
        }

        Self {
            indexes,
            metadata,
            version: TypeId::of::<V>(),
            ident_fn: V::resolve_block_identifier,
        }
    }

    /// Get the default [`Block`] for a given [`GlobalBlockId`].
    ///
    /// # Note
    ///
    /// This is not the same as the [`GlobalStateId`]!
    ///
    /// This is the index of the [`BlockType`](crate::block::BlockType),
    /// determined by the order the blocks are stored in.
    ///
    /// This is typically used by the registry.
    #[must_use]
    pub const fn get_block_by_id(&self, id: GlobalBlockId) -> Option<Block> {
        if id.into_usize() < self.metadata.len() {
            let metadata = &self.metadata[id.into_usize()];
            Some(unsafe { Block::new_unchecked(metadata.state_default(), metadata) })
        } else {
            None
        }
    }

    /// Get the [`Block`] for a given [`GlobalStateId`].
    ///
    /// # Note
    ///
    /// This is typically used by the world.
    #[must_use]
    pub const fn get_block_by_state(&self, id: GlobalStateId) -> Option<Block> {
        let index = id.into_usize();
        if index <= self.indexes.len() {
            let index = self.indexes[index].into_usize();
            let metadata = &self.metadata[index];
            let relative = metadata.state_base().into_relative(id);
            Some(unsafe { Block::new_unchecked(relative, metadata) })
        } else {
            None
        }
    }

    /// Get the default [`Block`] for a given [`Identifier`].
    ///
    /// # Note
    ///
    /// This is typically used by the inventory and registry.
    #[must_use]
    pub fn get_block_by_identifier(&self, identifier: &Ident) -> Option<Block> {
        (self.ident_fn)(identifier)
            .and_then(|meta| Block::try_new_from_metadata(meta.state_default(), meta))
    }

    /// Get the [`BlockMetadata`] of this [`BlockStorage`].
    #[inline]
    #[must_use]
    pub const fn metadata(&self) -> &[BlockMetadata] { self.metadata }

    /// Get the [`TypeId`] of the [`Version`] this storage is for.
    #[inline]
    #[must_use]
    pub const fn version_ty(&self) -> TypeId { self.version }
}

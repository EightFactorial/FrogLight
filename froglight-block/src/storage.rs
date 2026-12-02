//! TODO

use core::any::TypeId;

use froglight_common::prelude::*;

use crate::{
    block::{Block, BlockMetadata},
    prelude::BlockVersion,
    state::{GlobalBlockId, GlobalStateId, RelativeStateId},
};

/// A container for block data storage.
#[derive(Debug, Clone)]
pub struct BlockStorage {
    version: TypeId,
    ident_fn: fn(&Ident) -> Option<&'static BlockMetadata>,
    indexes: &'static [GlobalStateId],
    metadata: &'static [&'static BlockMetadata],
}

impl BlockStorage {
    /// Build a new [`BlockStorage`] for the given [`BlockVersion`].
    ///
    /// # Safety
    ///
    /// The caller must ensure that all provided [`BlockMetadata`] is valid for
    /// this [`Version`], and has a matching entry per-[`GlobalStateId`].
    ///
    /// # Panics
    ///
    /// Panics in `debug` builds if the provided [`BlockMetadata`] is invalid.
    #[must_use]
    pub const unsafe fn build<V: BlockVersion>(
        indexes: &'static [GlobalStateId],
        metadata: &'static [&'static BlockMetadata],
    ) -> Self {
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
            self.get_block_by_state(self.indexes[id.into_usize()])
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
        if index >= self.metadata.len() {
            return None;
        }

        let metadata = self.metadata[index];
        let state = id.into_inner().saturating_sub(metadata.state_base().into_inner());
        #[expect(clippy::cast_possible_truncation, reason = "There can't be that many states")]
        let state = RelativeStateId::new(state as u16);

        Some(unsafe { Block::new_unchecked(state, metadata) })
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
    pub const fn metadata(&self) -> &[&'static BlockMetadata] { self.metadata }

    /// Get the [`TypeId`] of the [`Version`] this storage is for.
    #[inline]
    #[must_use]
    pub const fn version_ty(&self) -> TypeId { self.version }
}

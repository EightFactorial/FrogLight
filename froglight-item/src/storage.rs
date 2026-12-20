//! TODO

use core::any::TypeId;

use crate::{
    item::{Item, ItemMetadata},
    state::GlobalItemId,
    version::ItemVersion,
};

/// A container for item data storage.
#[derive(Debug, Clone)]
pub struct ItemStorage {
    version: TypeId,
    ident_fn: fn(&str) -> Option<&'static ItemMetadata>,
    metadata: &'static [ItemMetadata],
}

impl ItemStorage {
    /// Build a new [`ItemVersion`] for the given [`BiomeVersion`].
    #[must_use]
    pub const fn build<V: ItemVersion>(metadata: &'static [ItemMetadata]) -> Self {
        Self { version: TypeId::of::<V>(), ident_fn: V::resolve_item_identifier, metadata }
    }

    /// Get the [`Item`] for a given [`GlobalItemId`].
    #[must_use]
    pub fn get_biome_by_id(&self, id: GlobalItemId) -> Option<Item> {
        if id.into_usize() < self.metadata.len() {
            Some(Item::new_from(&self.metadata[id.into_usize()]))
        } else {
            None
        }
    }

    /// Get the [`Item`] for a given [`Identifier`].
    #[must_use]
    pub fn get_item_by_identifier(&self, identifier: &str) -> Option<Item> {
        (self.ident_fn)(identifier).map(Item::new_from)
    }

    /// Get the metadata of this [`BiomeStorage`].
    #[inline]
    #[must_use]
    pub const fn metadata(&self) -> &'static [ItemMetadata] { self.metadata }

    /// Get the [`TypeId`] of the [`Version`] this storage is for.
    #[inline]
    #[must_use]
    pub const fn version_ty(&self) -> TypeId { self.version }
}

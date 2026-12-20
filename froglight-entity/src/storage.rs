//! TODO

use core::any::TypeId;

use crate::{
    entity::{EntityBundle, EntityMetadata, GlobalEntityId},
    version::EntityVersion,
};

/// A container for entity data storage.
#[derive(Debug, Clone)]
pub struct EntityStorage {
    version: TypeId,
    ident_fn: fn(&str) -> Option<&'static EntityMetadata>,
    metadata: &'static [EntityMetadata],
}

impl EntityStorage {
    /// Build a new [`EntityStorage`] for the given [`EntityVersion`].
    #[must_use]
    pub const fn build<V: EntityVersion>(metadata: &'static [EntityMetadata]) -> Self {
        Self { version: TypeId::of::<V>(), ident_fn: V::resolve_entity_identifier, metadata }
    }

    /// Get the [`Entity`] for a given [`GlobalEntityId`].
    #[must_use]
    pub fn get_entity_by_id(&self, id: GlobalEntityId) -> Option<EntityBundle> {
        if id.into_usize() < self.metadata.len() {
            Some(EntityBundle::new_from(&self.metadata[id.into_usize()]))
        } else {
            None
        }
    }

    /// Get the [`Entity`] for a given [`Identifier`].
    #[must_use]
    pub fn get_entity_by_identifier(&self, identifier: &str) -> Option<EntityBundle> {
        (self.ident_fn)(identifier).map(EntityBundle::new_from)
    }

    /// Get the metadata of this [`EntityStorage`].
    #[inline]
    #[must_use]
    pub const fn metadata(&self) -> &'static [EntityMetadata] { self.metadata }

    /// Get the [`TypeId`] of the [`Version`] this storage is for.
    #[inline]
    #[must_use]
    pub const fn version_ty(&self) -> TypeId { self.version }
}

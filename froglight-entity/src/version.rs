//! TODO

use froglight_common::prelude::*;

use crate::{entity::EntityMetadata, storage::EntityStorage};

/// A [`Version`]'s associated entity data.
pub trait EntityVersion: Version {
    /// The [`EntityStorage`] for this [`Version`].
    const ENTITIES: &'static EntityStorage;

    /// Get the [`EntityStorage`] for this [`Version`].
    #[inline]
    #[must_use]
    fn entities() -> &'static EntityStorage { Self::ENTITIES }

    /// Resolve a [`EntityMetadata`] from it's [`Identifier`].
    #[must_use]
    fn resolve_entity_identifier(ident: &str) -> Option<&'static EntityMetadata>;

    // /// This [`Version`]'s deserializer for [`EntityDataType`]s
    // ///
    // /// Requires the `facet` feature to be enabled.
    // #[cfg(feature = "facet")]
    // const DATATYPE_DESERIALIZE: fn(&mut Reader) -> Result<EntityDataType,
    // ReaderError>; /// This [`Version`]'s serializer for [`EntityDataType`]s
    // ///
    // /// Requires the `facet` feature to be enabled.
    // #[cfg(feature = "facet")]
    // const DATATYPE_SERIALIZE: fn(&EntityDataType, &mut Writer) -> Result<(),
    // WriterError>;
}

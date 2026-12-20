//! TODO

use froglight_common::prelude::*;

use crate::{item::ItemMetadata, storage::ItemStorage};

/// A [`ItemStorage`] for a [`Version`].
pub trait ItemVersion: Version {
    /// The [`ItemStorage`] for this [`Version`].
    const ITEMS: &'static ItemStorage;

    /// Get the [`ItemStorage`] for this [`Version`].
    #[inline]
    #[must_use]
    fn items() -> &'static ItemStorage { Self::ITEMS }

    /// Resolve a [`ItemMetadata`] it's [`Identifier`].
    #[must_use]
    fn resolve_item_identifier(ident: &str) -> Option<&'static ItemMetadata>;
}

use core::{
    any::TypeId,
    fmt::{self, Debug},
};

use froglight_common::prelude::*;
#[cfg(feature = "item-data")]
use froglight_platform::prelude::LazyLock;

#[cfg(feature = "item-data")]
use crate::item::ComponentData;
use crate::{item::ItemType, state::GlobalItemId, version::ItemVersion};

/// Metadata about an item type.
pub struct ItemMetadata {
    /// The string identifier of the item.
    identifier: Identifier<'static>,
    /// The [`GlobalItemId`] assigned to this item.
    global_id: GlobalItemId,

    /// The default [`ComponentData`] for this item.
    #[cfg(feature = "item-data")]
    default_data: LazyLock<ComponentData>,

    /// The [`TypeId`] of the item type.
    item_ty: TypeId,
    /// The [`TypeId`] of the version type.
    version_ty: TypeId,
}

impl ItemMetadata {
    /// Create a new [`ItemMetadata`].
    #[must_use]
    pub const fn new<I: ItemType<V>, V: ItemVersion>(
        identifier: Identifier<'static>,
        global_id: GlobalItemId,
        #[cfg(feature = "item-data")] default_data: LazyLock<ComponentData>,
    ) -> Self {
        Self {
            identifier,
            global_id,
            #[cfg(feature = "item-data")]
            default_data,
            item_ty: TypeId::of::<I>(),
            version_ty: TypeId::of::<V>(),
        }
    }

    /// Get the string identifier of this item.
    #[inline]
    #[must_use]
    pub const fn identifier(&self) -> Identifier<'_> { self.identifier.reborrow() }

    /// Get the [`GlobalItemId`] of this item.
    #[inline]
    #[must_use]
    pub const fn global_id(&self) -> GlobalItemId { self.global_id }

    /// Get the default [`ComponentData`] for this item.
    #[inline]
    #[must_use]
    #[cfg(feature = "item-data")]
    pub fn default_data(&self) -> &ComponentData { &self.default_data }

    /// Returns `true` if this item is of type `B`.
    #[inline]
    #[must_use]
    pub fn is_item<I: 'static>(&self) -> bool { self.item_ty == TypeId::of::<I>() }

    /// Returns `true` if this item is of version `V`.
    #[inline]
    #[must_use]
    pub fn is_version<V: 'static>(&self) -> bool { self.version_ty == TypeId::of::<V>() }

    /// Get the [`TypeId`] of the item type.
    #[inline]
    #[must_use]
    pub const fn item_ty(&self) -> TypeId { self.item_ty }

    /// Get the [`TypeId`] of the version type.
    #[inline]
    #[must_use]
    pub const fn version_ty(&self) -> TypeId { self.version_ty }
}

impl Debug for ItemMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ItemMetadata").field(&self.identifier()).finish_non_exhaustive()
    }
}

use core::{any::TypeId, fmt};

use froglight_common::prelude::*;

#[cfg(feature = "item-data")]
use crate::item::{ComponentData, ComponentType};
use crate::{item::ItemMetadata, state::GlobalItemId, version::ItemVersion};

/// An item in the game.
#[derive(Clone)]
pub struct Item {
    #[cfg(feature = "item-data")]
    data: ComponentData,
    metadata: &'static ItemMetadata,
}

impl Item {
    /// Create a new [`Item`] of the given type.
    #[inline]
    #[must_use]
    pub fn new<I: ItemType<V>, V: ItemVersion>() -> Self { Self::new_from(I::METADATA) }

    /// Create a new [`Item`] from the given metadata.
    ///
    /// Uses the item's default data.
    #[inline]
    #[must_use]
    pub fn new_from(metadata: &'static ItemMetadata) -> Self {
        cfg_select! {
            feature = "item-data" => Self::new_from_data(metadata.default_data().clone(), metadata),
            _ => Self { metadata },
        }
    }

    /// Create a new [`Item`] from the given item data and metadata.
    #[inline]
    #[must_use]
    #[cfg(feature = "item-data")]
    pub const fn new_from_data(data: ComponentData, metadata: &'static ItemMetadata) -> Self {
        Item { data, metadata }
    }

    /// Get a component from this item.
    ///
    /// Returns `None` if the component is not present or fails to parse.
    ///
    /// ## Note
    ///
    /// If you are interested in parsing errors, use
    /// [`item.item_data().get::<C>()`](ComponentData::get) instead.
    #[inline]
    #[must_use]
    #[cfg(feature = "item-data")]
    pub fn get_component<C: ComponentType<V>, V: ItemVersion>(&self) -> Option<C> {
        self.item_data().get::<C, V>().ok().flatten()
    }

    /// Set a component on this item.
    #[inline]
    #[cfg(feature = "item-data")]
    pub fn set_component<C: ComponentType<V>, V: ItemVersion>(&mut self, component: &C) {
        self.item_data_mut().set::<C, V>(component);
    }

    /// Get a reference to the [`ComponentData`] of this item.
    #[inline]
    #[must_use]
    #[cfg(feature = "item-data")]
    pub const fn item_data(&self) -> &ComponentData { &self.data }

    /// Get a mutable reference to the [`ComponentData`] of this item.
    #[inline]
    #[must_use]
    #[cfg(feature = "item-data")]
    pub const fn item_data_mut(&mut self) -> &mut ComponentData { &mut self.data }

    /// Get the string identifier of this item.
    #[inline]
    #[must_use]
    pub const fn identifier(&self) -> Identifier<'static> { self.metadata.identifier() }

    /// Get the [`ItemMetadata`] of this item.
    #[inline]
    #[must_use]
    pub const fn metadata(&self) -> &'static ItemMetadata { self.metadata }

    /// Get the [`GlobalItemId`] of this item.
    #[inline]
    #[must_use]
    pub fn global_id(&self) -> GlobalItemId { self.metadata.global_id() }

    /// Returns `true` if this item is of type `B`.
    #[inline]
    #[must_use]
    pub fn is_item<I: 'static>(&self) -> bool { self.metadata.is_item::<I>() }

    /// Returns `true` if this item is of version `V`.
    #[inline]
    #[must_use]
    pub fn is_version<V: 'static>(&self) -> bool { self.metadata.is_version::<V>() }

    /// Get the [`TypeId`] of the item type.
    #[inline]
    #[must_use]
    pub const fn item_ty(&self) -> TypeId { self.metadata.item_ty() }

    /// Get the [`TypeId`] of the version type.
    #[inline]
    #[must_use]
    pub const fn version_ty(&self) -> TypeId { self.metadata.version_ty() }
}

impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        cfg_select! {
            feature = "item-data" => {
                self.item_ty() == other.item_ty()
                    && self.version_ty() == other.version_ty()
                    && self.data == other.data
            }
            _ => self.item_ty() == other.item_ty() && self.version_ty() == other.version_ty(),
        }
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.identifier(), f)
    }
}

impl fmt::Debug for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Item")
            .field(&self.identifier())
            .field(&self.global_id().into_inner())
            .finish_non_exhaustive()
    }
}

// -------------------------------------------------------------------------------------------------

/// A trait implemented by all item types.
pub trait ItemType<V: ItemVersion>: 'static {
    /// The [`ItemMetadata`] for this item type.
    const METADATA: &'static ItemMetadata;
}

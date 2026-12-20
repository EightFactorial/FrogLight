//! A generic collection of [`Version`] information.

use froglight_biome::{storage::BiomeStorage, version::BiomeVersion};
use froglight_block::{storage::BlockStorage, version::BlockVersion};
use froglight_common::version::Version;
use froglight_entity::{storage::EntityStorage, version::EntityVersion};
use froglight_item::{storage::ItemStorage, version::ItemVersion};
use froglight_registry::{storage::RegistryStorage, version::RegistryVersion};

/// A struct containing information about a [`Version`].
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
#[cfg_attr(feature = "bevy", reflect(opaque, Debug, Clone))]
pub struct VersionInfo {
    data_version: u32,
    protocol_id: u32,
    resource_version: u32,

    biomes: &'static BiomeStorage,
    blocks: &'static BlockStorage,
    entities: &'static EntityStorage,
    items: &'static ItemStorage,
    registries: &'static RegistryStorage,
}

impl VersionInfo {
    /// Get the "data version" of this [`Version`].
    #[inline]
    #[must_use]
    pub const fn data_version(&self) -> u32 { self.data_version }

    /// Get the "protocol ID" of this [`Version`].
    #[inline]
    #[must_use]
    pub const fn protocol_id(&self) -> u32 { self.protocol_id }

    /// Get the "resource version" of this [`Version`].
    #[inline]
    #[must_use]
    pub const fn resource_version(&self) -> u32 { self.resource_version }

    /// Get the [`BiomeStorage`] of this [`Version`].
    #[inline]
    #[must_use]
    pub const fn biomes(&self) -> &'static BiomeStorage { self.biomes }

    /// Get the [`BlockStorage`] of this [`Version`].
    #[inline]
    #[must_use]
    pub const fn blocks(&self) -> &'static BlockStorage { self.blocks }

    /// Get the [`EntityStorage`] of this [`Version`].
    #[inline]
    #[must_use]
    pub const fn entities(&self) -> &'static EntityStorage { self.entities }

    /// Get the [`ItemStorage`] of this [`Version`].
    #[inline]
    #[must_use]
    pub const fn items(&self) -> &'static ItemStorage { self.items }

    /// Get the [`RegistryStorage`] of this [`Version`].
    #[inline]
    #[must_use]
    pub const fn registries(&self) -> &'static RegistryStorage { self.registries }
}

// -------------------------------------------------------------------------------------------------

/// A trait for [`Version`]s that implement all traits.
pub trait FullVersion: Version {
    /// The [`BiomeStorage`] of this [`Version`].
    const BIOMES: &'static BiomeStorage;
    /// The [`BlockStorage`] of this [`Version`].
    const BLOCKS: &'static BlockStorage;
    /// The [`EntityStorage`] of this [`Version`].
    const ENTITIES: &'static EntityStorage;
    /// The [`ItemStorage`] of this [`Version`].
    const ITEMS: &'static ItemStorage;
    /// The [`RegistryStorage`] of this [`Version`].
    const REGISTRIES: &'static RegistryStorage;

    /// The [`VersionInfo`] of this [`Version`].
    const INFO: VersionInfo = VersionInfo {
        data_version: Self::DATA_VERSION,
        protocol_id: Self::PROTOCOL_ID,
        resource_version: Self::RESOURCE_VERSION,

        biomes: Self::BIOMES,
        blocks: Self::BLOCKS,
        entities: Self::ENTITIES,
        items: Self::ITEMS,
        registries: Self::REGISTRIES,
    };
}

impl<V: Version + BiomeVersion + BlockVersion + EntityVersion + ItemVersion + RegistryVersion>
    FullVersion for V
{
    const BIOMES: &'static BiomeStorage = V::BIOMES;
    const BLOCKS: &'static BlockStorage = V::BLOCKS;
    const ENTITIES: &'static EntityStorage = V::ENTITIES;
    const ITEMS: &'static ItemStorage = V::ITEMS;
    const REGISTRIES: &'static RegistryStorage = V::REGISTRIES;
}

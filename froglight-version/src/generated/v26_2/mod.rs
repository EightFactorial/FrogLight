//! Version types
//!
//! This file is automatically @generated, do not edit it manually.

use froglight_common::prelude::*;

#[cfg(feature = "biome")]
pub mod biome;
#[cfg(feature = "block")]
pub mod block;
#[cfg(feature = "entity")]
pub mod entity;
#[cfg(feature = "item")]
pub mod item;
#[cfg(feature = "packet")]
pub mod packet;
#[cfg(feature = "registry")]
pub mod registry;

/// Minecraft 26.2
///
/// See the [Minecraft Wiki](https://minecraft.wiki/w/Java_Edition_26.2) for more details.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
#[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq, Hash))]
pub struct V26_2;

impl Version for V26_2 {
    const DATA_VERSION: u32 = 4883;
    const PROTOCOL_ID: u32 = 1_073_742_130;
    const RESOURCE_VERSION: u32 = 85;
}

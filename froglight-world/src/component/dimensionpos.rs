#![allow(
    clippy::unsafe_derive_deserialize,
    reason = "Triggered by deriving `Facet` and `Deserialize`"
)]

use core::ops::{Add, Sub};

#[cfg(feature = "bevy")]
use bevy_reflect::Reflect;
#[cfg(all(feature = "bevy", feature = "serde"))]
use bevy_reflect::{ReflectDeserialize, ReflectSerialize};
use froglight_common::prelude::Identifier;
#[cfg(feature = "serde")]
use froglight_platform::crates::serde::{Deserialize, Serialize};

use crate::prelude::BlockPos;

/// A block's position and dimension.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bevy", derive(Reflect))]
#[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq, Hash))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(crate = "froglight_platform::crates::serde"))]
#[cfg_attr(all(feature = "bevy", feature = "serde"), reflect(Serialize, Deserialize))]
pub struct DimensionPos {
    /// The dimension's identifier.
    pub dimension: Identifier<'static>,
    /// The block's position within the world.
    pub position: BlockPos,
}

// -------------------------------------------------------------------------------------------------

impl<T: Into<BlockPos>> Add<T> for DimensionPos {
    type Output = DimensionPos;

    fn add(self, rhs: T) -> Self::Output {
        DimensionPos { dimension: self.dimension, position: self.position + rhs.into() }
    }
}

impl<T: Into<BlockPos>> Sub<T> for DimensionPos {
    type Output = DimensionPos;

    fn sub(self, rhs: T) -> Self::Output {
        DimensionPos { dimension: self.dimension, position: self.position - rhs.into() }
    }
}

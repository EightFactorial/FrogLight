#![allow(
    clippy::unsafe_derive_deserialize,
    reason = "Triggered by deriving `Facet` and `Deserialize`"
)]

use core::ops::{Add, Div, Mul, Sub};

#[cfg(feature = "bevy")]
use bevy_ecs::{component::Component, reflect::ReflectComponent};
#[cfg(feature = "bevy")]
use bevy_reflect::Reflect;
#[cfg(all(feature = "bevy", feature = "serde"))]
use bevy_reflect::{ReflectDeserialize, ReflectSerialize};
#[cfg(feature = "facet")]
use froglight_facet::facet::prelude::*;
use froglight_platform::crates::glam::IVec2;
#[cfg(feature = "serde")]
use froglight_platform::crates::serde::{Deserialize, Serialize};

/// A chunk's position in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bevy", derive(Component, Reflect))]
#[cfg_attr(feature = "bevy", component(immutable))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
#[cfg_attr(feature = "facet", facet(opaque, mc::with = ChunkPos::WITH))]
#[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq, Hash, Component))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent, crate = "froglight_platform::crates::serde"))]
#[cfg_attr(all(feature = "bevy", feature = "serde"), reflect(Serialize, Deserialize))]
pub struct ChunkPos(IVec2);

impl ChunkPos {
    /// Create a new [`ChunkPos`] from the given coordinates.
    #[inline]
    #[must_use]
    pub const fn new(coords: IVec2) -> Self { Self(coords) }

    /// Create a new [`ChunkPos`] from the given x, y, and z coordinates.
    #[inline]
    #[must_use]
    pub const fn new_xz(x: i32, z: i32) -> Self { Self(IVec2::new(x, z)) }

    /// Create a new [`ChunkPos`] all elements set to `v`.
    #[inline]
    #[must_use]
    pub const fn splat(v: i32) -> Self { Self(IVec2::splat(v)) }

    /// Get the x coordinate of this [`ChunkPos`].
    #[inline]
    #[must_use]
    pub const fn x(&self) -> i32 { self.0.x }

    /// Get the z coordinate of this [`ChunkPos`].
    #[inline]
    #[must_use]
    pub const fn z(&self) -> i32 { self.0.y }
}

// -------------------------------------------------------------------------------------------------

impl<T: Into<IVec2>> From<T> for ChunkPos {
    #[inline]
    fn from(value: T) -> Self { ChunkPos::new(value.into()) }
}

impl PartialOrd for ChunkPos {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> { Some(self.cmp(other)) }
}
impl Ord for ChunkPos {
    #[inline]
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.x().cmp(&other.x()).then(self.z().cmp(&other.z()))
    }
}

impl Add<ChunkPos> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn add(self, rhs: ChunkPos) -> Self::Output { ChunkPos::new(self.0 + rhs.0) }
}
impl Add<[i32; 2]> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn add(self, rhs: [i32; 2]) -> Self::Output { ChunkPos::new(self.0 + IVec2::from(rhs)) }
}

impl Sub<ChunkPos> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn sub(self, rhs: ChunkPos) -> Self::Output { ChunkPos::new(self.0 - rhs.0) }
}
impl Sub<[i32; 2]> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn sub(self, rhs: [i32; 2]) -> Self::Output { ChunkPos::new(self.0 - IVec2::from(rhs)) }
}

impl Mul<ChunkPos> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn mul(self, rhs: ChunkPos) -> Self::Output { ChunkPos::new(self.0 * rhs.0) }
}
impl Mul<[i32; 2]> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn mul(self, rhs: [i32; 2]) -> Self::Output { ChunkPos::new(self.0 * IVec2::from(rhs)) }
}
impl Mul<i32> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn mul(self, rhs: i32) -> Self::Output { ChunkPos::new(self.0 * rhs) }
}

impl Div<ChunkPos> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn div(self, rhs: ChunkPos) -> Self::Output { ChunkPos::new(self.0 / rhs.0) }
}
impl Div<[i32; 2]> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn div(self, rhs: [i32; 2]) -> Self::Output { ChunkPos::new(self.0 / IVec2::from(rhs)) }
}
impl Div<i32> for ChunkPos {
    type Output = ChunkPos;

    #[inline]
    fn div(self, rhs: i32) -> Self::Output { ChunkPos::new(self.0 / rhs) }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "facet")]
#[expect(clippy::cast_sign_loss, reason = "Desired")]
#[expect(clippy::cast_possible_wrap, reason = "Desired")]
impl FacetTemplate for ChunkPos {
    fn serialize(item: SerializeItem<'_, '_>, writer: &mut Writer<'_>) -> Result<(), WriterError> {
        let value = item.get::<Self>()?;
        if item.is_variable() {
            encode_u32_into(value.x() as u32, writer)?;
            encode_u32_into(value.z() as u32, writer)?;
        } else {
            writer.write_bytes(&value.x().to_be_bytes())?;
            writer.write_bytes(&value.z().to_be_bytes())?;
        }
        Ok(())
    }

    fn deserialize<'facet, const BORROW: bool>(
        item: DeserializeItem<'facet, BORROW>,
        reader: &mut Reader<'_>,
    ) -> Result<DeserializeItem<'facet, BORROW>, ReaderError> {
        let x: i32;
        let z: i32;
        if item.is_variable() {
            x = decode_u32_from(reader)? as i32;
            z = decode_u32_from(reader)? as i32;
        } else {
            x = i32::from_be_bytes(*reader.read_array()?);
            z = i32::from_be_bytes(*reader.read_array()?);
        }
        item.set(ChunkPos::new_xz(x, z))
    }
}

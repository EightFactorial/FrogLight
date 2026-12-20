//! TODO

use crate::{block::Block, prelude::BlockVersion, state::RelativeStateId};

/// A unique identifier for a block state, relative to all other blocks and
/// states in the same version.
///
/// Two blocks of the same type but different states,
/// like stair orientation, *will not* equal each other.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, Eq, PartialOrd, Ord, Hash)]
pub struct GlobalStateId(u32);

impl GlobalStateId {
    /// Create a new [`GlobalStateId`].
    #[inline]
    #[must_use]
    pub const fn new(id: u32) -> Self { GlobalStateId(id) }

    /// Try to convert this [`GlobalStateId`] into a [`Block`].
    ///
    /// See [`BlockStorage::get_block_by_state`](crate::storage::BlockStorage::get_block_by_state).
    #[inline]
    #[must_use]
    pub const fn try_into_block<V: BlockVersion>(self) -> Option<Block> {
        V::BLOCKS.get_block_by_state(self)
    }

    /// Convert this [`GlobalStateId`] into a [`RelativeStateId`].
    ///
    /// # Warning
    ///
    /// This requires `self` to be the base state of the block,
    /// and `state` to be the global state of the block.
    ///
    /// This value will saturate to `0` if `state` is somehow less than `self`.
    #[inline]
    #[must_use]
    #[expect(clippy::cast_possible_truncation, reason = "This should never truncate")]
    pub const fn into_relative(self, state_id: GlobalStateId) -> RelativeStateId {
        RelativeStateId::new(state_id.0.saturating_sub(self.0) as u16)
    }

    /// Get the inner [`u32`] value.
    #[inline]
    #[must_use]
    pub const fn into_inner(self) -> u32 { self.0 }

    /// Get the inner [`usize`] value.
    #[inline]
    #[must_use]
    pub const fn into_usize(self) -> usize { self.0 as usize }
}

impl<T: Into<u32>> From<T> for GlobalStateId {
    fn from(value: T) -> Self { GlobalStateId(value.into()) }
}
impl From<Block> for GlobalStateId {
    fn from(value: Block) -> Self { value.global_id() }
}

impl<T: PartialEq<u32>> PartialEq<T> for GlobalStateId {
    fn eq(&self, other: &T) -> bool { other.eq(&self.0) }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl serde_core::Serialize for GlobalStateId {
    #[inline]
    fn serialize<S: serde_core::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        serde_core::Serialize::serialize(&self.0, ser)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde_core::Deserialize<'de> for GlobalStateId {
    #[inline]
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        serde_core::Deserialize::deserialize(de).map(GlobalStateId)
    }
}

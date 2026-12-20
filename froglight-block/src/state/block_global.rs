//! TODO

use crate::{block::Block, prelude::BlockVersion};

/// A unique identifier for a block type id,
/// relative to all other blocks in the same version.
///
/// Two blocks of the same type but different states,
/// like stair orientation, *will* equal each other.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, Eq, PartialOrd, Ord, Hash)]
pub struct GlobalBlockId(u16);

impl GlobalBlockId {
    /// Create a new [`GlobalBlockId`].
    #[inline]
    #[must_use]
    pub const fn new(id: u16) -> Self { GlobalBlockId(id) }

    /// Try to convert this [`GlobalBlockId`] into a [`Block`].
    ///
    /// See [`BlockStorage::get_block_by_id`](crate::storage::BlockStorage::get_block_by_id).
    #[inline]
    #[must_use]
    pub const fn try_into_block<V: BlockVersion>(self) -> Option<Block> {
        V::BLOCKS.get_block_by_id(self)
    }

    /// Get the inner [`u16`] value.
    #[inline]
    #[must_use]
    pub const fn into_inner(self) -> u16 { self.0 }

    /// Get the inner [`usize`] value.
    #[inline]
    #[must_use]
    pub const fn into_usize(self) -> usize { self.0 as usize }
}

impl<T: Into<u16>> From<T> for GlobalBlockId {
    fn from(value: T) -> Self { GlobalBlockId(value.into()) }
}
impl From<Block> for GlobalBlockId {
    fn from(_value: Block) -> Self { GlobalBlockId(0) }
}

impl<T: PartialEq<u16>> PartialEq<T> for GlobalBlockId {
    fn eq(&self, other: &T) -> bool { other.eq(&self.0) }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl serde_core::Serialize for GlobalBlockId {
    #[inline]
    fn serialize<S: serde_core::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        serde_core::Serialize::serialize(&self.0, ser)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde_core::Deserialize<'de> for GlobalBlockId {
    #[inline]
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        serde_core::Deserialize::deserialize(de).map(GlobalBlockId)
    }
}

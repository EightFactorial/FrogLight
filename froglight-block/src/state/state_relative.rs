//! TODO

use crate::{
    block::Block,
    prelude::{BlockType, BlockVersion},
};

/// A unique identifier for a block state, relative to all other states of the
/// same block in the same version.
///
/// Two blocks of the same type but different states,
/// like stair orientation, *will not* equal each other.
///
/// # Note
///
/// The only benefit of [`RelativeStateId`] over [`GlobalStateId`] is that it is
/// smaller. For almost all operations the cost of making sure both blocks are
/// of the same type is more expensive than using [`GlobalStateId`] in the first
/// place.
///
/// [`GlobalStateId`]: crate::state::GlobalStateId
#[repr(transparent)]
#[derive(Debug, Clone, Copy, Eq, PartialOrd, Ord, Hash)]
pub struct RelativeStateId(u16);

impl RelativeStateId {
    /// Create a new [`RelativeStateId`].
    #[inline]
    #[must_use]
    pub const fn new(id: u16) -> Self { RelativeStateId(id) }

    /// Try to create a [`Block`] using this [`RelativeStateId`].
    ///
    /// See [`Block::try_new_from`] for more information.
    #[inline]
    #[must_use]
    pub const fn try_as_block<B: BlockType<V>, V: BlockVersion>(self) -> Option<Block> {
        Block::try_new_from::<B, V>(self)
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

impl<T: Into<u16>> From<T> for RelativeStateId {
    fn from(value: T) -> Self { RelativeStateId(value.into()) }
}
impl From<Block> for RelativeStateId {
    fn from(value: Block) -> Self { value.state_id() }
}

impl<T: PartialEq<u16>> PartialEq<T> for RelativeStateId {
    fn eq(&self, other: &T) -> bool { other.eq(&self.0) }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl serde_core::Serialize for RelativeStateId {
    #[inline]
    fn serialize<S: serde_core::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        serde_core::Serialize::serialize(&self.0, ser)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde_core::Deserialize<'de> for RelativeStateId {
    #[inline]
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        serde_core::Deserialize::deserialize(de).map(RelativeStateId)
    }
}

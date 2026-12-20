use crate::item::Item;

/// A unique identifier for a item, relative to all other items in the same
/// version.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, Eq, PartialOrd, Ord, Hash)]
pub struct GlobalItemId(u32);

impl GlobalItemId {
    /// Create a new [`GlobalItemId`].
    #[inline]
    #[must_use]
    pub const fn new(id: u32) -> Self { GlobalItemId(id) }

    /// Get the inner [`u32`] value.
    #[inline]
    #[must_use]
    pub const fn into_inner(self) -> u32 { self.0 }

    /// Get the inner [`usize`] value.
    #[inline]
    #[must_use]
    pub const fn into_usize(self) -> usize { self.0 as usize }
}

impl<T: Into<u32>> From<T> for GlobalItemId {
    #[inline]
    fn from(value: T) -> Self { GlobalItemId(value.into()) }
}
impl From<Item> for GlobalItemId {
    #[inline]
    fn from(value: Item) -> Self { value.global_id() }
}

impl<T: PartialEq<u32>> PartialEq<T> for GlobalItemId {
    #[inline]
    fn eq(&self, other: &T) -> bool { other.eq(&self.0) }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl serde_core::Serialize for GlobalItemId {
    #[inline]
    fn serialize<S: serde_core::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        serde_core::Serialize::serialize(&self.0, ser)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde_core::Deserialize<'de> for GlobalItemId {
    #[inline]
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        serde_core::Deserialize::deserialize(de).map(GlobalItemId)
    }
}

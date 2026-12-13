//! TODO

use alloc::vec::Vec;
use core::ops::{Deref, DerefMut};

use froglight_common::prelude::Identifier;
#[cfg(feature = "facet")]
use froglight_facet as mc;
use froglight_platform::types::IndexMap;

/// A map of registry identifiers to their tags and values.
#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
#[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq))]
#[cfg_attr(feature = "facet", derive(facet::Facet), facet(opaque))]
pub struct TagMap(pub IndexMap<Identifier<'static>, Vec<TagValue>>);

/// A registry tag and it's values.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
#[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
pub struct TagValue {
    /// The identifier of the tag.
    pub identifier: Identifier<'static>,
    /// The values of the tag.
    #[cfg_attr(feature = "facet", facet(mc::variable))]
    pub values: Vec<u32>,
}

// -------------------------------------------------------------------------------------------------

impl AsRef<IndexMap<Identifier<'static>, Vec<TagValue>>> for TagMap {
    fn as_ref(&self) -> &IndexMap<Identifier<'static>, Vec<TagValue>> { &self.0 }
}
impl AsMut<IndexMap<Identifier<'static>, Vec<TagValue>>> for TagMap {
    fn as_mut(&mut self) -> &mut IndexMap<Identifier<'static>, Vec<TagValue>> { &mut self.0 }
}

impl Deref for TagMap {
    type Target = IndexMap<Identifier<'static>, Vec<TagValue>>;

    fn deref(&self) -> &Self::Target { &self.0 }
}
impl DerefMut for TagMap {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

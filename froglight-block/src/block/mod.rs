//! TODO
#![allow(clippy::struct_field_names, reason = "Ignored")]

use core::{any::TypeId, cmp::Ordering, fmt, hash};

use froglight_common::prelude::*;
use froglight_registry_template::implement_wrapper;

pub(crate) mod attribute;
pub use attribute::{BlockAttribute, BlockAttributes};

pub(crate) mod behavior;
pub use behavior::BlockBehavior;

pub(crate) mod shape;
pub use shape::{BlockAabb, BlockShape};

use crate::{
    block::attribute::BlockAttributeBundle,
    state::{GlobalBlockId, GlobalStateId, RelativeStateId},
    storage::BlockStorage,
    version::BlockVersion,
};

/// A block in the world.
#[derive(Clone, Copy)]
pub struct Block {
    block_id: GlobalBlockId,
    state_id: RelativeStateId,
    state_base: GlobalStateId,
    metadata: &'static BlockMetadata,
}

impl Block {
    /// Create a new [`Block`] from the given attributes.
    #[inline]
    #[must_use]
    #[expect(clippy::missing_panics_doc, reason = "This should never panic")]
    pub fn new<B: BlockType<V>, V: BlockVersion>(attributes: B::Attributes) -> Block {
        let state = RelativeStateId::new(attributes.to_set_index());
        Self::try_new_from::<B, V>(state).expect("Invalid Attribute RelativeStateId!")
    }

    /// Create a new [`Block`] with the default state.
    #[inline]
    #[must_use]
    #[expect(clippy::missing_panics_doc, reason = "This should never panic")]
    pub const fn new_default<B: BlockType<V>, V: BlockVersion>() -> Block {
        Self::try_new_from::<B, V>(B::METADATA.state_default())
            .expect("Invalid Default RelativeStateId!")
    }

    /// Try to create a new [`Block`] from the given [`RelativeStateId`].
    ///
    /// Returns `None` if the [`RelativeStateId`] is invalid for the block type.
    #[inline]
    #[must_use]
    pub const fn try_new_from<B: BlockType<V>, V: BlockVersion>(
        state_id: RelativeStateId,
    ) -> Option<Block> {
        Self::try_new_from_metadata(state_id, B::METADATA)
    }

    /// Try to create a new [`Block`] from the given [`RelativeStateId`] and
    /// [`BlockMetadata`].
    ///
    /// Returns `None` if the [`RelativeStateId`] is invalid for the block type.
    #[must_use]
    pub const fn try_new_from_metadata(
        state_id: RelativeStateId,
        metadata: &'static BlockMetadata,
    ) -> Option<Block> {
        if state_id.into_inner() < metadata.state_count() {
            Some(unsafe { Self::new_unchecked(state_id, metadata) })
        } else {
            None
        }
    }

    /// Create a new [`Block`] from the given [`RelativeStateId`] and
    /// [`BlockMetadata`].
    ///
    /// # Safety
    ///
    /// The caller must ensure that the provided data is a valid block and
    /// state.
    #[inline]
    #[must_use]
    pub const unsafe fn new_unchecked(
        state_id: RelativeStateId,
        metadata: &'static BlockMetadata,
    ) -> Self {
        Self {
            state_id,
            metadata,
            block_id: metadata.block_id(),
            state_base: metadata.state_base(),
        }
    }

    /// Get the string identifier of this block.
    #[inline]
    #[must_use]
    pub const fn identifier(&self) -> Identifier<'static> { self.metadata.identifier() }

    /// Get the [`BlockMetadata`] of this block.
    #[inline]
    #[must_use]
    pub const fn metadata(&self) -> &'static BlockMetadata { self.metadata }

    /// Get the [`RelativeStateId`] of this block.
    ///
    /// ## Note
    ///
    /// This is only useful for comparing states of the same block.
    #[inline]
    #[must_use]
    pub const fn state_id(&self) -> RelativeStateId { self.state_id }

    /// Get the [`GlobalBlockId`] of this block.
    ///
    /// ## Note
    ///
    /// This is only useful for comparing blocks of the same version.
    #[inline]
    #[must_use]
    pub const fn block_id(&self) -> GlobalBlockId { self.block_id }

    /// Get the [`GlobalStateId`] of this block.
    ///
    /// ## Note
    ///
    /// This is only useful for comparing blocks of the same version.
    #[must_use]
    pub const fn global_id(&self) -> GlobalStateId {
        let base = self.state_base.into_inner();
        let state = self.state_id.into_inner() as u32;
        GlobalStateId::new(base + state)
    }

    /// Attempt to migrate the block to another [`BlockVersion`].
    ///
    /// Returns `None` if there is no matching [`BlockType`].
    #[inline]
    #[must_use]
    pub fn try_upgrade<V: BlockVersion>(self) -> Option<Block> {
        self.try_upgrade_using(V::blocks())
    }

    /// Attempt to migrate the block to another [`Version`]'s [`BlockStorage`].
    ///
    /// Equivalent to [`Block::try_upgrade`] but without the generic parameter.
    ///
    /// Returns `None` if there is no matching [`BlockType`].
    #[must_use]
    pub fn try_upgrade_using(self, blocks: &BlockStorage) -> Option<Block> {
        // If the `Version` is the same, do nothing.
        if self.version_ty() == blocks.version_ty() {
            return Some(self);
        }

        // Try the block with a matching identifier and type.
        if let Some(mut block) = blocks.get_block_by_identifier(&self.identifier())
            && self.block_ty() == block.block_ty()
        {
            self.apply_attributes_to(&mut block);
            return Some(block);
        }

        // Otherwise, iterate over all blocks for a matching type.
        blocks.metadata().iter().find_map(|meta| {
            if self.block_ty() == meta.block_ty() {
                blocks.get_block_by_identifier(&meta.identifier())
            } else {
                None
            }
        })
    }

    /// Apply the attributes of the current [`Block`] to another,
    /// regardless of block type or version.
    ///
    /// If an attribute does not exist, or the value is not valid for the block,
    /// it will not be applied.
    pub fn apply_attributes_to(&self, block: &mut Block) {
        for (name, value) in self.get_attribute_iter() {
            let _ = block.set_attribute_str(name, value);
        }
    }

    /// Set the value of an attribute for this block.
    ///
    /// Returns the old value of the attribute if it was set successfully.
    pub fn set_attribute<A: BlockAttribute>(&mut self, value: A) -> Option<A> {
        let (new_state, old_value) = self.metadata.set_attribute::<A>(self.state_id, value)?;
        self.state_id = new_state;
        Some(old_value)
    }

    /// Set the value of an attribute as a string for this block.
    ///
    /// Returns the old value of the attribute if it was set successfully.
    pub fn set_attribute_str(&mut self, name: &str, value: &str) -> Option<&'static str> {
        let (new_state, old_value) = self.metadata.set_attribute_str(self.state_id, name, value)?;
        self.state_id = new_state;
        Some(old_value)
    }
}

implement_wrapper! {
    impl Block {
        [ () => metadata ]: {
            /// Returns `true` if this block is of type `T`.
            #[inline]
            #[must_use]
            pub fn is_block<B: 'static>(&self) -> bool;

            /// Returns `true` if this block is of version `V`.
            #[inline]
            #[must_use]
            pub fn is_version<V: 'static>(&self) -> bool;

            /// Get the [`TypeId`] of the block type.
            #[inline]
            #[must_use]
            pub fn block_ty(&self) -> TypeId;

            /// Get the [`TypeId`] of the version type.
            #[inline]
            #[must_use]
            pub fn version_ty(&self) -> TypeId;
        }

        [ state_id => metadata ]: {
            /// Get the value of an attribute for this block.
            ///
            /// Returns `None` if no attribute of type `A` exists.
            #[must_use]
            pub fn get_attribute<A: BlockAttribute>(&self) -> Option<A>;

            /// Get the value of an attribute as a string for this block.
            ///
            /// Returns `None` if no attribute with the given name exists.
            #[must_use]
            pub fn get_attribute_str(&self, name: &str) -> Option<&'static str>;

            /// Get an iterator over all block attributes and their values.
            pub fn get_attribute_iter(&self) -> impl Iterator<Item = (&'static str, &'static str)>;
        }

        [ state_id => metadata.behavior() ]: {
            /// Returns `true` if this block is air.
            #[must_use]
            pub fn is_air(&self) -> bool;

            /// Returns `true` if this block is solid.
            #[must_use]
            pub fn is_solid(&self) -> bool;

            /// Returns `true` if this block is liquid.
            #[must_use]
            pub fn is_liquid(&self) -> bool;

            /// Returns `true` if this block has collision.
            #[must_use]
            pub fn has_collision(&self) -> bool;

            /// Returns `true` if this block has occlusion.
            #[must_use]
            pub fn has_occlusion(&self) -> bool;

            /// Returns `true` if this block is transparent.
            #[must_use]
            pub fn is_transparent(&self) -> bool;

            /// Returns the [`BlockShape`] of this block.
            #[must_use]
            pub fn shape_of(&self) -> BlockShape<'static>;
        }
    }
}

impl Eq for Block {}
impl PartialEq for Block {
    fn eq(&self, other: &Self) -> bool {
        self.block_id == other.block_id
            && self.state_id == other.state_id
            && self.version_ty() == other.version_ty()
    }
}

impl PartialOrd for Block {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.version_ty() == other.version_ty() {
            Some(self.block_id.cmp(&other.block_id).then(self.state_id.cmp(&other.state_id)))
        } else {
            None
        }
    }
}

impl hash::Hash for Block {
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.block_id.hash(state);
        self.state_id.hash(state);
        self.block_ty().hash(state);
        self.version_ty().hash(state);
    }
}

impl fmt::Display for Block {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.identifier(), f)
    }
}

impl fmt::Debug for Block {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Block")
            .field(&self.identifier())
            .field(&self.global_id().into_inner())
            .finish_non_exhaustive()
    }
}

// -------------------------------------------------------------------------------------------------

/// A trait implemented by all block types.
pub trait BlockType<V: BlockVersion>: 'static {
    /// The attribute set for this block type.
    type Attributes: BlockAttributeBundle;

    /// The names and types of the attributes for this block type.
    const ATTRDATA: &'static [(&'static str, TypeId)];
    /// The [`BlockMetadata`] for this block type.
    const METADATA: &'static BlockMetadata;

    /// The identifier of this block type.
    const IDENTIFIER: Identifier<'static>;
    /// The default [`RelativeStateId`] for this block type.
    const DEFAULT_STATE: RelativeStateId;

    /// Returns `true` if the given block is air.
    #[must_use]
    fn is_air(_: RelativeStateId) -> bool { false }

    /// Returns `true` if the given block is solid.
    #[must_use]
    fn is_solid(_: RelativeStateId) -> bool { true }

    /// Returns `true` if the given block is liquid.
    #[must_use]
    fn is_liquid(_: RelativeStateId) -> bool { false }

    /// Returns `true` if the given block has collision.
    #[must_use]
    fn has_collision(_: RelativeStateId) -> bool { true }

    /// Returns `true` if the given block is transparent.
    #[must_use]
    fn is_transparent(_: RelativeStateId) -> bool { false }

    /// Returns `true` if the given block has occlusion.
    #[must_use]
    fn has_occlusion(_: RelativeStateId) -> bool { true }

    /// Returns the block's light emission level.
    #[must_use]
    fn light_emission(_: RelativeStateId) -> u8 { 0u8 }

    /// Returns the shape of the given block state.
    #[must_use]
    fn shape_of(_: RelativeStateId) -> BlockShape<'static> { BlockShape::FULL }
}

// -------------------------------------------------------------------------------------------------

/// Metadata about a block type.
pub struct BlockMetadata {
    /// The string identifier of the block.
    identifier: Identifier<'static>,
    /// The  [`GlobalBlockId`] of this block.
    block_id: GlobalBlockId,
    /// The lowest [`GlobalStateId`] assigned to this block.
    global_base: GlobalStateId,
    /// The default [`RelativeStateId`] for this block.
    default_state: RelativeStateId,

    /// The behavior of this block.
    behavior: BlockBehavior,
    /// The attributes of this block.
    attributes: BlockAttributes,

    /// The [`TypeId`] of the block type.
    block_ty: TypeId,
    /// The [`BlockStorage`] containing this block.
    parent: fn() -> &'static BlockStorage,
}

impl BlockMetadata {
    /// Create a new [`BlockMetadata`].
    ///
    /// # Panics
    ///
    /// Panics if the `default_state` is out of range for the block type.
    #[must_use]
    pub const fn new<B: BlockType<V>, V: BlockVersion>(
        block_id: GlobalBlockId,
        global_base: GlobalStateId,
    ) -> Self {
        assert!(
            B::DEFAULT_STATE.into_inner() < B::Attributes::TOTAL.get(),
            "Default RelativeStateId is out of range!"
        );

        BlockMetadata {
            block_id,
            global_base,
            identifier: B::IDENTIFIER,
            default_state: B::DEFAULT_STATE,

            behavior: BlockBehavior::new::<B, V>(),
            attributes: BlockAttributes::new::<B, V>(),

            block_ty: TypeId::of::<B>(),
            parent: V::blocks,
        }
    }

    /// Get the string identifier of this block.
    #[inline]
    #[must_use]
    pub const fn identifier(&self) -> Identifier<'_> { self.identifier.reborrow() }

    /// Get the behavior of this block.
    #[inline]
    #[must_use]
    pub const fn behavior(&self) -> &BlockBehavior { &self.behavior }

    /// Get the [`GlobalBlockId`] of this block.
    ///
    /// # Note
    ///
    /// This has no relation to the block's state!
    #[inline]
    #[must_use]
    pub const fn block_id(&self) -> GlobalBlockId { self.block_id }

    /// Get the default [`GlobalStateId`] of this block.
    #[must_use]
    pub const fn global_id_default(&self) -> GlobalStateId {
        let base_global = self.global_base.into_inner();
        let default_state = self.default_state.into_inner() as u32;
        GlobalStateId::new(base_global + default_state)
    }

    /// Get the default [`RelativeStateId`] for this block.
    ///
    /// # Note
    ///
    /// This is only useful for comparing states of the same block!
    #[must_use]
    pub const fn state_default(&self) -> RelativeStateId { self.default_state }

    /// Get the base [`GlobalStateId`] of this block.
    ///
    /// # Note
    ///
    /// This is not equivalent to the block's default state!
    #[inline]
    #[must_use]
    pub const fn state_base(&self) -> GlobalStateId { self.global_base }

    /// Get the number of [`RelativeStateId`]s for this block.
    ///
    /// # Note
    ///
    /// This value is *not* zero-indexed.
    /// Blocks with no attributes have a state count of `1`.
    ///
    /// Treat it the same as the length of a slice.
    #[inline]
    #[must_use]
    pub const fn state_count(&self) -> u16 { self.attributes.states() }

    /// Get the value of an attribute for a given state.
    #[must_use]
    pub fn get_attribute<A: BlockAttribute>(&self, state: RelativeStateId) -> Option<A> {
        self.attributes.attribute_list().iter().find_map(|(name, ty)| {
            if *ty == TypeId::of::<A>() {
                self.get_attribute_str(state, name).and_then(A::from_name)
            } else {
                None
            }
        })
    }

    /// Get the value of an attribute as a string for a given state.
    #[inline]
    #[must_use]
    pub fn get_attribute_str(&self, state: RelativeStateId, name: &str) -> Option<&'static str> {
        self.attributes.get_attribute(state, name)
    }

    /// Get the value of all block attributes for a given state.
    pub fn get_attribute_iter(
        &self,
        state: RelativeStateId,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.attributes.attribute_list().iter().filter_map(move |(name, _)| {
            self.get_attribute_str(state, name).map(|value| (*name, value))
        })
    }

    /// Set the value of an attribute for a given state.
    ///
    /// Returns the new [`RelativeStateId`] and the old value if successful.
    #[must_use]
    pub fn set_attribute<A: BlockAttribute>(
        &self,
        state: RelativeStateId,
        attribute: A,
    ) -> Option<(RelativeStateId, A)> {
        self.attributes.attribute_list().iter().find_map(|(name, ty)| {
            if *ty == TypeId::of::<A>() {
                let value = attribute.to_name();
                let (new_state, old_value) = self.set_attribute_str(state, name, value)?;
                A::from_name(old_value).map(|old_attr| (new_state, old_attr))
            } else {
                None
            }
        })
    }

    /// Set the value of an attribute as a string for a given state.
    ///
    /// Returns the new [`RelativeStateId`] and the previous value as a string
    /// if successful.
    #[inline]
    #[must_use]
    pub fn set_attribute_str(
        &self,
        state: RelativeStateId,
        attribute_name: &str,
        attribute_value: &str,
    ) -> Option<(RelativeStateId, &'static str)> {
        self.attributes.set_attribute(state, attribute_name, attribute_value)
    }

    /// Returns `true` if this block is of type `B`.
    #[inline]
    #[must_use]
    pub fn is_block<B: 'static>(&self) -> bool { self.block_ty() == TypeId::of::<B>() }

    /// Returns `true` if this block is of version `V`.
    #[inline]
    #[must_use]
    pub fn is_version<V: 'static>(&self) -> bool { self.version_ty() == TypeId::of::<V>() }

    /// Get the [`TypeId`] of the block type.
    #[inline]
    #[must_use]
    pub const fn block_ty(&self) -> TypeId { self.block_ty }

    /// Get the [`TypeId`] of the version type.
    #[inline]
    #[must_use]
    pub fn version_ty(&self) -> TypeId { (self.parent)().version_ty() }
}

impl Eq for BlockMetadata {}
impl PartialEq for BlockMetadata {
    fn eq(&self, other: &Self) -> bool {
        self.block_ty == other.block_ty && self.version_ty() == other.version_ty()
    }
}

impl PartialOrd for BlockMetadata {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.version_ty() == other.version_ty() {
            Some(self.block_id().cmp(&other.block_id()))
        } else {
            None
        }
    }
}

impl hash::Hash for BlockMetadata {
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.identifier().hash(state);
        self.block_id().hash(state);
        self.block_ty().hash(state);
        self.version_ty().hash(state);
    }
}

impl fmt::Display for BlockMetadata {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.identifier(), f)
    }
}

impl fmt::Debug for BlockMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlockMetadata")
            .field("identifier", &self.identifier)
            .field("block_id", &self.block_id.into_inner())
            .field("default_state", &self.state_default().into_inner())
            .finish_non_exhaustive()
    }
}

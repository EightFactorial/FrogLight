//! TODO

use core::any::TypeId;

use froglight_block::{
    block::{BlockAttribute, BlockMetadata, BlockType},
    prelude::*,
    state::{GlobalStateId, RelativeStateId},
    storage::BlockStorage,
};
use froglight_common::{prelude::*, types::OnceLock};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct TestVersion;

impl Version for TestVersion {
    const DATA_VERSION: u32 = u32::MIN;
    const PROTOCOL_ID: u32 = u32::MIN;
    const RESOURCE_VERSION: u32 = u32::MIN;
}

// -------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Air;

impl BlockType<TestVersion> for Air {
    type Attributes = ();

    const ATTRDATA: &'static [(&'static str, TypeId)] = &[];
    const DEFAULT_STATE: RelativeStateId = RelativeStateId::new(0);
    const IDENTIFIER: &'static Ident = Ident::new_static("test:air");
    const METADATA: &'static BlockMetadata = {
        static STATIC: BlockMetadata =
            BlockMetadata::new::<Air, TestVersion>(GlobalBlockId::new(0), GlobalStateId::new(0));
        &STATIC
    };

    fn is_air(_: RelativeStateId) -> bool { true }

    fn is_solid(_: RelativeStateId) -> bool { false }

    fn is_transparent(_: RelativeStateId) -> bool { true }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Stone;

impl BlockType<TestVersion> for Stone {
    type Attributes = ();

    const ATTRDATA: &'static [(&'static str, TypeId)] = &[];
    const DEFAULT_STATE: RelativeStateId = RelativeStateId::new(0);
    const IDENTIFIER: &'static Ident = Ident::new_static("test:stone");
    const METADATA: &'static BlockMetadata = {
        static STATIC: BlockMetadata =
            BlockMetadata::new::<Stone, TestVersion>(GlobalBlockId::new(1), GlobalStateId::new(1));
        &STATIC
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Dirt;

impl BlockType<TestVersion> for Dirt {
    type Attributes = ();

    const ATTRDATA: &'static [(&'static str, TypeId)] = &[];
    const DEFAULT_STATE: RelativeStateId = RelativeStateId::new(0);
    const IDENTIFIER: &'static Ident = Ident::new_static("test:dirt");
    const METADATA: &'static BlockMetadata = {
        static STATIC: BlockMetadata =
            BlockMetadata::new::<Dirt, TestVersion>(GlobalBlockId::new(2), GlobalStateId::new(2));
        &STATIC
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Grass;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Snowy(bool);

impl BlockType<TestVersion> for Grass {
    type Attributes = Snowy;

    const ATTRDATA: &'static [(&'static str, TypeId)] = &[("snowy", TypeId::of::<Snowy>())];
    const DEFAULT_STATE: RelativeStateId = RelativeStateId::new(1);
    const IDENTIFIER: &'static Ident = Ident::new_static("test:grass");
    const METADATA: &'static BlockMetadata = {
        static STATIC: BlockMetadata =
            BlockMetadata::new::<Grass, TestVersion>(GlobalBlockId::new(3), GlobalStateId::new(3));
        &STATIC
    };
}

impl BlockAttribute for Snowy {
    const STATES: &'static [(&'static str, Self)] = &[("true", Self(true)), ("false", Self(false))];
}

impl BlockVersion for TestVersion {
    const BLOCKS: &'static OnceLock<BlockStorage> = {
        static STATIC: OnceLock<BlockStorage> = OnceLock::new();
        &STATIC
    };

    fn new_blocks() -> BlockStorage {
        static INDEX_SLICE: &[GlobalStateId] = &[
            Air::METADATA.global_id_default(),
            Stone::METADATA.global_id_default(),
            Dirt::METADATA.global_id_default(),
            Grass::METADATA.global_id_default(),
            Grass::METADATA.global_id_default(),
        ];

        static META_SLICE: &[&BlockMetadata] =
            &[Air::METADATA, Stone::METADATA, Dirt::METADATA, Grass::METADATA, Grass::METADATA];

        unsafe { BlockStorage::build::<TestVersion>(INDEX_SLICE, META_SLICE) }
    }

    fn resolve_block_identifier(ident: &Ident) -> Option<&'static BlockMetadata> {
        match ident.as_str() {
            "test:air" => Some(Air::METADATA),
            "test:stone" => Some(Stone::METADATA),
            "test:dirt" => Some(Dirt::METADATA),
            "test:grass" => Some(Grass::METADATA),
            _ => None,
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[test]
fn air() {
    let air = Block::new_default::<Air, TestVersion>();
    assert_eq!(air.global_id(), 0u32);
    assert_eq!(air.state_id(), 0u16);

    assert!(air.is_air());
    assert!(!air.is_solid());
    assert!(air.is_transparent());

    let mut attr_iter = air.get_attributes();
    assert_eq!(attr_iter.next(), None);

    let global = TestVersion::blocks();
    assert_eq!(global.get_block_by_state(GlobalStateId::new(0)), Some(air));

    assert!(Block::try_new_from::<Air, TestVersion>(RelativeStateId::new(0)).is_some());
    assert!(Block::try_new_from::<Air, TestVersion>(RelativeStateId::new(1)).is_none());
}

#[test]
fn stone() {
    let stone = Block::new_default::<Stone, TestVersion>();
    assert_eq!(stone.global_id(), 1u32);
    assert_eq!(stone.state_id(), 0u16);

    assert!(!stone.is_air());
    assert!(stone.is_solid());
    assert!(!stone.is_transparent());

    let mut attr_iter = stone.get_attributes();
    assert_eq!(attr_iter.next(), None);

    let global = TestVersion::blocks();
    assert_eq!(global.get_block_by_state(GlobalStateId::new(1)), Some(stone));

    assert!(Block::try_new_from::<Stone, TestVersion>(RelativeStateId::new(0)).is_some());
    assert!(Block::try_new_from::<Stone, TestVersion>(RelativeStateId::new(1)).is_none());
}

#[test]
fn dirt() {
    let dirt = Block::new_default::<Dirt, TestVersion>();
    assert_eq!(dirt.global_id(), 2u32);
    assert_eq!(dirt.state_id(), 0u16);

    assert!(!dirt.is_air());
    assert!(dirt.is_solid());
    assert!(!dirt.is_transparent());

    let mut attr_iter = dirt.get_attributes();
    assert_eq!(attr_iter.next(), None);

    let global = TestVersion::blocks();
    assert_eq!(global.get_block_by_state(GlobalStateId::new(2)), Some(dirt));

    assert!(Block::try_new_from::<Dirt, TestVersion>(RelativeStateId::new(0)).is_some());
    assert!(Block::try_new_from::<Dirt, TestVersion>(RelativeStateId::new(1)).is_none());
}

#[test]
fn grass() {
    let mut grassy = Block::new::<Grass, TestVersion>(Snowy(false));
    assert_eq!(Block::try_new_from::<Grass, TestVersion>(RelativeStateId::new(1)), Some(grassy));
    assert_eq!(Block::new_default::<Grass, TestVersion>(), grassy);
    assert_eq!(grassy.global_id(), 4u32);
    assert_eq!(grassy.state_id(), 1u16);

    assert!(!grassy.is_air());
    assert!(grassy.is_solid());
    assert!(!grassy.is_transparent());

    assert_eq!(grassy.get_attribute::<Snowy>(), Some(Snowy(false)));
    assert_eq!(grassy.set_attribute::<Snowy>(Snowy(true)), Some(Snowy(false)));
    assert_eq!(grassy.get_attribute::<Snowy>(), Some(Snowy(true)));
    assert_eq!(grassy.set_attribute::<Snowy>(Snowy(false)), Some(Snowy(true)));

    assert_eq!(grassy.get_attribute_str("snowy"), Some("false"));
    assert_eq!(grassy.set_attribute_str("snowy", "true"), Some("false"));
    assert_eq!(grassy.get_attribute_str("snowy"), Some("true"));
    assert_eq!(grassy.set_attribute_str("snowy", "false"), Some("true"));

    let mut attr_iter = grassy.get_attributes();
    assert_eq!(attr_iter.next(), Some(("snowy", "false")));
    assert_eq!(attr_iter.next(), None);

    let mut snowy = Block::new::<Grass, TestVersion>(Snowy(true));
    assert_eq!(Block::try_new_from::<Grass, TestVersion>(RelativeStateId::new(0)), Some(snowy));
    assert_eq!(snowy.global_id(), 3u32);
    assert_eq!(snowy.state_id(), 0u16);

    assert!(!snowy.is_air());
    assert!(snowy.is_solid());
    assert!(!snowy.is_transparent());

    assert_eq!(snowy.get_attribute::<Snowy>(), Some(Snowy(true)));
    assert_eq!(snowy.set_attribute::<Snowy>(Snowy(false)), Some(Snowy(true)));
    assert_eq!(snowy.get_attribute::<Snowy>(), Some(Snowy(false)));
    assert_eq!(snowy.set_attribute::<Snowy>(Snowy(true)), Some(Snowy(false)));

    assert_eq!(snowy.get_attribute_str("snowy"), Some("true"));
    assert_eq!(snowy.set_attribute_str("snowy", "false"), Some("true"));
    assert_eq!(snowy.get_attribute_str("snowy"), Some("false"));
    assert_eq!(snowy.set_attribute_str("snowy", "true"), Some("false"));

    let mut attr_iter = snowy.get_attributes();
    assert_eq!(attr_iter.next(), Some(("snowy", "true")));
    assert_eq!(attr_iter.next(), None);

    let global = TestVersion::blocks();
    assert_eq!(global.get_block_by_state(GlobalStateId::new(4)), Some(grassy));
    assert_eq!(global.get_block_by_state(GlobalStateId::new(3)), Some(snowy));

    assert!(Block::try_new_from::<Grass, TestVersion>(RelativeStateId::new(0)).is_some());
    assert!(Block::try_new_from::<Grass, TestVersion>(RelativeStateId::new(1)).is_some());
    assert!(Block::try_new_from::<Grass, TestVersion>(RelativeStateId::new(2)).is_none());
}

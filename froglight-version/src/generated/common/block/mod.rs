//! Generated block types, attributes, and metadata.
//!
//! Do not edit anything other than the macros in this file!
#![allow(clippy::all, reason = "Ignore all lints for generated code")]

macro_rules! generate {
    (@attributes $($ident:ident => [ $($str:literal => $val:ident),+ ] ),*) => {
        $(
            #[doc = concat!("The [`", stringify!($ident), "`] block attribute.")]
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub enum $ident {
                $(
                    #[doc = concat!("The `", stringify!($val), "` value")]
                    $val,
                )*
            }
            impl BlockAttribute for $ident {
                const STATES: &'static [(&'static str, Self)] = &[$(($str, Self::$val)),*];
            }
        )*
    };

    (@blocks $($ident:ident),* $(,)?) => {
        $(
            #[doc = concat!("The [`", stringify!($ident), "`] block type.")]
            #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
            pub struct $ident;
        )*

        /// An enum containing all vanilla block types.
        #[non_exhaustive]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum VanillaBlock {
            $(
                #[doc = concat!("The [`", stringify!($ident), "`] block type.")]
                $ident,
            )*
        }

        $(
            #[automatically_derived]
            impl From<$ident> for VanillaBlock {
                #[inline]
                fn from(_: $ident) -> Self {
                    VanillaBlock::$ident
                }
            }

            #[automatically_derived]
            impl PartialEq<VanillaBlock> for $ident {
                #[inline]
                fn eq(&self, other: &VanillaBlock) -> bool {
                    matches!(other, VanillaBlock::$ident)
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for VanillaBlock {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    matches!(self, VanillaBlock::$ident)
                }
            }

            #[automatically_derived]
            impl PartialEq<Block> for $ident {
                #[inline]
                fn eq(&self, other: &Block) -> bool {
                    other.is_block::<$ident>()
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for Block {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    self.is_block::<$ident>()
                }
            }
        )*

        #[automatically_derived]
        impl PartialEq<Block> for VanillaBlock {
            #[allow(unreachable_patterns, reason = "Nonexhaustive")]
            fn eq(&self, other: &Block) -> bool {
                match self {
                    $(
                        VanillaBlock::$ident => other.is_block::<$ident>(),
                    )*
                    _ => unreachable!("All variants of `VanillaBlock` should be covered in the match arms."),
                }
            }
        }
        #[automatically_derived]
        impl PartialEq<VanillaBlock> for Block {
            #[inline]
            fn eq(&self, other: &VanillaBlock) -> bool {
                PartialEq::<Block>::eq(other, self)
            }
        }
    };

    (@version $version:path, $($ident:ident => {
        ident: $string:literal,
        block: $block:literal,
        global: $global:literal,
        default: $default:literal,
        air: $air:literal,
        solid: $solid:literal,
        liquid: $liquid:literal,
        collision: $collision:literal,
        occlusion: $occlusion:literal,
        ty: [$($name:literal => $ty:ty),*],
        shape: $shape:tt
    }),*) => {
        $(
            #[automatically_derived]
            impl BlockType<$version> for $ident {
                type Attributes = ($($ty,)*);

                const ATTRDATA: &'static [(&'static str, core::any::TypeId)] = &[$(
                    ($name, core::any::TypeId::of::<$ty>()),
                )*];

                const METADATA: &'static BlockMetadata = &META_SLICE[$block];

                const IDENTIFIER: Identifier<'static> = Identifier::new_static($string);
                const DEFAULT_STATE: RelativeStateId = RelativeStateId::new($default);

                fn is_air(_: RelativeStateId) -> bool { $air }

                fn is_solid(_: RelativeStateId) -> bool { $solid }

                fn is_liquid(_: RelativeStateId) -> bool { $liquid }

                fn has_collision(_: RelativeStateId) -> bool { $collision }

                fn has_occlusion(_: RelativeStateId) -> bool { $occlusion }

                #[allow(unused, reason = "Automatically generated")]
                fn shape_of(state: RelativeStateId) -> BlockShape<'static> {
                    $shape.reborrow()
                }
            }
        )*

        const META_LENGTH: usize = $(($global - $global) + 1 +)* 0;
        static META_SLICE: [BlockMetadata; META_LENGTH] = [
            $(
                BlockMetadata::new::<$ident, $version>(
                    GlobalBlockId::new($block),
                    GlobalStateId::new($global),
                )
            ),*
        ];

        fn resolve_identifier(ident: &str) -> Option<&'static BlockMetadata> {
            hashify::map! {
                ident.as_bytes(),
                &'static BlockMetadata,
                $(
                    $string => <$ident as BlockType<$version>>::METADATA,
                )*
            }.map(|meta| &**meta)
        }
    };
    (@version @storage $version:path, $($ident:ident),*) => {
        impl BlockVersion for $version {
            const BLOCKS: &'static ::froglight_block::storage::BlockStorage = {
                static INDEX_SLICE: &'static [GlobalBlockId] = &[
                    $(<$ident as BlockType<$version>>::METADATA.block_id()),*
                ];

                static STATIC: ::froglight_block::storage::BlockStorage = ::froglight_block::storage::BlockStorage::build::<$version>(INDEX_SLICE, &META_SLICE);

                &STATIC
            };


            #[inline]
            fn resolve_block_identifier(ident: &str) -> Option<&'static BlockMetadata> {
                resolve_identifier(ident)
            }
        }
    };

    (@shape $( $ident:ident => $tt:tt )*) => {
        $(
            #[allow(missing_docs, unused, reason = "Automatically generated")]
            pub static $ident: &'static BlockShape<'static> = &$tt;
        )*
    };
}

pub(crate) use generate;

pub mod attribute;
pub mod block;
pub mod shape;

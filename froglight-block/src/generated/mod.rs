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
            impl $crate::block::BlockAttribute for $ident {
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
            impl PartialEq<$crate::block::Block> for $ident {
                #[inline]
                fn eq(&self, other: &$crate::block::Block) -> bool {
                    other.is_block::<$ident>()
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for $crate::block::Block {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    self.is_block::<$ident>()
                }
            }
        )*

        #[automatically_derived]
        impl PartialEq<$crate::block::Block> for VanillaBlock {
            #[allow(unreachable_patterns, reason = "Nonexhaustive")]
            fn eq(&self, other: &$crate::block::Block) -> bool {
                match self {
                    $(
                        VanillaBlock::$ident => other.is_block::<$ident>(),
                    )*
                    _ => unreachable!("All variants of `VanillaBlock` should be covered in the match arms."),
                }
            }
        }
        #[automatically_derived]
        impl PartialEq<VanillaBlock> for $crate::block::Block {
            #[inline]
            fn eq(&self, other: &VanillaBlock) -> bool {
                PartialEq::<$crate::block::Block>::eq(other, self)
            }
        }
    };

    (@version $version:ident, $($ident:ident => {
        ident: $string:literal,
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
            impl $crate::block::BlockType<$version> for $ident {
                type Attributes = ($($ty,)*);

                const ATTRDATA: &'static [(&'static str, core::any::TypeId)] = &[$(
                    ($name, core::any::TypeId::of::<$ty>()),
                )*];

                const METADATA: &'static $crate::block::BlockMetadata = {
                    static STATIC: $crate::block::BlockMetadata = $crate::block::BlockMetadata::new::<$ident, $version>(
                        $crate::state::GlobalBlockId::new(u16::MAX),
                        $crate::state::GlobalStateId::new($global),
                    );
                    &STATIC
                };

                const IDENTIFIER: &'static froglight_common::identifier::Ident = froglight_common::identifier::Ident::new_static($string);
                const DEFAULT_STATE: $crate::state::RelativeStateId = $crate::state::RelativeStateId::new($default);

                fn is_air(_: $crate::state::RelativeStateId) -> bool { $air }

                fn is_solid(_: $crate::state::RelativeStateId) -> bool { $solid }

                fn is_liquid(_: $crate::state::RelativeStateId) -> bool { $liquid }

                fn has_collision(_: $crate::state::RelativeStateId) -> bool { $collision }

                fn has_occlusion(_: $crate::state::RelativeStateId) -> bool { $occlusion }

                #[allow(unused, reason = "Automatically generated")]
                fn shape_of(state: $crate::state::RelativeStateId) -> &'static $crate::block::BlockShape<'static> {
                    $shape
                }
            }
        )*

        fn resolve_identifier(ident: &str) -> Option<&'static $crate::block::BlockMetadata> {
            hashify::map! {
                ident.as_bytes(),
                &'static $crate::block::BlockMetadata,
                $(
                    $string => <$ident as $crate::block::BlockType<$version>>::METADATA,
                )*
            }.map(|meta| &**meta)
        }
    };
    (@version @storage $version:ident, $($ident:ident),*) => {
        impl $crate::version::BlockVersion for $version {
            const BLOCKS: &'static $crate::version::OnceLock<$crate::storage::BlockStorage> = {
                static STATIC: $crate::version::OnceLock<$crate::storage::BlockStorage> = $crate::version::OnceLock::new();
                &STATIC
            };

            fn new_blocks() -> $crate::storage::BlockStorage {
                static INDEX_SLICE: &'static [$crate::state::GlobalStateId] = &[
                    $(<$ident as $crate::block::BlockType<$version>>::METADATA.global_id_default()),*
                ];

                static META_SLICE: &'static [&'static $crate::block::BlockMetadata] = &[
                    $(<$ident as $crate::block::BlockType<$version>>::METADATA),*
                ];

                unsafe { $crate::storage::BlockStorage::build::<Self>(INDEX_SLICE, META_SLICE) }
            }

            #[inline]
            fn resolve_block_identifier(ident: &froglight_common::prelude::Ident) -> Option<&'static $crate::block::BlockMetadata> {
                resolve_identifier(ident.as_str())
            }
        }
    };

    (@shape $( $ident:ident => $tt:tt )*) => {
        $(
            #[allow(missing_docs, unused, reason = "Automatically generated")]
            pub const $ident: &'static $crate::block::BlockShape<'static> = &$tt;
        )*
    };
}

pub mod attribute;
pub mod block;
pub mod shape;

// -------------------------------------------------------------------------------------------------
// Note: The following modules are automatically @generated.

#[cfg(feature = "v26_1")]
mod v26_1;
#[cfg(feature = "v26_2")]
mod v26_2;

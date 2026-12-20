//! Generated item types.
//!
//! Do not edit anything other than the macros in this file!
#![allow(clippy::all, reason = "Ignore all lints for generated code")]

#[expect(unused, reason = "WIP")]
macro_rules! generate {
    (@components) => {};

    (@items @single $ident:ident) => {
        #[doc = concat!("The [`", stringify!($ident), "`] item type.")]
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $ident;
    };
    (@items @single @block $ident:ident) => {
        cfg_select! {
            feature = "block" => {
                pub use $crate::generated::common::block::block::$ident;
            }
            _ => {
                #[doc = concat!("The [`", stringify!($ident), "`] item type.")]
                #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
                pub struct $ident;
            }
        }
    };
    (@items $($(@$attr:tt)? $ident:ident),* $(,)?) => {
        $(
            generate!(@items @single $(@$attr)? $ident);
        )*

        /// An enum containing all vanilla item types.
        #[non_exhaustive]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum VanillaItem {
            $(
                #[doc = concat!("The [`", stringify!($ident), "`] item type.")]
                $ident,
            )*
        }

        $(
            #[automatically_derived]
            impl From<$ident> for VanillaItem {
                #[inline]
                fn from(_: $ident) -> Self {
                    VanillaItem::$ident
                }
            }

            #[automatically_derived]
            impl PartialEq<VanillaItem> for $ident {
                #[inline]
                fn eq(&self, other: &VanillaItem) -> bool {
                    matches!(other, VanillaItem::$ident)
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for VanillaItem {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    matches!(self, VanillaItem::$ident)
                }
            }

            #[automatically_derived]
            impl PartialEq<Item> for $ident {
                #[inline]
                fn eq(&self, other: &Item) -> bool {
                    other.is_item::<$ident>()
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for Item {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    self.is_item::<$ident>()
                }
            }
        )*

        #[automatically_derived]
        impl PartialEq<Item> for VanillaItem {
            #[allow(unreachable_patterns, reason = "Nonexhaustive")]
            fn eq(&self, other: &Item) -> bool {
                match self {
                    $(
                        VanillaItem::$ident => other.is_item::<$ident>(),
                    )*
                    _ => unreachable!("All variants of `VanillaItem` should be covered in the match arms."),
                }
            }
        }
        #[automatically_derived]
        impl PartialEq<VanillaItem> for Item {
            #[inline]
            fn eq(&self, other: &VanillaItem) -> bool {
                PartialEq::<Item>::eq(other, self)
            }
        }
    };

    (@version $version:path, $($ident:ident => {
        ident: $string:literal,
        global: $global:literal
    }),*) => {
        $(
            impl ItemType<$version> for $ident {
                const METADATA: &'static ItemMetadata = &META_SLICE[$global];
            }
        )*

        const META_LENGTH: usize = $(($global - $global) + 1 +)* 0;
        #[allow(long_running_const_eval, reason = "Massive slice")]
        static META_SLICE: [ItemMetadata; META_LENGTH] = [
            $(
                ItemMetadata::new::<$ident, $version>(
                    Identifier::new_static($string),
                    GlobalItemId::new($global),
                    #[cfg(feature = "all-data")]
                    ::froglight_platform::types::LazyLock::new(ComponentData::empty)
                )
            ),*
        ];

        impl ItemVersion for $version {
            const ITEMS: &'static ::froglight_item::storage::ItemStorage = {
                static STATIC: ::froglight_item::storage::ItemStorage = ::froglight_item::storage::ItemStorage::build::<$version>(&META_SLICE);
                &STATIC
            };

            fn resolve_item_identifier(ident: &str) -> Option<&'static ItemMetadata> {
                hashify::map! {
                    ident.as_bytes(),
                    &'static ItemMetadata,
                    $(
                        $string => <$ident as ItemType<$version>>::METADATA,
                    )*
                }.map(|meta| &**meta)
            }
        }
    };
}

pub(crate) use generate;

pub mod component;
pub mod item;

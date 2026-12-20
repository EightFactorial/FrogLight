//! Generated biome types, attributes, and features.
//!
//! Do not edit anything other than the macros in this file!
#![allow(clippy::all, reason = "Ignore all lints for generated code")]

macro_rules! generate {
    (
        @attributes @single
        @newtype $ident_lit:literal $ident:ident Vec<$ty:ty>
        $(
            => { $( $extra_ident:ident { $( $extra_name:tt : $extra_ty:ty ),+ } ),+ }
        )?
    ) => {
        #[repr(transparent)]
        #[doc = concat!("The [`", stringify!($ident), "`] biome attribute type.")]
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        #[serde(transparent)]
        pub struct $ident(pub Vec<$ty>);
        $($(
            generate! {
                @attributes @struct
                $extra_ident { $( $extra_name : $extra_ty ),+ }
            }
        )*)*
    };
    (
        @attributes @single
        @newtype $ident_lit:literal $ident:ident $ty:ty
        $(
            => { $( $extra_ident:ident { $( $extra_name:tt : $extra_ty:ty ),+ } ),+ }
        )?
    ) => {
        #[repr(transparent)]
        #[doc = concat!("The [`", stringify!($ident), "`] biome attribute type.")]
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        #[serde(transparent)]
        pub struct $ident(pub $ty);
        $($(
            generate! {
                @attributes @struct
                $extra_ident { $( $extra_name : $extra_ty ),+ }
            }
        )*)*
    };

    (
        @attributes @single
        @object $ident_lit:literal $ident:ident
        { $( $field_name:tt : $field_ty:ty ),+ }
        $(
            => { $( $extra_ident:ident { $( $extra_name:tt : $extra_ty:ty ),+ } ),+ }
        )?
    ) => {
        #[doc = concat!("The [`", stringify!($ident), "`] biome attribute type.")]
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        pub struct $ident {
            $(
                #[doc = concat!("The `", stringify!($field_name), "` field")]
                #[serde(default)]
                pub $field_name: Option<$field_ty>
            ),+
        }
        $($(
            generate! {
                @attributes @struct
                $extra_ident { $( $extra_name : $extra_ty ),+ }
            }
        )*)*
    };

    (
        @attributes @struct
        $ident:ident { $( $field:ident : $ty:ty ),+ }
    ) => {
        #[doc = concat!("The [`", stringify!($ident), "`] attribute data type.")]
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        pub struct $ident {
            $(
                #[doc = concat!("The `", stringify!($field), "` field")]
                pub $field: $ty,
            )*
        }
    };

    (
        @attributes
        $(
            @$token:tt $ident_lit:literal $ident:ident
            $(
                $newtype_ty:ty
            )?
            $(
                { $( $field_name:tt : $field_ty:ty ),+ }
            )?
            $(
                => { $( $extra_ident:ident { $( $extra_name:tt : $extra_ty:ty ),+ } ),+ }
            )?
            ,
        )*
    )
    => {
        $(
            generate! {
                @attributes @single
                @$token $ident_lit $ident
                $($newtype_ty)?
                $({ $( $field_name : $field_ty ),+ })?
                $( => { $( $extra_ident { $( $extra_name : $extra_ty ),+ } ),+ } )?
            }

            impl AttributeType for $ident {
                const IDENTIFIER: Identifierifier<'static> = Identifierifier::new_static($ident_lit);

                #[inline]
                fn from_attribute_data(data: serde_json::Value) -> Result<Self, serde_json::Error> {
                    serde_json::from_value::<$ident>(data)
                }

                #[inline]
                fn to_attribute_data(self) -> Result<serde_json::Value, serde_json::Error> {
                    serde_json::to_value::<$ident>(self)
                }
            }
        )*
    };

    (@biomes $($ident:ident),* $(,)?) => {
        $(
            #[doc = concat!("The [`", stringify!($ident), "`] biome type.")]
            #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
            pub struct $ident;
        )*

        /// An enum containing all vanilla biome types.
        #[non_exhaustive]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum VanillaBiome {
            $(
                #[doc = concat!("The [`", stringify!($ident), "`] biome type.")]
                $ident,
            )*
        }

        $(
            #[automatically_derived]
            impl From<$ident> for VanillaBiome {
                #[inline]
                fn from(_: $ident) -> Self {
                    VanillaBiome::$ident
                }
            }

            #[automatically_derived]
            impl PartialEq<VanillaBiome> for $ident {
                #[inline]
                fn eq(&self, other: &VanillaBiome) -> bool {
                    matches!(other, VanillaBiome::$ident)
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for VanillaBiome {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    matches!(self, VanillaBiome::$ident)
                }
            }

            #[automatically_derived]
            impl PartialEq<Biome> for $ident {
                #[inline]
                fn eq(&self, other: &Biome) -> bool {
                    other.is_biome::<$ident>()
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for Biome {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    self.is_biome::<$ident>()
                }
            }
        )*

        #[automatically_derived]
        impl PartialEq<Biome> for VanillaBiome {
            #[allow(unreachable_patterns, reason = "Nonexhaustive")]
            fn eq(&self, other: &Biome) -> bool {
                match self {
                    $(
                        VanillaBiome::$ident => other.is_biome::<$ident>(),
                    )*
                    _ => unreachable!("All variants of `VanillaBiome` should be covered in the match arms."),
                }
            }
        }
        #[automatically_derived]
        impl PartialEq<VanillaBiome> for Biome {
            #[inline]
            fn eq(&self, other: &VanillaBiome) -> bool {
                PartialEq::<Biome>::eq(other, self)
            }
        }
    };

    (@feature) => {};

    (@version $version:path, $($ident:ident => {
        ident: $string:literal,
        global: $global:literal,
        prop: { foliage: $foliage:literal, dry_foliage: $dry_foliage:literal, grass: $grass:literal, water: $water:literal, precip: $precip:literal, temp: $temp:literal, downfall: $downfall:literal },
        attr: { $(  $ty:ty : $tt:tt  ),* }
    }),*) => {
        $(
            impl BiomeType<$version> for $ident {
                const METADATA: &'static BiomeMetadata = &META_SLICE[$global];
            }
        )*

        const META_LENGTH: usize = $(($global - $global) + 1 +)* 0;
        static META_SLICE:  [BiomeMetadata; META_LENGTH] = [
            $(
                BiomeMetadata::new::<$ident, $version>(
                    Identifier::new_static($string),
                    GlobalBiomeId::new($global),

                    $foliage, $dry_foliage, $grass, $water, $precip, $temp, $downfall,
                )
            ),*
        ];

        impl BiomeVersion for $version {
            const BIOMES: &'static ::froglight_biome::storage::BiomeStorage = {
                static STATIC: ::froglight_biome::storage::BiomeStorage = ::froglight_biome::storage::BiomeStorage::build::<$version>(&META_SLICE);
                &STATIC
            };

            fn resolve_biome_identifier(ident: &str) -> Option<&'static BiomeMetadata> {
                hashify::map! {
                    ident.as_bytes(),
                    &'static BiomeMetadata,
                    $(
                        $string => <$ident as BiomeType<$version>>::METADATA,
                    )*
                }.map(|meta| &**meta)
            }
        }
    };
}

pub(crate) use generate;

pub mod biome;

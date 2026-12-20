//! Generated entity types, data types, and metadata.
//!
//! Do not edit anything other than the macros in this file!
#![allow(clippy::all, unused, reason = "Ignore all lints for generated code")]

#[cfg(feature = "bevy")]
use core::any::TypeId;

#[cfg(feature = "bevy")]
use bevy_ecs::{component::Component, lifecycle::HookContext, world::DeferredWorld};

macro_rules! generate {
    (@components $($ident:ident($ty:ty) = $variant:ident),* ) => {
        $(
            #[repr(transparent)]
            #[derive(Debug, Clone, PartialEq)]
            #[doc = concat!("The ", stringify!($ident), " entity component.")]
            #[cfg_attr(feature = "bevy", derive(bevy_ecs::component::Component), component(immutable))]
            #[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect), reflect(opaque))]
            #[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq, Component))]
            pub struct $ident(pub $ty);

            impl core::ops::Deref for $ident {
                type Target = $ty;

                #[inline]
                fn deref(&self) -> &Self::Target { &self.0 }
            }
            impl core::ops::DerefMut for $ident {
                #[inline]
                fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
            }

            impl From<$ty> for $ident {
                #[inline]
                fn from(value: $ty) -> Self { $ident(value) }
            }
            impl From<$ident> for $ty {
                #[inline]
                fn from(value: $ident) -> Self { value.0 }
            }
        )*
    };

    (@datatypes $( $name:ident => $ident:ident( $(#[ $($attr:tt)* ])? $ty:ty) ),* $(,)?) => {
        /// An enum containing all entity data types.
        #[repr(u8)]
        #[non_exhaustive]
        #[derive(Debug, Clone, PartialEq)]
        #[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect))]
        #[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq))]
        pub enum EntityDataType {
            $(
                #[doc = concat!("The `", stringify!($ty), "` data type.")]
                $ident($(#[ $($attr)* ])? $ty),
            )*
        }

        impl EntityDataType {
            /// Get the name of this data type.
            #[must_use]
            pub const fn variant_name(&self) -> &'static str {
                match self {
                    $(
                        EntityDataType::$ident(_) => stringify!($ident),
                    )*
                }
            }

            $(
                #[must_use]
                #[doc = concat!("Get the value of this data type as a `",stringify!($ty),"`, if it is one.\n\nOtherwise, returns `None`.")]
                pub fn $name(&self) -> Option<&$ty> {
                    if let EntityDataType::$ident(value) = self {
                        Some(value)
                    } else {
                        None
                    }
                }
            )*
        }
    };
    (@entities $($ident:ident),* $(,)?) => {
        $(
            #[doc = concat!("The [`", stringify!($ident), "`] entity type.")]
            #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
            #[cfg_attr(feature = "bevy", derive(bevy_ecs::component::Component, bevy_reflect::Reflect))]
            #[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq, Hash, Component))]
            pub struct $ident;
        )*

        /// An enum containing all vanilla entity types.
        #[repr(u8)]
        #[non_exhaustive]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "bevy", derive(bevy_ecs::component::Component, bevy_reflect::Reflect))]
        #[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq, Hash, Component))]
        pub enum VanillaEntity {
            $(
                #[doc = concat!("The [`", stringify!($ident), "`] entity type.")]
                $ident,
            )*
        }

        $(
            #[automatically_derived]
            impl From<$ident> for VanillaEntity {
                #[inline]
                fn from(_: $ident) -> Self {
                    VanillaEntity::$ident
                }
            }

            #[automatically_derived]
            impl PartialEq<VanillaEntity> for $ident {
                #[inline]
                fn eq(&self, other: &VanillaEntity) -> bool {
                    matches!(other, VanillaEntity::$ident)
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for VanillaEntity {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    matches!(self, VanillaEntity::$ident)
                }
            }

            #[automatically_derived]
            impl PartialEq<EntityBundle> for $ident {
                #[inline]
                fn eq(&self, other: &EntityBundle) -> bool {
                    other.is_entity::<$ident>()
                }
            }
            #[automatically_derived]
            impl PartialEq<$ident> for EntityBundle {
                #[inline]
                fn eq(&self, _: &$ident) -> bool {
                    self.is_entity::<$ident>()
                }
            }
        )*

        #[automatically_derived]
        impl PartialEq<EntityBundle> for VanillaEntity {
            #[allow(unreachable_patterns, reason = "Nonexhaustive")]
            fn eq(&self, other: &EntityBundle) -> bool {
                match self {
                    $(
                        VanillaEntity::$ident => other.is_entity::<$ident>(),
                    )*
                    _ => unreachable!("All variants of `VanillaEntity` should be covered in the match arms."),
                }
            }
        }
        #[automatically_derived]
        impl PartialEq<VanillaEntity> for EntityBundle {
            #[inline]
            fn eq(&self, other: &VanillaEntity) -> bool {
                PartialEq::<EntityBundle>::eq(other, self)
            }
        }
    };

    (@version $version:path, datatypes: { $($datatype:ident($dataty:ty) = $dataid:literal),* },
        $(
            $ident:ident => {
                ident: $string:literal,
                global: $global:literal,
                size: [$width:literal, $height:literal],
                eye_height: $eye_height:literal,
                components: [
                    $($component:ident = $componentid:literal),*
                ]
            }
        ),*
    ) => {
        $(
            #[automatically_derived]
            impl EntityType<$version> for $ident {
                const METADATA: &'static EntityMetadata = &META_SLICE[$global];

                const COMPONENTS: &'static [core::any::TypeId] = &[
                    $(
                        core::any::TypeId::of::<$component>(),
                    )*
                ];

                const DATASET: EntityDataSet<'static> = EntityDataSet::new_slice(&[]);

                #[cfg(feature = "bevy")]
                #[allow(unused, reason = "Generated code")]
                fn inspect_reflect(dataset: &EntityDataSet, f: &mut dyn FnMut(&dyn bevy_reflect::Reflect)) {
                    f(&Self);

                    for (index, data) in dataset.to_ref().iter() {
                        match index {
                            // $(
                            //     $componentid if let Some(component) = <$component as EntityComponentType>::try_from_data(data) => {
                            //         f(&component);
                            //     }
                            // )*
                            _ => {},
                        }
                    }
                }
            }
        )*

        const META_LENGTH: usize = $(($global - $global) + 1 +)* 0;
        static META_SLICE: [EntityMetadata; META_LENGTH] = [
            $(
                EntityMetadata::new::<$ident, $version>(
                    Identifier::new_static($string),
                    GlobalEntityId::new($global),
                    [$width, $height],
                    $eye_height,
                )
            ),*
        ];

        impl EntityVersion for $version {
            const ENTITIES: &'static ::froglight_entity::storage::EntityStorage = {
                static STATIC: ::froglight_entity::storage::EntityStorage = ::froglight_entity::storage::EntityStorage::build::<$version>(&META_SLICE);
                &STATIC
            };

            fn resolve_entity_identifier(ident: &str) -> Option<&'static EntityMetadata> {
                hashify::map! {
                    ident.as_bytes(),
                    &'static EntityMetadata,
                    $(
                        $string => <$ident as EntityType<$version>>::METADATA,
                    )*
                }.map(|meta| &**meta)
            }
        }
    };
}

pub(crate) use generate;

pub mod component;
pub mod datatype;
pub mod entity;

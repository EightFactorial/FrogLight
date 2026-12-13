use alloc::string::String;
use core::{
    hash::Hash,
    ops::{Deref, DerefMut},
};

#[cfg(feature = "serde")]
use base64::prelude::*;
#[cfg(feature = "bevy")]
use bevy_reflect::{Reflect, std_traits::ReflectDefault};
#[cfg(all(feature = "bevy", feature = "serde"))]
use bevy_reflect::{ReflectDeserialize, ReflectSerialize};
#[cfg(feature = "serde")]
use froglight_platform::crates::serde::{Deserialize, Serialize, de::DeserializeOwned};
use froglight_platform::types::IndexMap;
#[cfg(feature = "serde")]
use serde_json::Error as JsonError;

/// A set of [`ProfileProperty`]s associated with a
/// [`PlayerProfile`](super::PlayerProfile).
#[repr(transparent)]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "bevy", derive(Reflect))]
#[cfg_attr(feature = "bevy", reflect(Debug, Default, Clone, PartialEq))]
#[cfg_attr(all(feature = "bevy", feature = "serde"), reflect(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(crate = "froglight_platform::crates::serde", transparent))]
pub struct ProfilePropertySet(IndexMap<String, ProfileProperty>);

/// A property associated with a [`PlayerProfile`](super::PlayerProfile).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "bevy", derive(Reflect))]
#[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq, Hash))]
#[cfg_attr(all(feature = "bevy", feature = "serde"), reflect(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(crate = "froglight_platform::crates::serde"))]
pub struct ProfileProperty {
    /// The value of the property.
    pub value: String,
    /// An optional signature.
    pub signature: Option<String>,
}

impl ProfilePropertySet {
    /// Creates a new, empty [`ProfilePropertySet`].
    ///
    /// Does not allocate.
    #[must_use]
    pub fn new() -> Self { Self::new_from(IndexMap::default()) }

    /// Creates a new [`ProfilePropertySet`] from the given [`IndexMap`].
    #[inline]
    #[must_use]
    pub const fn new_from(map: IndexMap<String, ProfileProperty>) -> Self { Self(map) }

    /// Creates a new [`ProfilePropertySet`] with the given capacity.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self::new_from(IndexMap::with_capacity_and_hasher(capacity, <_>::default()))
    }

    /// Returns `true` if the set contains no properties.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool { self.0.is_empty() }

    /// Get a property from the set by its key,
    /// deserializing it into the given type.
    ///
    /// # Errors
    ///
    /// Returns an error if the property is not valid base64,
    /// or it cannot be deserialized into the given type.
    #[cfg(feature = "serde")]
    pub fn get_property<T: ProfilePropertyItem>(&self) -> Result<Option<T>, JsonError> {
        self.0
            .get(T::PROPERTY_KEY)
            .map_or(Ok(None), |property| T::from_property(property).map(Some))
    }

    /// Insert a property into the set, signing it with the given function.
    ///
    /// If a property with the same key already exists,
    /// it will be replaced and returned.
    ///
    /// If you don't want to sign the property, use
    /// [`ProfilePropertySet::insert_property_unsigned`] instead.
    ///
    /// # Errors
    ///
    /// Returns an error if the property cannot be serialized.
    #[cfg(feature = "serde")]
    pub fn insert_property<T: ProfilePropertyItem, F: FnOnce(&str) -> String>(
        &mut self,
        item: &T,
        signer: F,
    ) -> Result<Option<ProfileProperty>, JsonError> {
        let property = item.to_property(signer)?;
        Ok(self.0.insert(String::from(T::PROPERTY_KEY), property))
    }

    /// Insert a property into the set without signing it.
    ///
    /// If a property with the same key already exists,
    /// it will be replaced and returned.
    ///
    /// # Errors
    ///
    /// Returns an error if the property cannot be serialized.
    #[cfg(feature = "serde")]
    pub fn insert_property_unsigned<T: ProfilePropertyItem>(
        &mut self,
        item: &T,
    ) -> Result<Option<ProfileProperty>, JsonError> {
        let property = item.to_property_unsigned()?;
        Ok(self.0.insert(String::from(T::PROPERTY_KEY), property))
    }

    /// Get a reference to the underlying [`IndexMap`] of properties.
    #[inline]
    #[must_use]
    pub const fn as_map(&self) -> &IndexMap<String, ProfileProperty> { &self.0 }

    /// Get a mutable reference to the underlying [`IndexMap`] of properties.
    #[inline]
    #[must_use]
    pub const fn as_map_mut(&mut self) -> &mut IndexMap<String, ProfileProperty> { &mut self.0 }
}

impl Deref for ProfilePropertySet {
    type Target = IndexMap<String, ProfileProperty>;

    #[inline]
    fn deref(&self) -> &Self::Target { self.as_map() }
}
impl DerefMut for ProfilePropertySet {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target { self.as_map_mut() }
}

// -------------------------------------------------------------------------------------------------

/// A trait for types that can be used in a [`ProfilePropertySet`].
#[cfg(feature = "serde")]
pub trait ProfilePropertyItem: Serialize + DeserializeOwned + Sized {
    /// The key of the property.
    const PROPERTY_KEY: &'static str;

    /// Creates an item from a [`ProfileProperty`].
    ///
    /// # Errors
    ///
    /// Returns an error if the property is not valid base64,
    /// or it cannot be deserialized into the item.
    fn from_property(property: &ProfileProperty) -> Result<Self, JsonError> {
        let decoded = BASE64_STANDARD.decode(&property.value).map_err(|_| {
            <JsonError as froglight_platform::crates::serde::de::Error>::custom("invalid base64")
        })?;

        #[cfg(feature = "tracing")]
        if let Ok(str) = core::str::from_utf8(decoded.as_slice()) {
            tracing::debug!("Decoded \"{}\": {str}", Self::PROPERTY_KEY);
        } else {
            tracing::debug!("Decoded \"{}\": <binary>", Self::PROPERTY_KEY);
        }

        serde_json::from_slice::<Self>(&decoded)
    }

    /// Create a [`ProfileProperty`] from the item without signing it.
    ///
    /// # Errors
    ///
    /// Returns an error if the item cannot be serialized.
    fn to_property_unsigned(&self) -> Result<ProfileProperty, JsonError> {
        serde_json::to_string_pretty(self)
            .map(|value| ProfileProperty { value: BASE64_STANDARD.encode(value), signature: None })
    }

    /// Create a [`ProfileProperty`] from the item,
    /// signing it with the given function.
    ///
    /// # Errors
    ///
    /// Returns an error if the item cannot be serialized.
    fn to_property<F: FnOnce(&str) -> String>(
        &self,
        signer: F,
    ) -> Result<ProfileProperty, JsonError> {
        serde_json::to_string_pretty(self).map(|mut value| {
            value = BASE64_STANDARD.encode(value);
            ProfileProperty { signature: Some(signer(&value)), value }
        })
    }
}

//! TODO
#![allow(clippy::wildcard_imports, reason = "Super")]

use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

/// A [`serde`] wrapper around [`froglight_snbt`]
/// that serializes and deserializes values as SNBT.
///
/// # Examples
///
/// ```rust,ignore
/// use froglight_packet::adapter;
/// use froglight_protocol as proto;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct Outer {
///     #[serde(with = "froglight_packet::adapter::snbt")]
///     inner: AsJson,
/// }
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct AsJson {
///     value: String,
/// }
///
/// let value = Outer { inner: AsJson { value: String::from("42") } };
///
/// let bytes = proto::to_vec(&value).unwrap();
/// let parsed = proto::from_slice::<Outer>(&bytes).unwrap();
///
/// assert_eq!(
///     bytes, // {"value":"42"}
///     [14, b'{', b'\"', b'v', b'a', b'l', b'u', b'e', b'"', b':', b'\"', b'4', b'2', b'"', b'}']
/// );
/// assert_eq!(value, parsed);
/// ```
pub mod snbt {
    pub use ::froglight_snbt;
    use serde::de::DeserializeOwned;

    use super::*;

    /// A [`serde`] wrapper around [`froglight_snbt`]
    /// that serializes and deserializes values as SNBT.
    ///
    /// See the [`snbt`](crate::adapter::snbt) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to serialize.
    pub fn serialize<T: Serialize, S: Serializer>(value: &T, ser: S) -> Result<S::Ok, S::Error> {
        let string = froglight_snbt::to_string(value).map_err(ser::Error::custom)?;
        ser.serialize_str(&string)
    }

    /// A [`serde`] wrapper around [`froglight_snbt`]
    /// that serializes and deserializes values as SNBT.
    ///
    /// See the [`snbt`](crate::adapter::snbt) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to deserialize.
    pub fn deserialize<'de, T: DeserializeOwned, D: Deserializer<'de>>(
        de: D,
    ) -> Result<T, D::Error> {
        let str: alloc::borrow::Cow<'_, str> = <alloc::borrow::Cow<'de, str>>::deserialize(de)?;
        froglight_snbt::from_str::<T>(&str).map_err(de::Error::custom)
    }
}

/// A [`serde`] wrapper around [`froglight_snbt`]
/// that serializes and deserializes values as SNBT.
///
/// # Examples
///
/// ```rust,ignore
/// use froglight_packet::adapter;
/// use froglight_protocol as proto;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct Outer {
///     #[serde(with = "froglight_packet::adapter::snbt")]
///     inner: AsJson,
/// }
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct AsJson {
///     value: String,
/// }
///
/// let value = Outer { inner: AsJson { value: String::from("42") } };
///
/// let bytes = proto::to_vec(&value).unwrap();
/// let parsed = proto::from_slice::<Outer>(&bytes).unwrap();
///
/// assert_eq!(
///     bytes, // {"value":"42"}
///     [14, b'{', b'\"', b'v', b'a', b'l', b'u', b'e', b'"', b':', b'\"', b'4', b'2', b'"', b'}']
/// );
/// assert_eq!(value, parsed);
/// ```
pub mod snbt_borrowed {
    pub use ::froglight_snbt;

    use super::*;

    /// A [`serde`] wrapper around [`froglight_snbt`]
    /// that serializes and deserializes values as SNBT.
    ///
    /// See the [`snbt_borrowed`](crate::adapter::snbt_borrowed) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to serialize.
    pub fn serialize<T: Serialize, S: Serializer>(value: &T, ser: S) -> Result<S::Ok, S::Error> {
        let string = froglight_snbt::to_string(value).map_err(ser::Error::custom)?;
        ser.serialize_str(&string)
    }

    /// A [`serde`] wrapper around [`froglight_snbt`]
    /// that serializes and deserializes values as SNBT.
    ///
    /// See the [`snbt_borrowed`](crate::adapter::snbt_borrowed) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to deserialize.
    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
        de: D,
    ) -> Result<T, D::Error> {
        let str = <&'de str>::deserialize(de)?;
        froglight_snbt::from_str::<T>(str).map_err(de::Error::custom)
    }
}

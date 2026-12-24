//! TODO
#![allow(clippy::wildcard_imports, reason = "Super")]
#![allow(unused_imports, reason = "Used depending on features")]

use serde_core::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

/// A [`serde`] wrapper around [`serde_json`]
/// that serializes and deserializes values as JSON strings.
///
/// # Examples
///
/// ```rust
/// use froglight_protocol::{self as proto, adapter};
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct Outer {
///     #[serde(with = "froglight_protocol::adapter::json")]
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
#[cfg(feature = "json")]
pub mod json {
    pub use ::serde_json;
    use serde_core::de::DeserializeOwned;

    use super::*;

    /// A [`serde`] wrapper around [`serde_json`]
    /// that serializes and deserializes values as JSON strings.
    ///
    /// See the [`json`](crate::adapter::json) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to serialize.
    pub fn serialize<T: Serialize, S: Serializer>(value: &T, ser: S) -> Result<S::Ok, S::Error> {
        let string = serde_json::to_string(value).map_err(ser::Error::custom)?;
        ser.serialize_str(&string)
    }

    /// A [`serde`] wrapper around [`serde_json`]
    /// that serializes and deserializes values as JSON strings.
    ///
    /// See the [`json`](crate::adapter::json) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to deserialize.
    pub fn deserialize<'de, T: DeserializeOwned, D: Deserializer<'de>>(
        de: D,
    ) -> Result<T, D::Error> {
        let str = <alloc::borrow::Cow<'de, str>>::deserialize(de)?;
        serde_json::from_str::<T>(&str).map_err(de::Error::custom)
    }
}

/// A [`serde`] wrapper around [`serde_json`]
/// that serializes and deserializes values as JSON strings.
///
/// # Examples
///
/// ```rust
/// use froglight_protocol::{self as proto, adapter};
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct Outer {
///     #[serde(with = "froglight_protocol::adapter::json")]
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
#[cfg(feature = "json")]
pub mod json_borrowed {
    pub use ::serde_json;

    use super::*;

    /// A [`serde`] wrapper around [`serde_json`]
    /// that serializes and deserializes values as JSON strings.
    ///
    /// See the [`json_borrowed`](crate::adapter::json_borrowed) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to serialize.
    pub fn serialize<T: Serialize, S: Serializer>(value: &T, ser: S) -> Result<S::Ok, S::Error> {
        let string = serde_json::to_string(value).map_err(ser::Error::custom)?;
        ser.serialize_str(&string)
    }

    /// A [`serde`] wrapper around [`serde_json`]
    /// that serializes and deserializes values as JSON strings.
    ///
    /// See the [`json_borrowed`](crate::adapter::json_borrowed) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to deserialize.
    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
        de: D,
    ) -> Result<T, D::Error> {
        let str = <&'de str>::deserialize(de)?;
        serde_json::from_str::<T>(str).map_err(de::Error::custom)
    }
}

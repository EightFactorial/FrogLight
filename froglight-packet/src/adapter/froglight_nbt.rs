//! TODO
#![allow(clippy::wildcard_imports, reason = "Super")]

use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

/// A [`serde`] wrapper around [`froglight_nbt`]
/// that serializes and deserializes values as NBT.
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
///     #[serde(with = "froglight_packet::adapter::nbt")]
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
pub mod nbt {
    pub use ::froglight_nbt;
    use serde::de::DeserializeOwned;

    use super::*;

    /// A [`serde`] wrapper around [`froglight_nbt`]
    /// that serializes and deserializes values as NBT.
    ///
    /// See the [`nbt`](crate::adapter::nbt) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to serialize.
    pub fn serialize<T: Serialize, S: Serializer>(_value: &T, _ser: S) -> Result<S::Ok, S::Error> {
        todo!();
        // let vec = froglight_nbt::to_vec(value).map_err(ser::Error::custom)?;
        // ser.serialize_bytes(&vec)
    }

    /// A [`serde`] wrapper around [`froglight_nbt`]
    /// that serializes and deserializes values as NBT.
    ///
    /// See the [`nbt`](crate::adapter::nbt) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to deserialize.
    pub fn deserialize<'de, T: DeserializeOwned, D: Deserializer<'de>>(
        _de: D,
    ) -> Result<T, D::Error> {
        todo!();
        // let bytes = <alloc::borrow::Cow<'de, [u8]>>::deserialize(de)?;
        // froglight_nbt::from_slice::<T>(&bytes).map_err(de::Error::custom)
    }
}

/// A [`serde`] wrapper around [`froglight_nbt`]
/// that serializes and deserializes values as NBT.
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
///     #[serde(with = "froglight_packet::adapter::nbt")]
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
pub mod nbt_borrowed {
    pub use ::froglight_nbt;

    use super::*;

    /// A [`serde`] wrapper around [`froglight_nbt`]
    /// that serializes and deserializes values as NBT.
    ///
    /// See the [`nbt_borrowed`](crate::adapter::nbt_borrowed) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to serialize.
    pub fn serialize<T: Serialize, S: Serializer>(_value: &T, _ser: S) -> Result<S::Ok, S::Error> {
        todo!();
        // let vec =
        // froglight_nbt::to_vec(value).map_err(ser::Error::custom)?;
        // ser.serialize_bytes(&vec)
    }

    /// A [`serde`] wrapper around [`froglight_nbt`]
    /// that serializes and deserializes values as NBT.
    ///
    /// See the [`nbt_borrowed`](crate::adapter::nbt_borrowed) module for more details.
    ///
    /// # Errors
    ///
    /// Returns an error if the value fails to deserialize.
    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
        _de: D,
    ) -> Result<T, D::Error> {
        todo!();
        // let bytes = <&'de [u8]>::deserialize(de)?;
        // froglight_nbt::from_slice::<T>(bytes).map_err(de::Error::custom)
    }
}

//! TODO

use serde_core::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

pub use crate::prelude::*;

impl Serialize for Identifier<'_> {
    #[inline]
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        borrowed::serialize::<S>(self, ser)
    }
}

#[cfg(feature = "alloc")]
impl<'de> Deserialize<'de> for Identifier<'_> {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        <&'de str as Deserialize>::deserialize(de)
            .and_then(|s| Identifier::new_owned(s).map_err(|(_, err)| Error::custom(err)))
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(not(feature = "alloc"))]
impl<'de> Deserialize<'de> for Identifier<'de> {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        borrowed::deserialize::<D>(de)
    }
}

/// A module for serializing and deserializing borrowed
/// [`Identifier<'static>`]s.
///
/// # Examples
///
/// ```rust
/// use froglight_common::prelude::*;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct Borrowed<'a> {
///     #[serde(borrow, with = "froglight_common::identifier::serde::borrowed")]
///     text: Identifier<'a>,
/// }
/// ```
#[allow(clippy::wildcard_imports, reason = "Module")]
#[expect(clippy::missing_errors_doc, reason = "Ignored")]
pub mod borrowed {
    use super::*;

    /// A helper function to serialize borrowed [`Identifier`]s.
    pub fn serialize<S: Serializer>(ident: &Identifier<'_>, ser: S) -> Result<S::Ok, S::Error> {
        Serialize::serialize(ident.as_str(), ser)
    }

    /// A helper function to serialize borrowed [`Identifier`]s.
    pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<Identifier<'de>, D::Error> {
        <&'de str as Deserialize>::deserialize(de)
            .and_then(|s| Identifier::new_borrowed(s).map_err(Error::custom))
    }
}

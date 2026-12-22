//! TODO

use serde_core::{Deserialize, Deserializer, Serialize, Serializer};

use crate::prelude::*;

/// A module for serializing and deserializing owned [`Text<'static>`]s.
///
/// # Examples
///
/// ```rust
/// use froglight_text::prelude::*;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct Owned {
///     #[serde(with = "froglight_text::text::serde::owned")]
///     text: Text<'static>,
/// }
/// ```
#[allow(clippy::wildcard_imports, reason = "Module")]
#[expect(clippy::missing_errors_doc, reason = "Ignored")]
pub mod owned {
    use super::*;

    /// A helper function to serialize an owned [`Text`] instance.
    pub fn serialize<S: Serializer>(text: &Text<'_>, ser: S) -> Result<S::Ok, S::Error> {
        <Text as Serialize>::serialize(text, ser)
    }

    /// A helper function to deserialize an owned [`Text`] instance.
    pub fn deserialize<'a, 'de, D: Deserializer<'de>>(de: D) -> Result<Text<'a>, D::Error> {
        <Text as Deserialize<'de>>::deserialize(de).map(Text::into_owned)
    }
}

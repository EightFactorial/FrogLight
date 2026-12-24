//! TODO

use core::{fmt, marker::PhantomData};

use serde_core::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, IgnoredAny, MapAccess, Visitor},
    ser::SerializeStruct,
};

use crate::prelude::*;

impl Serialize for Text<'_> {
    #[inline]
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        borrowed::serialize::<S>(self, ser)
    }
}

impl<'de> Deserialize<'de> for Text<'_> {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        borrowed::deserialize::<D>(de).map(Text::into_owned)
    }
}

// -------------------------------------------------------------------------------------------------

/// A module for serializing and deserializing borrowed [`Text<'a>`]s.
///
/// # Examples
///
/// ```rust
/// use froglight_text::prelude::*;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// struct Borrowed<'a> {
///     #[serde(borrow, with = "froglight_text::text::serde::borrowed")]
///     text: Text<'a>,
/// }
/// ```
#[allow(clippy::wildcard_imports, reason = "Module")]
#[expect(clippy::missing_errors_doc, reason = "Ignored")]
#[expect(clippy::elidable_lifetime_names, reason = "Ignored")]
pub mod borrowed {
    use alloc::borrow::Cow;

    use super::*;

    /// A helper function to serialize borrowed [`Text`].
    pub fn serialize<'a, S: Serializer>(text: &Text<'a>, ser: S) -> Result<S::Ok, S::Error> {
        let mut ser = ser.serialize_struct("Text", serialize_fields(text))?;

        text.content.serialize_inline::<S>(&mut ser)?;
        text.style.serialize_inline::<S>(&mut ser)?;
        text.action.serialize_inline::<S>(&mut ser)?;

        if !text.children.is_empty() {
            ser.serialize_field("extra", &text.children)?;
        }

        ser.end()
    }

    #[inline]
    #[must_use]
    const fn serialize_fields(text: &Text<'_>) -> usize {
        text.content.serialize_fields()
            + text.style.serialize_fields()
            + text.action.serialize_fields()
            + (match text.children {
                Cow::Borrowed(c) => (!c.is_empty()) as usize,
                Cow::Owned(ref c) => (!c.is_empty()) as usize,
            })
    }

    // ---

    /// A helper function to deserialize borrowed [`Text`].
    pub fn deserialize<'a, 'de: 'a, D: Deserializer<'de>>(de: D) -> Result<Text<'a>, D::Error> {
        struct TextVisitor<'a>(PhantomData<&'a ()>);

        impl<'de> Visitor<'de> for TextVisitor<'de> {
            type Value = Text<'de>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a text object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut content = crate::text::content::ContentBuilder::new();
                let mut action = crate::text::action::ActionBuilder::new();
                let mut style = TextStyle::new();

                let mut children_set = false;
                let mut children = Cow::<'de, [_]>::Borrowed(&[]);

                while let Some(key) = map.next_key::<Cow<'de, str>>()? {
                    let key = key.as_ref();

                    if let Some(()) = content.deserialize_field(key, &mut map)? {
                        continue;
                    }
                    if let Some(()) = style.deserialize_field(key, &mut map)? {
                        continue;
                    }
                    if let Some(()) = action.deserialize_field(key, &mut map)? {
                        continue;
                    }

                    if key == "extra" {
                        if children_set {
                            return Err(Error::duplicate_field("extra"));
                        }
                        children_set = true;
                        children = Cow::Owned(map.next_value()?);
                        continue;
                    }

                    #[cfg(feature = "tracing")]
                    tracing::warn!("Unrecognized Text field: {key:?}");
                    let IgnoredAny = map.next_value::<IgnoredAny>()?;
                }

                Ok(Text {
                    style,
                    children,
                    content: content.end::<A>()?,
                    action: action.end::<A>()?,
                })
            }
        }

        de.deserialize_map(TextVisitor(PhantomData)).map(Text::into_borrowed)
    }
}

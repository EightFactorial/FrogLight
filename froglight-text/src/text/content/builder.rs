use alloc::{borrow::Cow, string::String, vec::Vec};
use core::marker::PhantomData;

use froglight_platform::types::IndexMap;
use hipstr::SmallStr;
use serde_core::{
    Deserialize, Deserializer,
    de::{Error, MapAccess, SeqAccess, Visitor},
};

use crate::text::{TextContent, content::TextContentValue};

/// A builder for [`TextContent`] instances during deserialization.
pub(crate) struct ContentBuilder<'a> {
    contents: IndexMap<SmallStr<'a>, TextTreeValue<'a>>,
}

impl<'a> ContentBuilder<'a> {
    /// Create a new [`ContentBuilder`].
    #[must_use]
    pub(crate) fn new() -> Self { Self { contents: IndexMap::with_hasher(<_>::default()) } }

    /// Handle a field in the deserialization process.
    ///
    /// Returns `Some` if the field was handled,
    /// or `None` if the field was not recognized.
    ///
    /// # Errors
    ///
    /// Returns an error if the field is a duplicate or deserialization fails.
    pub(crate) fn deserialize_field<A: MapAccess<'a>>(
        &mut self,
        field: &str,
        map: &mut A,
    ) -> Result<Option<()>, A::Error> {
        if matches!(
            field,
            "type"
                | "text"
                | "translate"
                | "fallback"
                | "with"
                | "score"
                | "selector"
                | "keybind"
                | "source"
                | "nbt"
                | "interpret"
                | "plain"
                | "separator"
                | "entity"
                | "block"
                | "storage"
                | "object"
                | "atlas"
                | "sprite"
                | "player"
                | "hat"
        ) {
            if self.contents.get(field).is_some() {
                Err(Error::custom(alloc::format!("duplicate field `{field}`")))
            } else {
                let value = map.next_value()?;
                self.contents.insert(SmallStr::from(field), value);
                Ok(Some(()))
            }
        } else {
            Ok(None)
        }
    }

    /// Finalize the builder and return a [`TextContent`].
    ///
    /// # Errors
    ///
    /// Returns an error if the content type cannot be determined.
    pub(crate) fn end<A: MapAccess<'a>>(mut self) -> Result<TextContent<'a>, A::Error> {
        // Get the "type" field, if present.
        let tag = self.contents.shift_remove("type");
        let tag = match &tag {
            Some(TextTreeValue::String(s)) => Ok(Some(s.as_ref())),
            Some(_) => Err(A::Error::custom("`type` field must be a string")),
            None => Ok(None),
        }?;

        // Record whether the "type" field was present.
        let tagged = tag.is_some();

        // If the "type" field was not present, infer the type from the fields.
        let tag = tag.or_else(|| {
            self.contents.keys().find_map(|k| {
                if matches!(
                    k.as_str(),
                    "text" | "translate" | "score" | "selector" | "keybind" | "nbt" | "object"
                ) {
                    Some(k.as_str())
                } else {
                    None
                }
            })
        });

        match tag {
            Some("text") => {
                if let Some(TextTreeValue::String(s)) = self.contents.swap_remove("text") {
                    Ok(TextContent::new(TextContentValue::Text(SmallStr::from(s))).with_tag(tagged))
                } else {
                    Err(Error::missing_field("text"))
                }
            }
            Some("translate") => Ok(TextContent::new_translate()),
            Some("score") => Ok(TextContent::new_scoreboard()),
            Some("selector") => Ok(TextContent::new_entity_name()),
            Some("keybind") => Ok(TextContent::new_keybind()),
            Some("nbt") => Ok(TextContent::new_nbt()),
            Some("object") => Ok(TextContent::new_object()),
            _ => Err(Error::custom("could not determine text type")),
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[expect(dead_code, reason = "WIP")]
enum TextTreeValue<'a> {
    Bool(bool),
    String(Cow<'a, str>),
    List(Vec<TextTreeValue<'a>>),
    Map(IndexMap<Cow<'a, str>, TextTreeValue<'a>>),
}

impl<'de> Deserialize<'de> for TextTreeValue<'de> {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct TreeVisitor<'a>(PhantomData<&'a ()>);

        impl<'de> Visitor<'de> for TreeVisitor<'de> {
            type Value = TextTreeValue<'de>;

            fn expecting(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
                f.write_str("a text tree value")
            }

            fn visit_bool<E: Error>(self, v: bool) -> Result<Self::Value, E> {
                Ok(TextTreeValue::Bool(v))
            }

            fn visit_borrowed_str<E: Error>(self, v: &'de str) -> Result<Self::Value, E> {
                Ok(TextTreeValue::String(Cow::Borrowed(v)))
            }

            fn visit_str<E: Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(TextTreeValue::String(Cow::Owned(String::from(v))))
            }

            fn visit_string<E: Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(TextTreeValue::String(Cow::Owned(v)))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element::<Self::Value>()? {
                    values.push(value);
                }
                Ok(TextTreeValue::List(values))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut values = IndexMap::with_hasher(<_>::default());
                while let Some((key, value)) = map.next_entry::<_, Self::Value>()? {
                    values.insert(key, value);
                }
                Ok(TextTreeValue::Map(values))
            }
        }

        de.deserialize_any(TreeVisitor(PhantomData))
    }
}

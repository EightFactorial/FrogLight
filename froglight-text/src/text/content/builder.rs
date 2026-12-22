use alloc::{string::String, vec::Vec};
use core::marker::PhantomData;

use froglight_platform::types::IndexMap;
use hipstr::SmallStr;
use serde_core::{
    Deserialize, Deserializer,
    de::{Error, MapAccess, SeqAccess, Visitor},
};

use crate::text::{TextContent, content::TextContentValue};

/// A builder for [`TextContent`] instances during deserialization.
pub struct ContentBuilder<'a> {
    type_tag: Option<SmallStr<'a>>,
    contents: IndexMap<SmallStr<'a>, TextTreeValue<'a>>,
}

impl<'a> ContentBuilder<'a> {
    /// Create a new [`ContentBuilder`].
    #[must_use]
    #[expect(clippy::new_without_default, reason = "Ignored")]
    pub fn new() -> Self {
        Self { type_tag: None, contents: IndexMap::with_hasher(<_>::default()) }
    }

    /// Handle a field in the deserialization process.
    ///
    /// Returns `Some` if the field was handled,
    /// or `None` if the field was not recognized.
    ///
    /// # Errors
    ///
    /// Returns an error if the field is a duplicate or deserialization fails.
    pub fn deserialize_field<A: MapAccess<'a>>(
        &mut self,
        field: &'a str,
        map: &mut A,
    ) -> Result<Option<()>, A::Error> {
        match field {
            "type" => {
                if self.type_tag.is_some() {
                    Err(Error::duplicate_field("type"))
                } else {
                    self.type_tag = Some(map.next_value()?);
                    Ok(Some(()))
                }
            }
            "text" | "translate" | "fallback" | "with" | "score" | "selector" | "keybind"
            | "source" | "nbt" | "interpret" | "plain" | "separator" | "entity" | "block"
            | "storage" | "object" | "atlas" | "sprite" | "player" | "hat" => {
                if self.contents.get(field).is_some() {
                    Err(Error::custom(alloc::format!("duplicate field `{field}`")))
                } else {
                    let value = map.next_value()?;
                    self.contents.insert(SmallStr::borrowed(field), value);
                    Ok(Some(()))
                }
            }
            _ => Ok(None),
        }
    }

    /// Finalize the builder and return a [`TextContent`].
    ///
    /// # Errors
    ///
    /// Returns an error if the content type cannot be determined.
    pub fn end<A: MapAccess<'a>>(mut self) -> Result<TextContent<'a>, A::Error> {
        // Prioritize `type` tag, then whichever of
        // `text`, `translate`, `score`, `selector`, `keybind`, or `nbt`
        // are present first.
        let tagged = self.type_tag.is_some();
        let tag = self.type_tag.as_ref().or_else(|| {
            self.contents.keys().find(|k| {
                matches!(
                    k.as_str(),
                    "text" | "translate" | "score" | "selector" | "keybind" | "nbt"
                )
            })
        });

        match tag.map(SmallStr::as_str) {
            Some("text") => {
                if let Some(TextTreeValue::String(s)) = self.contents.swap_remove("text") {
                    Ok(TextContent::new(TextContentValue::Text(s)).with_tag(tagged))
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
    String(SmallStr<'a>),
    List(Vec<TextTreeValue<'a>>),
    Map(IndexMap<SmallStr<'a>, TextTreeValue<'a>>),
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
                Ok(TextTreeValue::String(SmallStr::borrowed(v)))
            }

            fn visit_str<E: Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(TextTreeValue::String(SmallStr::borrowed(v).into_owned()))
            }

            fn visit_string<E: Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(TextTreeValue::String(SmallStr::from(v)))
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
                while let Some((key, value)) = map.next_entry::<SmallStr<'de>, Self::Value>()? {
                    values.insert(key, value);
                }
                Ok(TextTreeValue::Map(values))
            }
        }

        de.deserialize_any(TreeVisitor(PhantomData))
    }
}

#![allow(clippy::enum_glob_use, reason = "Ignored")]

use hipstr::SmallStr;
#[cfg(feature = "serde")]
use serde_core::{Serializer, ser::SerializeStruct};

#[cfg(feature = "serde")]
mod builder;
#[cfg(feature = "serde")]
pub(crate) use builder::ContentBuilder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextContent<'a> {
    tagged: bool,
    value: TextContentValue<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextContentValue<'a> {
    Text(SmallStr<'a>),
    Translate(),
    Scoreboard(),
    EntityName(),
    Keybind(),
    Nbt(),
    Object(),
}

impl<'a> TextContent<'a> {
    /// Creates a new [`TextContent`] with the given [`TextContentValue`].
    #[inline]
    #[must_use]
    pub const fn new(value: TextContentValue<'a>) -> Self { Self { tagged: true, value } }

    /// Returns `true` if this [`TextContent`] is tagged.
    #[inline]
    #[must_use]
    pub const fn is_tagged(&self) -> bool { self.tagged }

    /// Sets whether this [`TextContent`] is tagged.
    #[inline]
    pub const fn set_tagged(&mut self, tagged: bool) { self.tagged = tagged; }

    /// Sets whether this [`TextContent`] is tagged.
    #[inline]
    #[must_use]
    pub const fn with_tag(mut self, tagged: bool) -> Self {
        self.tagged = tagged;
        self
    }

    /// Returns a reference to the value of this [`TextContent`].
    #[inline]
    #[must_use]
    pub const fn value(&self) -> &TextContentValue<'a> { &self.value }

    /// Returns a mutable reference to the value of this [`TextContent`].
    #[inline]
    #[must_use]
    pub const fn value_mut(&mut self) -> &mut TextContentValue<'a> { &mut self.value }

    // ---

    /// Creates a new [`TextContent::Text`](TextContentValue::Text).
    #[inline]
    #[must_use]
    pub fn new_text<T: Into<SmallStr<'a>>>(str: T) -> Self {
        Self::new(TextContentValue::new_text(str))
    }

    /// Creates a new, borrowed [`TextContent::Text`](TextContentValue::Text).
    #[inline]
    #[must_use]
    pub const fn new_text_borrowed(str: &'a str) -> Self {
        Self::new(TextContentValue::new_text_borrowed(str))
    }

    /// Creates a new [`TextContent::Translate`](TextContentValue::Translate).
    #[inline]
    #[must_use]
    pub const fn new_translate() -> Self { Self::new(TextContentValue::new_translate()) }

    /// Creates a new [`TextContent::Scoreboard`](TextContentValue::Scoreboard).
    #[inline]
    #[must_use]
    pub const fn new_scoreboard() -> Self { Self::new(TextContentValue::new_scoreboard()) }

    /// Creates a new [`TextContent::EntityName`](TextContentValue::EntityName).
    #[inline]
    #[must_use]
    pub const fn new_entity_name() -> Self { Self::new(TextContentValue::new_entity_name()) }

    /// Creates a new [`TextContent::Keybind`](TextContentValue::Keybind).
    #[inline]
    #[must_use]
    pub const fn new_keybind() -> Self { Self::new(TextContentValue::new_keybind()) }

    /// Creates a new [`TextContent::Nbt`](TextContentValue::Nbt).
    #[inline]
    #[must_use]
    pub const fn new_nbt() -> Self { Self::new(TextContentValue::new_nbt()) }

    /// Creates a new [`TextContent::Object`](TextContentValue::Object).
    #[inline]
    #[must_use]
    pub const fn new_object() -> Self { Self::new(TextContentValue::new_object()) }

    // ---

    /// Take ownership of the data in this [`TextContent`],
    /// returning a new [`TextContent`] with `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> TextContent<'static> {
        use TextContentValue::*;

        TextContent {
            tagged: self.tagged,
            value: match self.value {
                Text(s) => Text(s.into_owned()),
                Translate() => Translate(),
                Scoreboard() => Scoreboard(),
                EntityName() => EntityName(),
                Keybind() => Keybind(),
                Nbt() => Nbt(),
                Object() => Object(),
            },
        }
    }

    /// Reborrow this [`TextContent`] with a shorter lifetime.
    #[must_use]
    pub fn reborrow<'b>(&'b self) -> TextContent<'b>
    where
        'a: 'b,
    {
        use TextContentValue::*;

        TextContent {
            tagged: self.tagged,
            value: match self.value {
                Text(ref s) => Text(SmallStr::borrowed(s)),
                Translate() => Translate(),
                Scoreboard() => Scoreboard(),
                EntityName() => EntityName(),
                Keybind() => Keybind(),
                Nbt() => Nbt(),
                Object() => Object(),
            },
        }
    }

    /// Shorten the lifetime of this [`TextContent`].
    #[must_use]
    pub fn into_borrowed<'b>(self) -> TextContent<'b>
    where
        'a: 'b,
    {
        use TextContentValue::*;

        TextContent {
            tagged: self.tagged,
            value: match self.value {
                Text(s) => Text(s),
                Translate() => Translate(),
                Scoreboard() => Scoreboard(),
                EntityName() => EntityName(),
                Keybind() => Keybind(),
                Nbt() => Nbt(),
                Object() => Object(),
            },
        }
    }
}

impl<'a> TextContentValue<'a> {
    /// Creates a new [`TextContent`] with the given [`TextContentValue`].
    #[inline]
    #[must_use]
    pub const fn into_content(self) -> TextContent<'a> { TextContent::new(self) }

    // ---

    /// Create a new [`TextContentValue::Text`].
    #[inline]
    #[must_use]
    pub fn new_text<T: Into<SmallStr<'a>>>(str: T) -> Self { Self::Text(str.into()) }

    /// Create a new, borrowed [`TextContentValue::Text`].
    #[inline]
    #[must_use]
    pub const fn new_text_borrowed(str: &'a str) -> Self { Self::Text(SmallStr::borrowed(str)) }

    /// Create a new [`TextContentValue::Translate`].
    #[inline]
    #[must_use]
    pub const fn new_translate() -> Self { todo!() }

    /// Create a new [`TextContentValue::Scoreboard`].
    #[inline]
    #[must_use]
    pub const fn new_scoreboard() -> Self { todo!() }

    /// Create a new [`TextContentValue::EntityName`].
    #[inline]
    #[must_use]
    pub const fn new_entity_name() -> Self { todo!() }

    /// Create a new [`TextContentValue::Keybind`].
    #[inline]
    #[must_use]
    pub const fn new_keybind() -> Self { todo!() }

    /// Create a new [`TextContentValue::Nbt`].
    #[inline]
    #[must_use]
    pub const fn new_nbt() -> Self { todo!() }

    /// Create a new [`TextContentValue::Object`].
    #[inline]
    #[must_use]
    pub const fn new_object() -> Self { todo!() }
}

impl<'a> From<TextContentValue<'a>> for TextContent<'a> {
    #[inline]
    fn from(value: TextContentValue<'a>) -> Self { Self::new(value) }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl TextContent<'_> {
    /// Serialize the fields of this [`TextContent`] into the given
    /// [`SerializeStruct`].
    ///
    /// # Errors
    ///
    /// Returns an error if field serialization fails.
    pub(crate) fn serialize_inline<S: Serializer>(
        &self,
        ser: &mut S::SerializeStruct,
    ) -> Result<(), S::Error> {
        match &self.value {
            TextContentValue::Text(s) => {
                if self.tagged {
                    ser.serialize_field("type", "text")?;
                }
                ser.serialize_field("text", s)
            }
            TextContentValue::Translate() => {
                if self.tagged {
                    ser.serialize_field("type", "translatable")?;
                }
                todo!()
            }
            TextContentValue::Scoreboard() => {
                if self.tagged {
                    ser.serialize_field("type", "score")?;
                }
                todo!()
            }
            TextContentValue::EntityName() => {
                if self.tagged {
                    ser.serialize_field("type", "selector")?;
                }
                todo!()
            }
            TextContentValue::Keybind() => {
                if self.tagged {
                    ser.serialize_field("type", "keybind")?;
                }
                todo!()
            }
            TextContentValue::Nbt() => {
                if self.tagged {
                    ser.serialize_field("type", "nbt")?;
                }
                todo!()
            }
            TextContentValue::Object() => {
                if self.tagged {
                    ser.serialize_field("type", "object")?;
                }
                todo!()
            }
        }
    }

    /// Count the number of fields that will be serialized.
    #[must_use]
    pub(crate) const fn serialize_fields(&self) -> usize {
        let mut count = self.tagged as usize;

        #[expect(clippy::match_same_arms, reason = "WIP")]
        match &self.value {
            TextContentValue::Text(..) => count += 1,
            TextContentValue::Translate(..) => {}
            TextContentValue::Scoreboard(..) => {}
            TextContentValue::EntityName(..) => {}
            TextContentValue::Keybind(..) => {}
            TextContentValue::Nbt(..) => {}
            TextContentValue::Object(..) => {}
        }

        count
    }
}

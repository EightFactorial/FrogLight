use hipstr::SmallStr;
#[cfg(feature = "serde")]
use serde_core::{Serialize, Serializer, ser::SerializeStruct};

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
        TextContent {
            tagged: self.tagged,
            value: match self.value {
                TextContentValue::Text(s) => TextContentValue::Text(s.into_owned()),
                TextContentValue::Translate() => TextContentValue::Translate(),
                TextContentValue::Scoreboard() => TextContentValue::Scoreboard(),
                TextContentValue::EntityName() => TextContentValue::EntityName(),
                TextContentValue::Keybind() => TextContentValue::Keybind(),
                TextContentValue::Nbt() => TextContentValue::Nbt(),
                TextContentValue::Object() => TextContentValue::Object(),
            },
        }
    }

    /// Reborrow this [`TextContent`] with a shorter lifetime.
    #[must_use]
    pub fn reborrow<'b>(&'b self) -> TextContent<'b>
    where
        'a: 'b,
    {
        TextContent {
            tagged: self.tagged,
            value: match self.value {
                TextContentValue::Text(ref s) => TextContentValue::Text(SmallStr::borrowed(s)),
                TextContentValue::Translate() => TextContentValue::Translate(),
                TextContentValue::Scoreboard() => TextContentValue::Scoreboard(),
                TextContentValue::EntityName() => TextContentValue::EntityName(),
                TextContentValue::Keybind() => TextContentValue::Keybind(),
                TextContentValue::Nbt() => TextContentValue::Nbt(),
                TextContentValue::Object() => TextContentValue::Object(),
            },
        }
    }

    /// Shorten the lifetime of this [`TextContent`].
    #[must_use]
    pub fn into_borrowed<'b>(self) -> TextContent<'b>
    where
        'a: 'b,
    {
        TextContent {
            tagged: self.tagged,
            value: match self.value {
                TextContentValue::Text(s) => TextContentValue::Text(s),
                TextContentValue::Translate() => TextContentValue::Translate(),
                TextContentValue::Scoreboard() => TextContentValue::Scoreboard(),
                TextContentValue::EntityName() => TextContentValue::EntityName(),
                TextContentValue::Keybind() => TextContentValue::Keybind(),
                TextContentValue::Nbt() => TextContentValue::Nbt(),
                TextContentValue::Object() => TextContentValue::Object(),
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
        if self.tagged {
            ser.serialize_field(
                "type",
                match self.value() {
                    TextContentValue::Text(..) => "text",
                    TextContentValue::Translate(..) => "translatable",
                    TextContentValue::Scoreboard(..) => "score",
                    TextContentValue::EntityName(..) => "selector",
                    TextContentValue::Keybind(..) => "keybind",
                    TextContentValue::Nbt(..) => "nbt",
                    TextContentValue::Object(..) => "object",
                },
            )?;
        }

        #[expect(clippy::match_same_arms, reason = "WIP")]
        match &self.value {
            TextContentValue::Text(text) => {
                ser.serialize_field("text", text)?;
            }
            TextContentValue::Translate(..) => {}
            TextContentValue::Scoreboard(..) => {}
            TextContentValue::EntityName(..) => {}
            TextContentValue::Keybind(..) => {}
            TextContentValue::Nbt(..) => {}
            TextContentValue::Object(..) => {}
        }

        Ok(())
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

#[cfg(feature = "serde")]
impl Serialize for TextContent<'_> {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        let mut ser = ser.serialize_struct("TextContent", self.serialize_fields())?;
        self.serialize_inline::<S>(&mut ser)?;
        ser.end()
    }
}

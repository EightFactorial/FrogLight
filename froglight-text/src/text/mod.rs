//! TODO
#![expect(missing_docs, reason = "WIP")]

use alloc::{borrow::Cow, string::String, vec::Vec};
use core::fmt;

#[cfg(feature = "serde")]
use serde_core::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, IgnoredAny, MapAccess, Visitor},
    ser::SerializeStruct,
};

pub mod action;
pub use action::TextAction;

pub mod content;
pub use content::TextContent;

pub mod display;
#[cfg(feature = "serde")]
pub mod serde;

pub mod style;
pub use style::{TextColor, TextStyle};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text<'a> {
    content: TextContent<'a>,
    style: TextStyle<'a>,
    action: TextAction<'a>,
    children: Cow<'a, [Text<'a>]>,
}

impl<'a> Text<'a> {
    /// An empty [`Text`] instance with no content or style.
    pub const EMPTY: Self = Self::new_with(TextContent::new_text_borrowed(""), TextStyle::new());

    /// Create a new [`Text`] instance from the given content.
    #[inline]
    #[must_use]
    pub const fn new(content: TextContent<'a>) -> Self { Self::new_with(content, TextStyle::new()) }

    /// Create a new [`Text`] instance from the given content and style.
    #[inline]
    #[must_use]
    pub const fn new_with(content: TextContent<'a>, style: TextStyle<'a>) -> Self {
        Self::new_from_parts(content, style, TextAction::new(), Cow::Borrowed(&[]))
    }

    /// Create a new [`Text`] instance from the given components.
    #[inline]
    #[must_use]
    pub const fn new_from_parts(
        content: TextContent<'a>,
        style: TextStyle<'a>,
        action: TextAction<'a>,
        children: Cow<'a, [Text<'a>]>,
    ) -> Self {
        Self { content, style, action, children }
    }

    /// Take ownership of the data in this [`Text`],
    /// returning a new [`Text`] with `'static` lifetime.
    #[must_use]
    pub fn into_owned<'b>(self) -> Text<'b> {
        Text {
            content: self.content.into_owned(),
            style: self.style.into_owned(),
            action: self.action.into_owned(),
            children: Cow::Owned(
                self.children.into_owned().into_iter().map(Text::into_owned).collect(),
            ),
        }
    }

    /// Get a reference to the text's [`TextContent`].
    #[inline]
    #[must_use]
    pub const fn content(&self) -> &TextContent<'a> { &self.content }

    /// Get a mutable reference to the text's [`TextContent`].
    #[inline]
    #[must_use]
    pub const fn content_mut(&mut self) -> &mut TextContent<'a> { &mut self.content }

    /// Set whether the content is tagged.
    #[inline]
    #[must_use]
    pub const fn with_content_tag(mut self, tagged: bool) -> Self {
        self.content.set_tagged(tagged);
        self
    }

    /// Get a reference to the text's [`TextStyle`].
    #[inline]
    #[must_use]
    pub const fn style(&self) -> &TextStyle<'a> { &self.style }

    /// Get a mutable reference to the text's [`TextStyle`].
    #[inline]
    #[must_use]
    pub const fn style_mut(&mut self) -> &mut TextStyle<'a> { &mut self.style }

    /// Set the text's [`TextStyle`].
    #[inline]
    #[must_use]
    pub fn with_style(mut self, style: TextStyle<'a>) -> Self {
        self.style = style;
        self
    }

    /// Get a reference to the text's [`TextAction`].
    #[inline]
    #[must_use]
    pub const fn action(&self) -> &TextAction<'a> { &self.action }

    /// Get a mutable reference to the text's [`TextAction`].
    #[inline]
    #[must_use]
    pub const fn action_mut(&mut self) -> &mut TextAction<'a> { &mut self.action }

    /// Set the text's [`TextAction`].
    #[inline]
    #[must_use]
    pub fn with_action(mut self, action: TextAction<'a>) -> Self {
        self.action = action;
        self
    }

    /// Get a reference to the text's children.
    #[inline]
    #[must_use]
    pub const fn children(&self) -> &[Text<'a>] {
        match self.children {
            Cow::Borrowed(children) => children,
            Cow::Owned(ref children) => children.as_slice(),
        }
    }

    /// Get a mutable reference to the text's children.
    #[inline]
    #[must_use]
    pub fn children_mut(&mut self) -> &mut Vec<Text<'a>> { self.children.to_mut() }

    /// Set the text's children.
    #[inline]
    #[must_use]
    pub fn with_children<T: Into<Cow<'a, [Text<'a>]>>>(mut self, children: T) -> Self {
        self.children = children.into();
        self
    }

    /// Convert the text content into a [`String`] without any formatting or
    /// styling.
    #[inline]
    #[must_use]
    pub fn to_string_raw(&self) -> String { alloc::format!("{}", self.display_raw()) }

    /// Display the raw text content without any formatting or styling.
    #[inline]
    #[must_use]
    pub const fn display_raw(&self) -> display::TextDisplayer<'_, 'a, display::Raw> {
        display::TextDisplayer::new(self)
    }

    /// Convert the text content into a [`String`] with formatting and styling
    /// applied.
    #[inline]
    #[must_use]
    pub fn to_string_pretty(&self) -> String { alloc::format!("{}", self.display_pretty()) }

    /// Display the text content with formatting and styling applied.
    #[inline]
    #[must_use]
    pub const fn display_pretty(&self) -> display::TextDisplayer<'_, 'a, display::Pretty> {
        display::TextDisplayer::new(self)
    }
}

impl fmt::Display for Text<'_> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(&self.display_pretty(), f)
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl Serialize for Text<'_> {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        #[must_use]
        const fn serialize_fields(text: &Text<'_>) -> usize {
            text.content.serialize_fields()
                + text.style.serialize_fields()
                // + text.action.serialize_fields()
                + (match text.children {
                    Cow::Borrowed(children) => !children.is_empty() as usize,
                    Cow::Owned(ref children) => !children.is_empty() as usize,
                })
        }

        let mut ser = ser.serialize_struct("Text", serialize_fields(self))?;

        self.content.serialize_inline::<S>(&mut ser)?;
        self.style.serialize_inline::<S>(&mut ser)?;
        // self.action.serialize_inline::<S>(&mut ser)?;

        if !self.children.is_empty() {
            ser.serialize_field("extra", &self.children)?;
        }

        ser.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Text<'de> {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        use core::marker::PhantomData;

        struct TextVisitor<'a>(PhantomData<&'a ()>);

        impl<'de> Visitor<'de> for TextVisitor<'de> {
            type Value = Text<'de>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a text object")
            }

            #[expect(unused, reason = "WIP")]
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut content = content::ContentBuilder::new();
                // let mut action = action::ActionBuilder::new();
                let mut style = TextStyle::new();

                let mut children_set = false;
                let mut children = Cow::<[Text<'de>]>::Borrowed(&[]);

                while let Some(key) = map.next_key()? {
                    if let Some(()) = content.deserialize_field(key, &mut map)? {
                        continue;
                    }
                    if let Some(()) = style.deserialize_field(key, &mut map)? {
                        continue;
                    }
                    // if let Some(()) = action.deserialize_field(key, &mut
                    // map)? {     continue;
                    // }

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
                    map.next_value::<IgnoredAny>()?;
                }

                Ok(Text {
                    style,
                    children,
                    action: TextAction::new(),
                    content: content.end::<A>()?,
                })
            }
        }

        de.deserialize_map(TextVisitor(PhantomData))
    }
}

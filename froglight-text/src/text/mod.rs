//! TODO
#![expect(missing_docs, reason = "WIP")]

use alloc::{borrow::Cow, vec::Vec};

pub mod action;
pub use action::TextAction;

pub mod content;
pub use content::TextContent;

pub mod display;
use display::TextDisplayer;

pub mod indirect;
#[cfg(feature = "serde")]
pub mod serde;

pub mod style;
pub use style::{TextColor, TextStyle};

#[derive(Debug, Clone)]
pub struct Text<'a> {
    content: TextContent<'a>,
    style: TextStyle<'a>,
    action: TextAction<'a>,
    children: Cow<'a, [Text<'a>]>,
}

impl Text<'static> {
    /// Create a new [`Text`] instance from the given components.
    #[inline]
    #[must_use]
    pub const fn new_static_from_parts(
        content: TextContent<'static>,
        style: TextStyle<'static>,
        action: TextAction<'static>,
        children: &'static [Text<'static>],
    ) -> Self {
        Self { content, style, action, children: Cow::Borrowed(children) }
    }
}

impl<'a> Text<'a> {
    /// An empty [`Text`] instance with no content or style.
    pub const EMPTY: Self = Self::new(TextContent::new_text_borrowed(""));

    /// Create a new [`Text`] instance from the given content.
    #[inline]
    #[must_use]
    pub const fn new(content: TextContent<'a>) -> Self {
        Self::new_with(content, TextStyle::empty())
    }

    /// Create a new [`Text`] instance from the given content and style.
    #[inline]
    #[must_use]
    pub const fn new_with(content: TextContent<'a>, style: TextStyle<'a>) -> Self {
        Self { content, style, action: TextAction::empty(), children: Cow::Borrowed(&[]) }
    }

    /// Create a new [`Text`] instance from the given components.
    #[inline]
    #[must_use]
    pub fn new_from_parts<T: Into<Cow<'a, [Text<'a>]>>>(
        content: TextContent<'a>,
        style: TextStyle<'a>,
        action: TextAction<'a>,
        children: T,
    ) -> Self {
        Self { content, style, action, children: children.into() }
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

    /// Reborrow this [`Text`] with a shorter lifetime.
    #[must_use]
    pub fn reborrow<'b>(&'b self) -> Text<'b>
    where
        'a: 'b,
    {
        Text {
            content: self.content.reborrow(),
            style: self.style.reborrow(),
            action: self.action.reborrow(),
            children: Cow::Owned(self.children.iter().map(Text::reborrow).collect()),
        }
    }

    /// Shorten the lifetime of this [`Text`].
    #[must_use]
    pub fn into_borrowed<'b>(self) -> Text<'b>
    where
        'a: 'b,
    {
        Text {
            content: self.content.into_borrowed(),
            style: self.style.into_borrowed(),
            action: self.action.into_borrowed(),
            children: Cow::Owned(
                self.children.into_owned().into_iter().map(Text::into_borrowed).collect(),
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

    /// Display the raw text content without any formatting or styling.
    #[inline]
    #[must_use]
    pub const fn display_raw(&self) -> TextDisplayer<'_, 'a, display::Raw> {
        TextDisplayer::new(self, display::Raw)
    }

    /// Display the text content with formatting and styling applied.
    #[inline]
    #[must_use]
    pub const fn display_pretty(&self) -> TextDisplayer<'_, 'a, display::Pretty> {
        TextDisplayer::new(self, display::Pretty)
    }
}

// -------------------------------------------------------------------------------------------------

impl Eq for Text<'_> {}
impl PartialEq<Text<'_>> for Text<'_> {
    fn eq(&self, other: &Text<'_>) -> bool {
        self.content == other.content
            && self.style == other.style
            && self.action == other.action
            && self.children.as_ref() == other.children.as_ref()
    }
}

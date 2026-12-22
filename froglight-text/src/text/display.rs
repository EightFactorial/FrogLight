use core::{fmt, marker::PhantomData};

use crate::{
    prelude::*,
    text::{TextContent, content::TextContentValue},
};

/// A simple wrapper for displaying [`Text`] instances.
///
/// Replaces strings that require external data with the character `�` (U+FFFD).
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TextDisplayer<'a, 'text, T: sealed::Sealed> {
    text: &'a Text<'text>,
    _phantom: PhantomData<T>,
}

impl<'a, 'text, T: sealed::Sealed> TextDisplayer<'a, 'text, T> {
    /// Creates a new `TextDisplayer` for the given text.
    #[inline]
    #[must_use]
    pub const fn new(text: &'a Text<'text>) -> Self { Self { text, _phantom: PhantomData } }
}

/// A marker for displaying text content without any formatting or styling.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Raw;

impl fmt::Debug for TextDisplayer<'_, '_, Raw> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Display::fmt(&self, f) }
}
impl fmt::Display for TextDisplayer<'_, '_, Raw> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if let TextContentValue::Text(s) = self.text.content.value() {
            s.as_str()
        } else {
            "�"
        })?;

        for child in self.text.children() {
            fmt::Display::fmt(&Self::new(child), f)?;
        }
        Ok(())
    }
}

// -------------------------------------------------------------------------------------------------

/// A marker for displaying text content with formatting and styling applied.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pretty;

impl fmt::Debug for TextDisplayer<'_, '_, Pretty> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Display::fmt(&self, f) }
}
impl fmt::Display for TextDisplayer<'_, '_, Pretty> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_using_callback_result(
            f,
            |style, ps, f| {
                let yansi = style.as_style().into_yansi();
                if ps { yansi.fmt_prefix(f) } else { yansi.fmt_suffix(f) }
            },
            |content, f| {
                f.write_str(if let TextContentValue::Text(s) = content.value() {
                    s.as_str()
                } else {
                    "�"
                })
            },
        )
    }
}

impl TextDisplayer<'_, '_, Pretty> {
    /// Formats the text using the provided callbacks for style and content.
    #[inline]
    pub fn fmt_using_callback<
        T,
        F1: FnMut(&TextStyle, bool, &mut T),
        F2: FnMut(&TextContent, &mut T),
    >(
        &self,
        f: &mut T,
        mut cb_style: F1,
        mut cb_content: F2,
    ) {
        let Ok(()) = Self::fmt_using_callback_result::<T, !, _, _>(
            self,
            f,
            move |style: &TextStyle, ps: bool, f: &mut T| -> Result<(), !> {
                cb_style(style, ps, f);
                Ok(())
            },
            move |content: &TextContent, f: &mut T| -> Result<(), !> {
                cb_content(content, f);
                Ok(())
            },
        );
    }

    /// Formats the text using the provided callbacks for style and content.
    ///
    /// # Errors
    ///
    /// Returns an error if either of the provided callbacks returns an error.
    pub fn fmt_using_callback_result<
        T,
        Err,
        F1: FnMut(&TextStyle, bool, &mut T) -> Result<(), Err>,
        F2: FnMut(&TextContent, &mut T) -> Result<(), Err>,
    >(
        &self,
        f: &mut T,
        mut style: F1,
        mut content: F2,
    ) -> Result<(), Err> {
        const BASE: TextStyle = TextStyle::new().with_color(Some(TextColor::White));

        style(&BASE, true, f)?;
        let last =
            self.fmt_callback_nested::<T, Err, F1, F2>(&BASE, &mut style, &mut content, f)?;
        style(&BASE.difference_nested(&last), false, f)
    }

    // TODO: Use Vec to prevent stack overflows
    fn fmt_callback_nested<
        T,
        Err,
        F1: FnMut(&TextStyle, bool, &mut T) -> Result<(), Err>,
        F2: FnMut(&TextContent, &mut T) -> Result<(), Err>,
    >(
        self,
        current: &TextStyle<'_>,
        style: &mut F1,
        content: &mut F2,
        f: &mut T,
    ) -> Result<TextStyle<'static>, Err> {
        // Merge the current style with the text's style.
        let current = current.merge_nested(self.text.style());

        // Apply the current style's prefix.
        style(&current, true, f)?;
        // Display the current content
        content(&self.text.content, f)?;

        // Recursively display the children,
        // keeping track of the last style applied.
        let mut last = current.reborrow();
        for disp in self.text.children().iter().map(TextDisplayer::new) {
            last = disp.fmt_callback_nested(&current, style, content, f)?;
        }

        // Apply the difference between the last and current styles' suffix.
        let diff = current.difference_nested(&last);
        style(&diff, false, f)?;

        Ok(last.into_owned())
    }
}

// -------------------------------------------------------------------------------------------------

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Raw {}
    impl Sealed for super::Pretty {}
}

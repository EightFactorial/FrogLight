use core::fmt::{self, Write};

use crate::{prelude::*, text::content::TextContentValue};

/// A simple wrapper for displaying [`Text`] instances.
///
/// Replaces strings that require external data with the character `�` (U+FFFD).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TextDisplayer<'a, 'text, T> {
    pub text: &'a Text<'text>,
    pub ty: T,
}

impl<'a, 'text, T> TextDisplayer<'a, 'text, T> {
    /// Creates a new [`TextDisplayer`] for the given text.
    #[inline]
    #[must_use]
    pub const fn new(text: &'a Text<'text>, ty: T) -> Self { Self { text, ty } }
}

// -------------------------------------------------------------------------------------------------

/// A marker for displaying text content without any formatting or styling.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Raw;

impl fmt::Debug for TextDisplayer<'_, '_, Raw> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Display::fmt(self, f) }
}
impl fmt::Display for TextDisplayer<'_, '_, Raw> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_using_result(
            self.text,
            f,
            |_, _, _| Ok(()),
            |text, f| match text.content().value() {
                TextContentValue::Text(str) => f.write_str(str),
                TextContentValue::Translate() => todo!(),
                _ => f.write_char('�'),
            },
        )
    }
}

// -------------------------------------------------------------------------------------------------

/// A marker for displaying text content with formatting and styling applied.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pretty;

impl fmt::Debug for TextDisplayer<'_, '_, Pretty> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Display::fmt(self, f) }
}
impl fmt::Display for TextDisplayer<'_, '_, Pretty> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_using_result(
            self.text,
            f,
            |style, ps, f| {
                let yansi = style.as_style().into_yansi();
                if ps { yansi.fmt_prefix(f) } else { yansi.fmt_suffix(f) }
            },
            |text, f| match text.content().value() {
                TextContentValue::Text(str) => f.write_str(str),
                TextContentValue::Translate() => todo!(),
                _ => f.write_char('�'),
            },
        )
    }
}

// -------------------------------------------------------------------------------------------------

/// Formats the [`Text`] using the provided callbacks for style and content.
pub fn fmt_using<D, F1: FnMut(&TextStyle, bool, &mut D), F2: FnMut(&Text, &mut D)>(
    text: &Text<'_>,
    data: &mut D,
    mut cb_style: F1,
    mut cb_content: F2,
) {
    let Ok(()) = fmt_using_result::<D, !, _, _>(
        text,
        data,
        move |style: &TextStyle, ps: bool, f: &mut D| -> Result<(), !> {
            cb_style(style, ps, f);
            Ok(())
        },
        move |text: &Text, f: &mut D| -> Result<(), !> {
            cb_content(text, f);
            Ok(())
        },
    );
}

/// Formats the [`Text`] using the provided callbacks for style and content.
///
/// # Errors
///
/// Returns an error if either of the provided callbacks returns an error.
pub fn fmt_using_result<
    D,
    Err,
    F1: FnMut(&TextStyle, bool, &mut D) -> Result<(), Err>,
    F2: FnMut(&Text, &mut D) -> Result<(), Err>,
>(
    text: &Text<'_>,
    data: &mut D,
    mut style: F1,
    mut content: F2,
) -> Result<(), Err> {
    let base = const { TextStyle::empty().with_color(Some(TextColor::White)) };

    style(&base, true, data)?;

    let last = fmt_using_inner::<D, Err, F1, F2>(text, &base, data, &mut style, &mut content)?;

    style(&base.difference_nested(&last), false, data)
}

// TODO: Use Vec to prevent stack overflows
fn fmt_using_inner<
    D,
    Err,
    F1: FnMut(&TextStyle, bool, &mut D) -> Result<(), Err>,
    F2: FnMut(&Text, &mut D) -> Result<(), Err>,
>(
    text: &Text<'_>,
    current: &TextStyle<'_>,
    data: &mut D,
    style: &mut F1,
    content: &mut F2,
) -> Result<TextStyle<'static>, Err> {
    // Merge the current style with the text's style.
    let current = current.merge_nested(text.style());

    // Apply the current style's prefix.
    style(&current, true, data)?;
    // Display the current content
    content(text, data)?;

    // Recursively display the children,
    // keeping track of the last style applied.
    let mut last = current.reborrow();
    for text in text.children() {
        last = fmt_using_inner(text, &current, data, style, content)?;
    }

    // Apply the difference between the last and current styles' suffix.
    let diff = current.difference_nested(&last);
    style(&diff, false, data)?;
    drop(diff);

    Ok(last.into_owned())
}

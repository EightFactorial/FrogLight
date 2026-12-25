#[cfg(feature = "serde")]
use alloc::borrow::Cow;
use core::fmt::{self, Write};

use hipstr::SmallStr;
#[cfg(feature = "serde")]
use serde_core::{
    Serializer,
    de::{Error, MapAccess},
    ser::SerializeStruct,
};

use crate::prelude::*;

mod buffer;

mod option;
pub use option::TextOptions;

mod color;
pub use color::TextColor;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TextStyle<'a> {
    color: Option<TextColor>,
    font: Option<SmallStr<'a>>,
    options: TextOptions,
}

impl<'a> TextStyle<'a> {
    /// An empty text style with no formatting.
    pub const EMPTY: Self = Self::empty();

    /// Creates a new, empty text style.
    #[inline]
    #[must_use]
    pub const fn empty() -> Self { Self::new_with(None, None, TextOptions::empty()) }

    /// Creates a new text style with the given color, font, and formatting.
    #[inline]
    #[must_use]
    pub const fn new_with(
        color: Option<TextColor>,
        font: Option<SmallStr<'a>>,
        options: TextOptions,
    ) -> Self {
        Self { color, font, options }
    }

    /// Reborrows this text style,
    /// allowing it to be used in owned contexts with a shorter lifetime.
    #[must_use]
    pub const fn reborrow(&self) -> TextStyle<'_> {
        TextStyle {
            color: self.color,
            font: if let Some(font) = self.font() { Some(SmallStr::borrowed(font)) } else { None },
            options: self.options,
        }
    }

    /// Converts this [`TextStyle`] into an owned [`TextStyle`].
    #[must_use]
    pub fn into_owned(self) -> TextStyle<'static> {
        TextStyle {
            color: self.color,
            font: self.font.clone().map(SmallStr::into_owned),
            options: self.options,
        }
    }

    /// Take a borrowed reference to the data in this [`TextStyle`],
    /// returning an owned [`TextStyle`] with a shorter lifetime.
    #[must_use]
    pub fn into_borrowed<'b>(self) -> TextStyle<'b>
    where
        'a: 'b,
    {
        TextStyle { color: self.color, font: self.font, options: self.options }
    }

    /// Returns the color of this text style, if any.
    #[inline]
    #[must_use]
    pub const fn color(&self) -> Option<TextColor> { self.color }

    /// Sets the color of this text style.
    #[inline]
    pub const fn set_color(&mut self, color: Option<TextColor>) { self.color = color; }

    /// Returns a new text style with the given color.
    #[inline]
    #[must_use]
    pub const fn with_color(mut self, color: Option<TextColor>) -> Self {
        self.color = color;
        self
    }

    /// Returns the font of this text style, if any.
    #[inline]
    #[must_use]
    pub const fn font(&self) -> Option<&str> {
        if let Some(font) = &self.font { Some(font.as_str()) } else { None }
    }

    /// Sets the font of this text style.
    #[inline]
    pub fn set_font<T: Into<SmallStr<'a>>>(&mut self, font: T) { self.font = Some(font.into()) }

    /// Returns a new text style with the given font.
    #[inline]
    #[must_use]
    pub fn with_font(mut self, font: Option<SmallStr<'a>>) -> Self {
        self.font = font;
        self
    }

    /// Clears the font of this text style.
    #[inline]
    pub fn clear_font(&mut self) { self.font = None; }

    /// Returns the options of this text style.
    #[inline]
    #[must_use]
    pub const fn options(&self) -> TextOptions { self.options }

    /// Returns a mutable reference to the options of this text style.
    #[inline]
    #[must_use]
    pub const fn options_mut(&mut self) -> &mut TextOptions { &mut self.options }

    /// Returns a new text style with the given options.
    #[inline]
    #[must_use]
    pub const fn with_options(mut self, options: TextOptions) -> Self {
        self.options = options;
        self
    }

    /// Create a new style that merges this style with another style,
    /// preferring the other style's values when they are present.
    ///
    /// # Example
    ///
    /// ```rust
    /// use froglight_text::text::style::{TextColor, TextOptions, TextStyle};
    ///
    /// let red = TextStyle::empty()
    ///     .with_color(Some(TextColor::Red))
    ///     .with_options(TextOptions::empty().with_bold(false).with_italic(true));
    /// let blue_bold = TextStyle::empty()
    ///     .with_color(Some(TextColor::Blue))
    ///     .with_options(TextOptions::empty().with_bold(true));
    ///
    /// let merged = red.merge_nested(&blue_bold);
    ///
    /// assert_eq!(merged.color(), Some(TextColor::Blue));
    ///
    /// assert_eq!(merged.options().is_bold(), true);
    /// assert_eq!(merged.options().is_italic(), true);
    /// assert_eq!(merged.options().is_underlined(), false);
    /// assert_eq!(merged.options().is_strikethrough(), false);
    /// assert_eq!(merged.options().is_obfuscated(), false);
    /// ```
    #[must_use]
    pub const fn merge_nested<'b: 'a>(&'b self, other: &'b TextStyle<'_>) -> TextStyle<'b> {
        #[inline]
        const fn const_or<T: Copy>(first: Option<T>, second: Option<T>) -> Option<T> {
            match first {
                Some(_) => first,
                None => second,
            }
        }

        let font = const_or(other.font(), self.font());
        let font = if let Some(font) = font { Some(SmallStr::borrowed(font)) } else { None };

        Self {
            font,
            color: const_or(other.color, self.color),
            options: self.options.merge_nested(other.options),
        }
    }

    /// Create a new style that contains only differences between this style and
    /// another style, preferring the other style's values when they are
    /// present.
    ///
    /// # Example
    ///
    /// ```rust
    /// use froglight_text::text::style::{TextColor, TextOptions, TextStyle};
    ///
    /// let red = TextStyle::empty()
    ///     .with_color(Some(TextColor::Red))
    ///     .with_options(TextOptions::empty().with_italic(true));
    /// let blue_bold = TextStyle::empty()
    ///     .with_color(Some(TextColor::Blue))
    ///     .with_options(TextOptions::empty().with_italic(true).with_bold(true));
    ///
    /// let difference = red.difference_nested(&blue_bold);
    ///
    /// assert_eq!(difference.color(), Some(TextColor::Blue));
    /// assert_eq!(difference.options().is_bold(), true);
    /// assert_eq!(difference.options().is_italic(), false);
    /// assert_eq!(difference.options().is_underlined(), false);
    /// assert_eq!(difference.options().is_strikethrough(), false);
    /// assert_eq!(difference.options().is_obfuscated(), false);
    /// ```
    #[must_use]
    pub const fn difference_nested<'b: 'a>(&'b self, other: &'b TextStyle<'_>) -> TextStyle<'b> {
        #[inline]
        const fn const_eq(first: &str, second: &str) -> bool {
            let first = first.as_bytes();
            let second = second.as_bytes();

            if first.len() == second.len() {
                let mut i = 0;
                while i < first.len() {
                    if first[i] != second[i] {
                        return false;
                    }
                    i += 1;
                }
                true
            } else {
                false
            }
        }

        Self {
            color: match (self.color, other.color) {
                (Some(a), Some(b)) if a.as_decimal() == b.as_decimal() => None,
                (_, Some(b)) => Some(b),
                _ => None,
            },
            font: match (self.font(), other.font()) {
                (Some(a), Some(b)) if const_eq(a, b) => None,
                (_, Some(b)) => Some(SmallStr::borrowed(b)),
                _ => None,
            },
            options: self.options.difference_nested(other.options),
        }
    }

    /// Converts this [`TextStyle`] into a [`Style`] for terminal output.
    #[inline]
    #[must_use]
    pub const fn as_style(&self) -> Style {
        let color = if let Some(color) = self.color { color } else { TextColor::White };

        self.options.apply_to(color.as_fg_to(Style::new()))
    }
}

impl fmt::Display for TextStyle<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;

        f.write_str("{")?;

        if let Some(color) = self.color() {
            write!(f, " color={color}")?;
            first = false;
        }

        if let Some(font) = self.font() {
            if !first {
                f.write_char(',')?;
            }
            write!(f, " font={font}")?;
            first = false;
        }

        if !self.options.is_empty() {
            if !first {
                f.write_char(',')?;
            }
            write!(f, " options={}", self.options)?;
        }

        if !first {
            f.write_char(' ')?;
        }
        f.write_char('}')
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl TextStyle<'_> {
    /// Serialize the fields of this [`TextStyle`] into the given
    /// [`SerializeStruct`].
    ///
    /// # Errors
    ///
    /// Returns an error if field serialization fails.
    pub(crate) fn serialize_inline<S: Serializer>(
        &self,
        ser: &mut S::SerializeStruct,
    ) -> Result<(), S::Error> {
        if let Some(color) = self.color() {
            ser.serialize_field("color", &color)?;
        }
        if let Some(font) = self.font() {
            ser.serialize_field("font", &font)?;
        }
        self.options.serialize_inline::<S>(ser)
    }

    /// Count the number of fields that will be serialized.
    #[must_use]
    pub(crate) const fn serialize_fields(&self) -> usize {
        self.color().is_some() as usize
            + self.font().is_some() as usize
            + self.options.serialize_fields()
    }

    /// Handle a field in the deserialization process.
    ///
    /// Returns `None` if the field was handled,
    /// or `Some` if the field was not recognized.
    ///
    /// # Errors
    ///
    /// Returns an error if the field is a duplicate or deserialization fails.
    pub(crate) fn deserialize_field<'de, A: MapAccess<'de>>(
        &mut self,
        field: Cow<'de, str>,
        map: &mut A,
    ) -> Result<Option<Cow<'de, str>>, A::Error> {
        match field.as_ref() {
            "color" => {
                if self.color.is_some() {
                    Err(Error::duplicate_field("color"))
                } else {
                    self.color = Some(map.next_value()?);
                    Ok(None)
                }
            }
            "font" => {
                if self.font.is_some() {
                    Err(Error::duplicate_field("font"))
                } else {
                    self.font = Some(map.next_value()?);
                    Ok(None)
                }
            }
            _ => self.options.deserialize_field(field, map),
        }
    }
}

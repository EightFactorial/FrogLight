#[cfg(feature = "serde")]
use alloc::borrow::Cow;
use core::fmt::{self, Write};

#[cfg(feature = "serde")]
use serde_core::{
    Serializer,
    de::{Error, MapAccess},
    ser::SerializeStruct,
};

use crate::prelude::*;

/// A set of formatting options for text.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextOptions(FormatInner);

bitflags::bitflags! {
    /// A set of formatting options for text.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct FormatInner: u16 {
        const BOLD              = 0b0000_0000_0001;
        const BOLD_SET          = 0b0000_0000_0010;
        const ITALIC            = 0b0000_0000_0100;
        const ITALIC_SET        = 0b0000_0000_1000;
        const UNDERLINE         = 0b0000_0001_0000;
        const UNDERLINE_SET     = 0b0000_0010_0000;
        const STRIKETHROUGH     = 0b0000_0100_0000;
        const STRIKETHROUGH_SET = 0b0000_1000_0000;
        const OBFUSCATE         = 0b0001_0000_0000;
        const OBFUSCATE_SET     = 0b0010_0000_0000;
    }
}

// -------------------------------------------------------------------------------------------------

impl Default for TextOptions {
    fn default() -> Self { Self::EMPTY }
}

impl TextOptions {
    /// A [`TextOptions`] with no formatting options set.
    pub const EMPTY: Self = Self::empty();

    /// Create a new, empty set of [`TextOptions`].
    #[must_use]
    pub const fn empty() -> Self { Self(FormatInner::empty()) }

    /// Clear all formatting options.
    #[inline]
    pub const fn clear(&mut self) { self.0 = FormatInner::empty() }

    /// Returns `true` if the text has no formatting options set.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_text::text::style::TextOptions;
    ///
    /// let mut formatting = TextOptions::empty();
    /// assert!(!formatting.is_bold_set());
    /// assert!(formatting.is_empty());
    ///
    /// formatting.set_bold(true);
    /// assert!(formatting.is_bold_set());
    /// assert!(!formatting.is_empty());
    ///
    /// formatting.set_italic(true);
    /// assert!(formatting.is_italic_set());
    /// assert!(!formatting.is_empty());
    ///
    /// formatting.set_bold(false);
    /// assert!(formatting.is_bold_set());
    /// assert!(!formatting.is_empty());
    ///
    /// formatting.clear_bold();
    /// assert!(!formatting.is_bold_set());
    /// assert!(!formatting.is_empty());
    ///
    /// formatting.clear_italic();
    /// assert!(!formatting.is_italic_set());
    /// assert!(formatting.is_empty());
    /// ```
    #[must_use]
    pub const fn is_empty(self) -> bool {
        const ANY: FormatInner = FormatInner::BOLD_SET
            .union(FormatInner::ITALIC_SET)
            .union(FormatInner::UNDERLINE_SET)
            .union(FormatInner::STRIKETHROUGH_SET)
            .union(FormatInner::OBFUSCATE_SET);

        !self.0.intersects(ANY)
    }

    /// Returns a [`TextOptions`] that merges this [`TextOptions`] with another
    /// [`TextOptions`], preferring the other [`TextOptions`]'s values when they
    /// are present.
    ///
    /// # Example
    ///
    /// ```rust
    /// use froglight_text::text::style::TextOptions;
    ///
    /// let mut bold = TextOptions::empty().with_bold(true).with_strikethrough(true);
    /// let mut italic = TextOptions::empty().with_bold(false).with_italic(true);
    ///
    /// let merged = bold.merge_nested(italic);
    ///
    /// assert!(!merged.is_bold());
    /// assert!(merged.is_bold_set());
    ///
    /// assert!(merged.is_italic());
    /// assert!(merged.is_italic_set());
    ///
    /// assert!(merged.is_strikethrough());
    /// assert!(merged.is_strikethrough_set());
    ///
    /// assert!(!merged.is_underlined());
    /// assert!(!merged.is_underlined_set());
    /// ```
    #[must_use]
    pub const fn merge_nested(mut self, other: TextOptions) -> TextOptions {
        if other.is_bold_set() {
            self.set_bold(other.is_bold());
        }
        if other.is_italic_set() {
            self.set_italic(other.is_italic());
        }
        if other.is_underlined_set() {
            self.set_underlined(other.is_underlined());
        }
        if other.is_strikethrough_set() {
            self.set_strikethrough(other.is_strikethrough());
        }
        if other.is_obfuscated_set() {
            self.set_obfuscated(other.is_obfuscated());
        }
        self
    }

    /// Returns a [`TextOptions`] that removes any formatting options that are
    /// not present in both [`TextOptions`], preferring the other
    /// [`TextOptions`]'s values when they are present.
    ///
    /// # Example
    ///
    /// ```rust
    /// use froglight_text::text::style::TextOptions;
    ///
    /// let mut bold = TextOptions::empty().with_bold(true).with_strikethrough(true);
    /// let mut not_bold = TextOptions::empty().with_bold(false).with_strikethrough(true);
    ///
    /// let intersected = bold.difference_nested(not_bold);
    ///
    /// assert!(!intersected.is_bold());
    /// assert!(intersected.is_bold_set());
    ///
    /// assert!(!intersected.is_strikethrough());
    /// assert!(!intersected.is_strikethrough_set());
    /// ```
    #[must_use]
    pub const fn difference_nested(self, mut other: TextOptions) -> TextOptions {
        if other.is_bold_set() && self.is_bold() == other.is_bold() {
            other.clear_bold();
        }
        if other.is_italic_set() && self.is_italic() == other.is_italic() {
            other.clear_italic();
        }
        if other.is_underlined_set() && self.is_underlined() == other.is_underlined() {
            other.clear_underlined();
        }
        if other.is_strikethrough_set() && self.is_strikethrough() == other.is_strikethrough() {
            other.clear_strikethrough();
        }
        if other.is_obfuscated_set() && self.is_obfuscated() == other.is_obfuscated() {
            other.clear_obfuscated();
        }
        other
    }

    /// Applies the formatting options to a [`Style`].
    #[must_use]
    pub const fn apply_to(self, mut style: Style) -> Style {
        if self.is_bold() {
            style = style.bold();
        }
        if self.is_italic() {
            style = style.italic();
        }
        if self.is_underlined() {
            style = style.underline();
        }
        if self.is_strikethrough() {
            style = style.strike();
        }
        style
    }
}

// -------------------------------------------------------------------------------------------------

macro_rules! impl_format {
    ($is_fn:ident, $is_set_fn:ident, $set_fn:ident, $with_fn:ident, $clear_fn:ident, $flag:ident, $set_flag:ident) => {
        impl TextOptions {
            #[must_use]
            #[doc = concat!("Returns `true` if the text is `", stringify!($flag), "`.")]
            ///
            #[doc = concat!("# Examples")]
            ///
            #[doc = concat!("```rust")]
            #[doc = concat!("use froglight_text::text::style::TextOptions;")]
            ///
            #[doc = concat!("let mut formatting = TextOptions::empty();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(true);")]
            #[doc = concat!("assert!(formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(false);")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($clear_fn), "();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            #[doc = concat!("```")]
            pub const fn $is_fn(&self) -> bool {
                const IS: FormatInner = FormatInner::$set_flag.union(FormatInner::$flag);
                self.0.contains(IS)
            }

            #[must_use]
            #[doc = concat!("Returns `true` if the text is `", stringify!($flag), "`.")]
            ///
            #[doc = concat!("# Examples")]
            ///
            #[doc = concat!("```rust")]
            #[doc = concat!("use froglight_text::text::style::TextOptions;")]
            ///
            #[doc = concat!("let mut formatting = TextOptions::empty();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(true);")]
            #[doc = concat!("assert!(formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(false);")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($clear_fn), "();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            #[doc = concat!("```")]
            pub const fn $is_set_fn(&self) -> bool { self.0.contains(FormatInner::$set_flag) }

            #[doc = concat!("Returns `true` if the text is `", stringify!($flag), "`.")]
            ///
            #[doc = concat!("# Examples")]
            ///
            #[doc = concat!("```rust")]
            #[doc = concat!("use froglight_text::text::style::TextOptions;")]
            ///
            #[doc = concat!("let mut formatting = TextOptions::empty();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(true);")]
            #[doc = concat!("assert!(formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(false);")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($clear_fn), "();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            #[doc = concat!("```")]
            pub const fn $set_fn(&mut self, value: bool) {
                self.0 = self.0.union(FormatInner::$set_flag);
                if value {
                    self.0 = self.0.union(FormatInner::$flag);
                } else {
                    self.0 = self.0.difference(FormatInner::$flag);
                }
            }

            #[must_use]
            #[doc = concat!("Returns `true` if the text is `", stringify!($flag), "`.")]
            ///
            #[doc = concat!("# Examples")]
            ///
            #[doc = concat!("```rust")]
            #[doc = concat!("use froglight_text::text::style::TextOptions;")]
            ///
            #[doc = concat!("let mut formatting = TextOptions::empty();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(true);")]
            #[doc = concat!("assert!(formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(false);")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($clear_fn), "();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            #[doc = concat!("```")]
            pub const fn $with_fn(mut self, value: bool) -> Self {
                self.0 = self.0.union(FormatInner::$set_flag);
                if value {
                    self.0 = self.0.union(FormatInner::$flag);
                } else {
                    self.0 = self.0.difference(FormatInner::$flag);
                }
                self
            }

            #[doc = concat!("Returns `true` if the text is `", stringify!($flag), "`.")]
            ///
            #[doc = concat!("# Examples")]
            ///
            #[doc = concat!("```rust")]
            #[doc = concat!("use froglight_text::text::style::TextOptions;")]
            ///
            #[doc = concat!("let mut formatting = TextOptions::empty();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(true);")]
            #[doc = concat!("assert!(formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($set_fn), "(false);")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(formatting.", stringify!($is_set_fn), "());")]
            ///
            #[doc = concat!("formatting.", stringify!($clear_fn), "();")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_fn), "());")]
            #[doc = concat!("assert!(!formatting.", stringify!($is_set_fn), "());")]
            #[doc = concat!("```")]
            pub const fn $clear_fn(&mut self) {
                const CLEAR: FormatInner = FormatInner::$set_flag.union(FormatInner::$flag);
                self.0 = self.0.difference(CLEAR);
            }
        }
    };
}

impl_format! {
    is_bold,
    is_bold_set,
    set_bold,
    with_bold,
    clear_bold,
    BOLD,
    BOLD_SET
}
impl_format! {
    is_italic,
    is_italic_set,
    set_italic,
    with_italic,
    clear_italic,
    ITALIC,
    ITALIC_SET
}
impl_format! {
    is_underlined,
    is_underlined_set,
    set_underlined,
    with_underline,
    clear_underlined,
    UNDERLINE,
    UNDERLINE_SET
}
impl_format! {
    is_strikethrough,
    is_strikethrough_set,
    set_strikethrough,
    with_strikethrough,
    clear_strikethrough,
    STRIKETHROUGH,
    STRIKETHROUGH_SET
}
impl_format! {
    is_obfuscated,
    is_obfuscated_set,
    set_obfuscated,
    with_obfuscated,
    clear_obfuscated,
    OBFUSCATE,
    OBFUSCATE_SET
}

impl fmt::Debug for TextOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut fmt = f.debug_struct("TextOptions");

        if self.is_bold_set() {
            fmt.field("bold", &self.is_bold());
        }
        if self.is_italic_set() {
            fmt.field("italic", &self.is_italic());
        }
        if self.is_underlined_set() {
            fmt.field("underlined", &self.is_underlined());
        }
        if self.is_strikethrough_set() {
            fmt.field("strikethrough", &self.is_strikethrough());
        }
        if self.is_obfuscated_set() {
            fmt.field("obfuscated", &self.is_obfuscated());
        }

        fmt.finish()
    }
}
impl fmt::Display for TextOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;

        f.write_str("{")?;
        if self.is_bold_set() {
            first = false;
            write!(f, " bold={}", self.is_bold())?;
        }
        if self.is_italic_set() {
            if !first {
                f.write_char(',')?;
            }
            first = false;
            write!(f, " italic={}", self.is_italic())?;
        }
        if self.is_underlined_set() {
            if !first {
                f.write_char(',')?;
            }
            first = false;
            write!(f, " underlined={}", self.is_underlined())?;
        }
        if self.is_strikethrough_set() {
            if !first {
                f.write_char(',')?;
            }
            first = false;
            write!(f, " strikethrough={}", self.is_strikethrough())?;
        }
        if self.is_obfuscated_set() {
            if !first {
                f.write_char(',')?;
            }
            write!(f, " obfuscated={}", self.is_obfuscated())?;
        }

        if !first {
            f.write_char(' ')?;
        }
        f.write_char('}')
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl TextOptions {
    /// Serialize the fields of this [`TextOptions`] into the given
    /// [`SerializeStruct`].
    ///
    /// # Errors
    ///
    /// Returns an error if field serialization fails.
    pub(crate) fn serialize_inline<S: Serializer>(
        self,
        ser: &mut S::SerializeStruct,
    ) -> Result<(), S::Error> {
        if self.is_bold_set() {
            ser.serialize_field("bold", &self.is_bold())?;
        }
        if self.is_italic_set() {
            ser.serialize_field("italic", &self.is_italic())?;
        }
        if self.is_underlined_set() {
            ser.serialize_field("underlined", &self.is_underlined())?;
        }
        if self.is_strikethrough_set() {
            ser.serialize_field("strikethrough", &self.is_strikethrough())?;
        }
        if self.is_obfuscated_set() {
            ser.serialize_field("obfuscated", &self.is_obfuscated())?;
        }
        Ok(())
    }

    /// Count the number of fields that will be serialized.
    #[must_use]
    pub(crate) const fn serialize_fields(self) -> usize {
        self.is_bold_set() as usize
            + self.is_italic_set() as usize
            + self.is_underlined_set() as usize
            + self.is_strikethrough_set() as usize
            + self.is_obfuscated_set() as usize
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
            "bold" => {
                if self.is_bold_set() {
                    Err(Error::duplicate_field("bold"))
                } else {
                    self.set_bold(map.next_value()?);
                    Ok(None)
                }
            }
            "italic" => {
                if self.is_italic_set() {
                    Err(Error::duplicate_field("italic"))
                } else {
                    self.set_italic(map.next_value()?);
                    Ok(None)
                }
            }
            "underlined" => {
                if self.is_underlined_set() {
                    Err(Error::duplicate_field("underlined"))
                } else {
                    self.set_underlined(map.next_value()?);
                    Ok(None)
                }
            }
            "strikethrough" => {
                if self.is_strikethrough_set() {
                    Err(Error::duplicate_field("strikethrough"))
                } else {
                    self.set_strikethrough(map.next_value()?);
                    Ok(None)
                }
            }
            "obfuscated" => {
                if self.is_obfuscated_set() {
                    Err(Error::duplicate_field("obfuscated"))
                } else {
                    self.set_obfuscated(map.next_value()?);
                    Ok(None)
                }
            }
            _ => Ok(Some(field)),
        }
    }
}

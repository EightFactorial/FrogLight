#[cfg(feature = "serde")]
use alloc::borrow::Cow;
use core::fmt;

#[cfg(feature = "serde")]
use serde_core::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

use crate::{prelude::*, text::style::buffer::FixedStr};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextColor {
    Black,
    DarkBlue,
    DarkGreen,
    DarkAqua,
    DarkRed,
    DarkPurple,
    Gold,
    Gray,
    DarkGray,
    Blue,
    Green,
    Aqua,
    Red,
    LightPurple,
    Yellow,
    White,
    Other(u8, u8, u8),
}

impl TextColor {
    /// Create a new [`TextColor`] from it's name or hexadecimal color code.
    ///
    /// # Examples
    ///
    /// ```
    /// use froglight_text::text::style::TextColor;
    ///
    /// assert_eq!(TextColor::from_hex_or_name("black"), Some(TextColor::Black));
    /// assert_eq!(TextColor::from_hex_or_name("red"), Some(TextColor::Red));
    /// assert_eq!(TextColor::from_hex_or_name("green"), Some(TextColor::Green));
    /// assert_eq!(TextColor::from_hex_or_name("blue"), Some(TextColor::Blue));
    ///
    /// assert_eq!(TextColor::from_hex_or_name("#123456"), Some(TextColor::Other(0x12, 0x34, 0x56)));
    /// assert_eq!(TextColor::from_hex_or_name("#abcdef"), Some(TextColor::Other(0xAB, 0xCD, 0xEF)));
    /// ```
    #[must_use]
    pub const fn from_hex_or_name(s: &str) -> Option<Self> {
        match s.as_bytes() {
            b"black" => Some(Self::Black),
            b"dark_blue" => Some(Self::DarkBlue),
            b"dark_green" => Some(Self::DarkGreen),
            b"dark_aqua" => Some(Self::DarkAqua),
            b"dark_red" => Some(Self::DarkRed),
            b"dark_purple" => Some(Self::DarkPurple),
            b"gold" => Some(Self::Gold),
            b"gray" => Some(Self::Gray),
            b"dark_gray" => Some(Self::DarkGray),
            b"blue" => Some(Self::Blue),
            b"green" => Some(Self::Green),
            b"aqua" => Some(Self::Aqua),
            b"red" => Some(Self::Red),
            b"light_purple" => Some(Self::LightPurple),
            b"yellow" => Some(Self::Yellow),
            b"white" => Some(Self::White),
            _ => Self::from_hex(s),
        }
    }

    /// Get the name or hexadecimal color code as a string slice.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_text::text::style::TextColor;
    ///
    /// TextColor::Black.as_hex_or_name(|s| assert_eq!(s, "black"));
    /// TextColor::Red.as_hex_or_name(|s| assert_eq!(s, "red"));
    /// TextColor::Green.as_hex_or_name(|s| assert_eq!(s, "green"));
    /// TextColor::Blue.as_hex_or_name(|s| assert_eq!(s, "blue"));
    ///
    /// TextColor::Other(0x12, 0x34, 0x56).as_hex_or_name(|s| assert_eq!(s, "#123456"));
    /// TextColor::Other(0xAB, 0xCD, 0xEF).as_hex_or_name(|s| assert_eq!(s, "#ABCDEF"));
    /// ```
    pub fn as_hex_or_name<R>(self, f: impl FnOnce(&str) -> R) -> R {
        match self {
            Self::Black => f("black"),
            Self::DarkBlue => f("dark_blue"),
            Self::DarkGreen => f("dark_green"),
            Self::DarkAqua => f("dark_aqua"),
            Self::DarkRed => f("dark_red"),
            Self::DarkPurple => f("dark_purple"),
            Self::Gold => f("gold"),
            Self::Gray => f("gray"),
            Self::DarkGray => f("dark_gray"),
            Self::Blue => f("blue"),
            Self::Green => f("green"),
            Self::Aqua => f("aqua"),
            Self::Red => f("red"),
            Self::LightPurple => f("light_purple"),
            Self::Yellow => f("yellow"),
            Self::White => f("white"),
            Self::Other(r, g, b) => f(rgb_to_hex(r, g, b).as_str()),
        }
    }

    // ---

    /// Create a [`TextColor`] from a hexadecimal color code.
    ///
    /// # Examples
    ///
    /// ```
    /// use froglight_text::text::style::TextColor;
    ///
    /// assert_eq!(TextColor::from_hex("#000000"), Some(TextColor::Black));
    /// assert_eq!(TextColor::from_hex("#FF5555"), Some(TextColor::Red));
    /// assert_eq!(TextColor::from_hex("#55FF55"), Some(TextColor::Green));
    /// assert_eq!(TextColor::from_hex("#5555FF"), Some(TextColor::Blue));
    ///
    /// assert_eq!(TextColor::from_hex("#123456"), Some(TextColor::Other(0x12, 0x34, 0x56)));
    /// assert_eq!(TextColor::from_hex("#abcdef"), Some(TextColor::Other(0xAB, 0xCD, 0xEF)));
    /// ```
    #[must_use]
    pub const fn from_hex(hex: &str) -> Option<Self> {
        match hex.as_bytes() {
            b"#000000" => Some(Self::Black),
            b"#0000AA" => Some(Self::DarkBlue),
            b"#00AA00" => Some(Self::DarkGreen),
            b"#00AAAA" => Some(Self::DarkAqua),
            b"#AA0000" => Some(Self::DarkRed),
            b"#AA00AA" => Some(Self::DarkPurple),
            b"#FFAA00" => Some(Self::Gold),
            b"#AAAAAA" => Some(Self::Gray),
            b"#555555" => Some(Self::DarkGray),
            b"#5555FF" => Some(Self::Blue),
            b"#55FF55" => Some(Self::Green),
            b"#55FFFF" => Some(Self::Aqua),
            b"#FF5555" => Some(Self::Red),
            b"#FF55FF" => Some(Self::LightPurple),
            b"#FFFF55" => Some(Self::Yellow),
            b"#FFFFFF" => Some(Self::White),
            _ => {
                if let Some([r, g, b]) = hex_to_rgb(hex) {
                    Some(Self::Other(r, g, b))
                } else {
                    None
                }
            }
        }
    }

    /// Get the hexadecimal color code as a string slice.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_text::text::style::TextColor;
    ///
    /// assert_eq!(TextColor::Black.as_hex(), "#000000");
    /// assert_eq!(TextColor::Red.as_hex(), "#FF5555");
    /// assert_eq!(TextColor::Green.as_hex(), "#55FF55");
    /// assert_eq!(TextColor::Blue.as_hex(), "#5555FF");
    ///
    /// assert_eq!(TextColor::Other(0x12, 0x34, 0x56).as_hex(), "#123456");
    /// assert_eq!(TextColor::Other(0xAB, 0xCD, 0xEF).as_hex(), "#ABCDEF");
    /// ```
    #[must_use]
    pub const fn as_hex(&self) -> FixedStr<7> {
        match self {
            Self::Black => const { FixedStr::try_from_str("#000000").unwrap() },
            Self::DarkBlue => const { FixedStr::try_from_str("#0000AA").unwrap() },
            Self::DarkGreen => const { FixedStr::try_from_str("#00AA00").unwrap() },
            Self::DarkAqua => const { FixedStr::try_from_str("#00AAAA").unwrap() },
            Self::DarkRed => const { FixedStr::try_from_str("#AA0000").unwrap() },
            Self::DarkPurple => const { FixedStr::try_from_str("#AA00AA").unwrap() },
            Self::Gold => const { FixedStr::try_from_str("#FFAA00").unwrap() },
            Self::Gray => const { FixedStr::try_from_str("#AAAAAA").unwrap() },
            Self::DarkGray => const { FixedStr::try_from_str("#555555").unwrap() },
            Self::Blue => const { FixedStr::try_from_str("#5555FF").unwrap() },
            Self::Green => const { FixedStr::try_from_str("#55FF55").unwrap() },
            Self::Aqua => const { FixedStr::try_from_str("#55FFFF").unwrap() },
            Self::Red => const { FixedStr::try_from_str("#FF5555").unwrap() },
            Self::LightPurple => const { FixedStr::try_from_str("#FF55FF").unwrap() },
            Self::Yellow => const { FixedStr::try_from_str("#FFFF55").unwrap() },
            Self::White => const { FixedStr::try_from_str("#FFFFFF").unwrap() },
            Self::Other(r, g, b) => rgb_to_hex(*r, *g, *b),
        }
    }

    // ---

    /// Create a [`TextColor`] from an RGB color code.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_text::text::style::TextColor;
    ///
    /// assert_eq!(TextColor::from_rgb(0, 0, 0), TextColor::Black);
    /// assert_eq!(TextColor::from_rgb(255, 85, 85), TextColor::Red);
    /// assert_eq!(TextColor::from_rgb(85, 255, 85), TextColor::Green);
    /// assert_eq!(TextColor::from_rgb(85, 85, 255), TextColor::Blue);
    ///
    /// assert_eq!(TextColor::from_rgb(0x12, 0x34, 0x56), TextColor::Other(0x12, 0x34, 0x56));
    /// assert_eq!(TextColor::from_rgb(0xAB, 0xCD, 0xEF), TextColor::Other(0xAB, 0xCD, 0xEF));
    /// ```
    #[must_use]
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        match (r, g, b) {
            (0, 0, 0) => Self::Black,
            (0, 0, 170) => Self::DarkBlue,
            (0, 170, 0) => Self::DarkGreen,
            (0, 170, 170) => Self::DarkAqua,
            (170, 0, 0) => Self::DarkRed,
            (170, 0, 170) => Self::DarkPurple,
            (255, 170, 0) => Self::Gold,
            (170, 170, 170) => Self::Gray,
            (85, 85, 85) => Self::DarkGray,
            (85, 85, 255) => Self::Blue,
            (85, 255, 85) => Self::Green,
            (85, 255, 255) => Self::Aqua,
            (255, 85, 85) => Self::Red,
            (255, 85, 255) => Self::LightPurple,
            (255, 255, 85) => Self::Yellow,
            (255, 255, 255) => Self::White,
            _ => Self::Other(r, g, b),
        }
    }

    /// Get the RGB representation of this color code.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_text::text::style::TextColor;
    ///
    /// assert_eq!(TextColor::Black.as_rgb(), [0, 0, 0]);
    /// assert_eq!(TextColor::Red.as_rgb(), [255, 85, 85]);
    /// assert_eq!(TextColor::Green.as_rgb(), [85, 255, 85]);
    /// assert_eq!(TextColor::Blue.as_rgb(), [85, 85, 255]);
    ///
    /// assert_eq!(TextColor::Other(0x12, 0x34, 0x56).as_rgb(), [0x12, 0x34, 0x56]);
    /// assert_eq!(TextColor::Other(0xAB, 0xCD, 0xEF).as_rgb(), [0xAB, 0xCD, 0xEF]);
    /// ```
    #[must_use]
    pub const fn as_rgb(&self) -> [u8; 3] {
        match self {
            Self::Black => [0, 0, 0],
            Self::DarkBlue => [0, 0, 170],
            Self::DarkGreen => [0, 170, 0],
            Self::DarkAqua => [0, 170, 170],
            Self::DarkRed => [170, 0, 0],
            Self::DarkPurple => [170, 0, 170],
            Self::Gold => [255, 170, 0],
            Self::Gray => [170, 170, 170],
            Self::DarkGray => [85, 85, 85],
            Self::Blue => [85, 85, 255],
            Self::Green => [85, 255, 85],
            Self::Aqua => [85, 255, 255],
            Self::Red => [255, 85, 85],
            Self::LightPurple => [255, 85, 255],
            Self::Yellow => [255, 255, 85],
            Self::White => [255, 255, 255],
            Self::Other(r, g, b) => [*r, *g, *b],
        }
    }

    // ---

    /// Create a [`TextColor`] from a decimal color code.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_text::text::style::TextColor;
    ///
    /// assert_eq!(TextColor::from_decimal(0x000000), TextColor::Black);
    /// assert_eq!(TextColor::from_decimal(0xFF5555), TextColor::Red);
    /// assert_eq!(TextColor::from_decimal(0x55FF55), TextColor::Green);
    /// assert_eq!(TextColor::from_decimal(0x5555FF), TextColor::Blue);
    ///
    /// assert_eq!(TextColor::from_decimal(0x123456), TextColor::Other(0x12, 0x34, 0x56));
    /// assert_eq!(TextColor::from_decimal(0xABCDEF), TextColor::Other(0xAB, 0xCD, 0xEF));
    /// ```
    #[must_use]
    #[expect(clippy::unreadable_literal, reason = "Hexadecimal")]
    pub const fn from_decimal(decimal: u32) -> Self {
        match decimal {
            0x000000 => Self::Black,
            0x0000AA => Self::DarkBlue,
            0x00AA00 => Self::DarkGreen,
            0x00AAAA => Self::DarkAqua,
            0xAA0000 => Self::DarkRed,
            0xAA00AA => Self::DarkPurple,
            0xFFAA00 => Self::Gold,
            0xAAAAAA => Self::Gray,
            0x555555 => Self::DarkGray,
            0x5555FF => Self::Blue,
            0x55FF55 => Self::Green,
            0x55FFFF => Self::Aqua,
            0xFF5555 => Self::Red,
            0xFF55FF => Self::LightPurple,
            0xFFFF55 => Self::Yellow,
            0xFFFFFF => Self::White,
            _ => {
                let [r, g, b] = decimal_to_rgb(decimal);
                Self::Other(r, g, b)
            }
        }
    }

    /// Get the decimal representation of this color code.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_text::text::style::TextColor;
    ///
    /// assert_eq!(TextColor::Black.as_decimal(), 0x000000);
    /// assert_eq!(TextColor::Red.as_decimal(), 0xFF5555);
    /// assert_eq!(TextColor::Green.as_decimal(), 0x55FF55);
    /// assert_eq!(TextColor::Blue.as_decimal(), 0x5555FF);
    ///
    /// assert_eq!(TextColor::Other(0x12, 0x34, 0x56).as_decimal(), 0x123456);
    /// assert_eq!(TextColor::Other(0xAB, 0xCD, 0xEF).as_decimal(), 0xABCDEF);
    /// ```
    #[must_use]
    #[expect(clippy::unreadable_literal, reason = "Hexadecimal")]
    pub const fn as_decimal(&self) -> u32 {
        match self {
            Self::Black => 0x000000,
            Self::DarkBlue => 0x0000AA,
            Self::DarkGreen => 0x00AA00,
            Self::DarkAqua => 0x00AAAA,
            Self::DarkRed => 0xAA0000,
            Self::DarkPurple => 0xAA00AA,
            Self::Gold => 0xFFAA00,
            Self::Gray => 0xAAAAAA,
            Self::DarkGray => 0x555555,
            Self::Blue => 0x5555FF,
            Self::Green => 0x55FF55,
            Self::Aqua => 0x55FFFF,
            Self::Red => 0xFF5555,
            Self::LightPurple => 0xFF55FF,
            Self::Yellow => 0xFFFF55,
            Self::White => 0xFFFFFF,
            Self::Other(r, g, b) => rgb_to_decimal(*r, *g, *b),
        }
    }

    // ---

    /// Create a [`Style`] with a foreground and background color.
    ///
    /// Used for formatting terminal text with the [`yansi`] crate.
    #[inline]
    #[must_use]
    pub const fn create_style(fg: Self, bg: Self) -> Style {
        fg.as_fg_to(bg.as_bg_to(Style::new()))
    }

    /// Use this color as the foreground color of the given [`Style`].
    ///
    /// Used for formatting terminal text with the [`yansi`] crate.
    #[must_use]
    pub const fn as_fg_to(self, style: Style) -> Style {
        match self {
            Self::Black => style.fg(Color::Black),
            Self::DarkBlue => style.fg(Color::DarkBlue),
            Self::DarkGreen => style.fg(Color::DarkGreen),
            Self::DarkAqua => style.fg(Color::DarkAqua),
            Self::DarkRed => style.fg(Color::DarkRed),
            Self::DarkPurple => style.fg(Color::DarkPurple),
            Self::Gold => style.fg(Color::Gold),
            Self::Gray => style.fg(Color::Gray),
            Self::DarkGray => style.fg(Color::DarkGray),
            Self::Blue => style.fg(Color::Blue),
            Self::Green => style.fg(Color::Green),
            Self::Aqua => style.fg(Color::Aqua),
            Self::Red => style.fg(Color::Red),
            Self::LightPurple => style.fg(Color::LightPurple),
            Self::Yellow => style.fg(Color::Yellow),
            Self::White => style.fg(Color::White),
            Self::Other(r, g, b) => style.fg_yansi(::yansi::Color::Rgb(r, g, b)),
        }
    }

    /// Use this color as the background color of the given [`Style`].
    ///
    /// Used for formatting terminal text with the [`yansi`] crate.
    #[must_use]
    pub const fn as_bg_to(self, style: Style) -> Style {
        match self {
            Self::Black => style.bg(Color::Black),
            Self::DarkBlue => style.bg(Color::DarkBlue),
            Self::DarkGreen => style.bg(Color::DarkGreen),
            Self::DarkAqua => style.bg(Color::DarkAqua),
            Self::DarkRed => style.bg(Color::DarkRed),
            Self::DarkPurple => style.bg(Color::DarkPurple),
            Self::Gold => style.bg(Color::Gold),
            Self::Gray => style.bg(Color::Gray),
            Self::DarkGray => style.bg(Color::DarkGray),
            Self::Blue => style.bg(Color::Blue),
            Self::Green => style.bg(Color::Green),
            Self::Aqua => style.bg(Color::Aqua),
            Self::Red => style.bg(Color::Red),
            Self::LightPurple => style.bg(Color::LightPurple),
            Self::Yellow => style.bg(Color::Yellow),
            Self::White => style.bg(Color::White),
            Self::Other(r, g, b) => style.bg_yansi(::yansi::Color::Rgb(r, g, b)),
        }
    }
}

impl fmt::Debug for TextColor {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_hex_or_name(|s| f.write_str(s))
    }
}
impl fmt::Display for TextColor {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_hex_or_name(|s| f.write_str(s))
    }
}

#[cfg(feature = "serde")]
impl Serialize for TextColor {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        self.as_hex_or_name(|s| ser.serialize_str(s))
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for TextColor {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let hex = Cow::<'de, str>::deserialize(de)?;
        Self::from_hex_or_name(hex.as_ref()).ok_or_else(|| {
            Error::custom(alloc::format!("invalid name or hexadecimal color: {hex:?}"))
        })
    }
}

// -------------------------------------------------------------------------------------------------

#[must_use]
const fn hex_to_rgb(hex: &str) -> Option<[u8; 3]> {
    let hex = hex.as_bytes();
    if hex.len() != 7 || hex[0] != b'#' {
        return None;
    }

    let mut rgb = [0u8; 3];

    let mut i = 1;
    while i < 7 {
        let digit = match hex[i] {
            b'0'..=b'9' => hex[i] - b'0',
            b'A'..=b'F' => hex[i] - b'A' + 10,
            b'a'..=b'f' => hex[i] - b'a' + 10,
            _ => return None,
        };

        let ri = (i - 1) / 2;
        rgb[ri] = (rgb[ri] << 4) | digit;

        i += 1;
    }

    Some(rgb)
}

#[must_use]
const fn rgb_to_hex(r: u8, g: u8, b: u8) -> FixedStr<7> {
    const CHARS: &[u8; 16] = b"0123456789ABCDEF";

    unsafe {
        FixedStr::new_unchecked([
            b'#',
            CHARS[(r >> 4) as usize],
            CHARS[(r & 0x0F) as usize],
            CHARS[(g >> 4) as usize],
            CHARS[(g & 0x0F) as usize],
            CHARS[(b >> 4) as usize],
            CHARS[(b & 0x0F) as usize],
        ])
    }
}

// -------------------------------------------------------------------------------------------------

#[must_use]
const fn rgb_to_decimal(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

#[must_use]
const fn decimal_to_rgb(decimal: u32) -> [u8; 3] {
    [((decimal >> 16) & 0xFF) as u8, ((decimal >> 8) & 0xFF) as u8, (decimal & 0xFF) as u8]
}

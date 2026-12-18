use core::{error, fmt};

use serde_core::de;
use simdutf8::basic::Utf8Error;

/// A deserialization error.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub enum DeError {
    /// The reader returned an invalid boolean.
    InvalidBool(u8),
    /// The reader returned an invalid UTF-8 string.
    InvalidUtf8(Utf8Error),
    /// The reader returned an invalid enum variant.
    InvalidEnum(usize, &'static [&'static str]),
    /// The reader cannot provide at least `n` more bytes.
    EndOfInput(usize),

    /// Some other error occurred.
    #[cfg(feature = "alloc")]
    Other(alloc::string::String),
    /// Some other error occurred.
    #[cfg(not(feature = "alloc"))]
    Other,
}

impl DeError {
    /// Creates a new [`DeError`] indicating that the reader is empty.
    #[inline]
    #[must_use]
    pub const fn end_of_input(requested: usize) -> Self { Self::EndOfInput(requested) }

    /// Creates a new [`DeError`] with an error message.
    #[allow(unused_variables, reason = "Not possible to use without `alloc`")]
    pub fn other<T: fmt::Display>(msg: T) -> Self {
        cfg_select! {
            feature = "alloc" => Self::Other(alloc::format!("{msg}")),
            _ => Self::Other,
        }
    }
}

impl de::Error for DeError {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self { Self::other(msg) }
}

impl From<Utf8Error> for DeError {
    #[inline]
    fn from(err: Utf8Error) -> Self { Self::InvalidUtf8(err) }
}

// -------------------------------------------------------------------------------------------------

impl error::Error for DeError {}

impl fmt::Display for DeError {
    #[allow(unreachable_patterns, reason = "Non-exhaustive")]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBool(b) => write!(f, "invalid boolean value: {b}"),
            Self::InvalidUtf8(_) => write!(f, "invalid UTF-8 string"),
            Self::InvalidEnum(idx, _) => write!(f, "invalid enum variant: {idx}"),
            Self::EndOfInput(n) => write!(f, "end of input: requested {n} more bytes"),

            #[cfg(feature = "alloc")]
            Self::Other(msg) => write!(f, "an unknown error occurred: {msg}"),
            _ => write!(f, "an unknown error occurred"),
        }
    }
}

use core::{error, fmt};

use serde_core::de;

/// A deserialization error.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub enum DeError {
    /// The reader returned an invalid boolean.
    InvalidBool(u8),
    /// The reader returned an invalid enum variant.
    InvalidEnum(u64, &'static [&'static str]),

    /// The reader returned an invalid UTF-8 sequence.
    Utf8Error,
    /// The reader cannot provide at least `n` more bytes.
    EndOfInput(usize),

    /// Some other error occurred.
    Other(alloc::string::String),
}

impl DeError {
    /// Creates a new [`DeError`] indicating that the reader is empty.
    #[inline]
    #[must_use]
    pub const fn end_of_input(requested: usize) -> Self { Self::EndOfInput(requested) }

    /// Creates a new [`DeError`] with an error message.
    pub fn other<T: fmt::Display>(msg: T) -> Self { Self::Other(alloc::format!("{msg}")) }
}

impl de::Error for DeError {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self { Self::other(msg) }
}

// -------------------------------------------------------------------------------------------------

impl error::Error for DeError {}

impl fmt::Display for DeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBool(b) => write!(f, "invalid boolean: {b}"),
            Self::InvalidEnum(idx, _) => write!(f, "invalid enum variant: {idx}"),
            Self::Utf8Error => write!(f, "invalid UTF-8 sequence"),
            Self::EndOfInput(n) => write!(f, "end of input: requested {n} more bytes"),
            Self::Other(msg) => write!(f, "an unknown error occurred: {msg}"),
        }
    }
}

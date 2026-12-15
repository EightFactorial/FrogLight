use core::{error, fmt};

use simdutf8::basic::Utf8Error;

/// A deserialization error.
#[non_exhaustive]
pub enum DeError {
    /// The reader returned an invalid boolean.
    InvalidBool(u8),
    /// The reader returned an invalid UTF-8 string.
    InvalidUtf8(Utf8Error),
}

impl DeError {
    /// Creates a new [`DeError`] indicating that the reader is empty.
    #[must_use]
    pub fn reader_empty(requested: usize) -> Self {
        trace_ext!("Reader empty, requested: {requested}");
        todo!()
    }
}

impl serde_core::de::Error for DeError {
    fn custom<T: fmt::Display>(_msg: T) -> Self { todo!() }
}

impl From<Utf8Error> for DeError {
    fn from(err: Utf8Error) -> Self { Self::InvalidUtf8(err) }
}

// -------------------------------------------------------------------------------------------------

impl error::Error for DeError {}

impl fmt::Debug for DeError {
    #[allow(unreachable_patterns, reason = "Non-exhaustive")]
    #[allow(clippy::match_single_binding, reason = "Non-exhaustive")]
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            _ => todo!(),
        }
    }
}
impl fmt::Display for DeError {
    #[allow(unreachable_patterns, reason = "Non-exhaustive")]
    #[allow(clippy::match_single_binding, reason = "Non-exhaustive")]
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            _ => todo!(),
        }
    }
}

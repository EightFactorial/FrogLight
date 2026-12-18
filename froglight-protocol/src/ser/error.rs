use core::{error, fmt};

/// A serialization error.
#[non_exhaustive]
#[derive(Debug)]
pub enum SerError {
    /// The writer's buffer is full and cannot fit `n` more bytes.
    WriterFull(usize),

    /// An [`std::io::Error`] occurred while writing to the writer.
    #[cfg(feature = "std")]
    StdIo(std::io::Error),

    /// Some other error occurred.
    #[cfg(feature = "alloc")]
    Other(alloc::string::String),
    /// Some other error occurred.
    #[cfg(not(feature = "alloc"))]
    Other,
}

impl SerError {
    /// Creates a new [`SerError`] indicating that the writer is full.
    ///
    /// This is only possible when writing to fixed-size buffers such as slices.
    #[must_use]
    pub const fn writer_full(remaining: usize) -> Self { Self::WriterFull(remaining) }

    /// Creates a new [`SerError`] with an error message.
    #[allow(unused_variables, reason = "Not possible to use without `alloc`")]
    pub fn other<T: fmt::Display>(msg: T) -> Self {
        cfg_select! {
            feature = "alloc" => Self::Other(alloc::format!("{msg}")),
            _ => Self::Other,
        }
    }
}

impl serde_core::ser::Error for SerError {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self { Self::other(msg) }
}

#[cfg(feature = "std")]
impl From<std::io::Error> for SerError {
    fn from(err: std::io::Error) -> Self { Self::StdIo(err) }
}

// -------------------------------------------------------------------------------------------------

impl error::Error for SerError {}

impl fmt::Display for SerError {
    #[allow(unused_variables, reason = "TODO")]
    #[allow(unreachable_patterns, reason = "Non-exhaustive")]
    #[allow(clippy::match_single_binding, reason = "Non-exhaustive")]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(feature = "std")]
            Self::StdIo(err) => fmt::Display::fmt(err, f),
            _ => todo!(),
        }
    }
}

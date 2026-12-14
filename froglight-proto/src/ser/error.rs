use core::{error, fmt};

/// A serialization error.
#[non_exhaustive]
pub enum SerError {
    /// An [`std::io::Error`] occurred while writing to the writer.
    #[cfg(feature = "std")]
    StdIo(std::io::Error),
}

impl serde_core::ser::Error for SerError {
    fn custom<T: fmt::Display>(_msg: T) -> Self { todo!() }
}

impl SerError {
    /// Creates a new [`SerError`] indicating that the writer is full.
    ///
    /// This is only possible when writing to fixed-size buffers such as slices.
    #[must_use]
    pub fn writer_full(remaining: usize) -> Self {
        trace_ext!("Writer full, remaining: {remaining}");
        todo!()
    }
}

// -------------------------------------------------------------------------------------------------

impl error::Error for SerError {}

impl fmt::Debug for SerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(feature = "std")]
            Self::StdIo(err) => fmt::Debug::fmt(err, f),
        }
    }
}
impl fmt::Display for SerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(feature = "std")]
            Self::StdIo(err) => fmt::Display::fmt(err, f),
        }
    }
}

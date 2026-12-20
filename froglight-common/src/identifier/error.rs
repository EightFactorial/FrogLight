use core::{error, fmt};

/// An error that occurs when creating an
/// [`Identifier`](crate::prelude::Identifier).
#[derive(Debug, Clone, Copy)]
pub enum IdentifierError {
    /// The string has no namespace separator (`:`),
    /// but is otherwise valid.
    RequiresNamespace,
    /// The string either starts with, ends with,
    /// or contains more than one namespace separator (`:`).
    Invalid,
}

impl IdentifierError {
    /// Returns a static string describing the error.
    #[must_use]
    pub(super) const fn describe(self) -> &'static str {
        match self {
            IdentifierError::RequiresNamespace => "Invalid identifier: requires a namespace",
            IdentifierError::Invalid => "Invalid identifier",
        }
    }
}

impl fmt::Display for IdentifierError {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.describe()) }
}

impl error::Error for IdentifierError {}

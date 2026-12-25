use core::str::Chars;
#[cfg(feature = "std")]
use std::io;

use super::DeError;

/// A `no_std`-friendly trait for reading strings.
pub trait Readable<'de> {
    /// Read a single character from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the reader is unable to provide a character.
    fn read_char(&mut self) -> Result<char, DeError>;

    /// Returns the remaining string of the reader.
    fn remaining(&self) -> &'de str;

    /// Consumes `n` chars from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the reader is unable to consume the requested number
    /// of chars.
    fn consume(&mut self, n: usize) -> Result<(), DeError>;
}

// -------------------------------------------------------------------------------------------------

impl<'de> Readable<'de> for &'de str {
    fn read_char(&mut self) -> Result<char, DeError> {
        let mut chars = self.chars();
        let ch = chars.read_char()?;
        *self = chars.as_str();
        Ok(ch)
    }

    fn remaining(&self) -> &'de str { self }

    fn consume(&mut self, n: usize) -> Result<(), DeError> {
        let mut chars = self.chars();
        chars.consume(n)?;
        *self = chars.as_str();
        Ok(())
    }
}

impl<'de> Readable<'de> for Chars<'de> {
    fn read_char(&mut self) -> Result<char, DeError> { self.next().ok_or(DeError::EndOfInput(1)) }

    fn remaining(&self) -> &'de str { self.as_str() }

    fn consume(&mut self, n: usize) -> Result<(), DeError> {
        for _ in self.take(n) {}
        Ok(())
    }
}

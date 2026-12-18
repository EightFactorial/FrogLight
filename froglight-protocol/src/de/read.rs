#[cfg(feature = "std")]
use std::io;

use super::DeError;

/// A `no_std`-friendly trait for reading bytes.
pub trait Readable<'de> {
    /// Reads a single byte from the reader.
    ///
    /// By default, this method calls [`Readable::read_bytes`].
    ///
    /// # Errors
    ///
    /// Returns an error if the reader is unable to provide the requested byte.
    #[inline]
    fn read_byte(&mut self) -> Result<u8, DeError> {
        let mut byte = 0u8;
        self.read_bytes(core::slice::from_mut(&mut byte))?;
        Ok(byte)
    }

    /// Fill a buffer with bytes from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the reader is unable to provide the requested number
    /// of bytes.
    fn read_bytes(&mut self, buf: &mut [u8]) -> Result<(), DeError>;

    /// Takes a slice of `n` bytes from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the reader is unable to provide the requested number
    /// of bytes.
    fn take_bytes(&mut self, n: usize) -> Result<&'de [u8], DeError>;

    /// Returns the remaining bytes in the reader.
    fn remaining(&self) -> &'de [u8];

    /// Consumes `n` bytes from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the reader is unable to consume the requested number
    /// of bytes.
    fn consume(&mut self, n: usize) -> Result<(), DeError>;
}

// -------------------------------------------------------------------------------------------------

impl<'de> Readable<'de> for &'de [u8] {
    fn read_bytes(&mut self, buf: &mut [u8]) -> Result<(), DeError> {
        if self.remaining().len() >= buf.len() {
            let (head, tail) = core::mem::take(self).split_at(buf.len());
            buf.copy_from_slice(head);
            *self = tail;

            Ok(())
        } else {
            Err(DeError::end_of_input(buf.len()))
        }
    }

    fn take_bytes(&mut self, n: usize) -> Result<&'de [u8], DeError> {
        if self.remaining().len() >= n {
            let (head, tail) = self.remaining().split_at(n);
            *self = tail;

            Ok(head)
        } else {
            Err(DeError::end_of_input(n))
        }
    }

    fn remaining(&self) -> &'de [u8] { self }

    fn consume(&mut self, n: usize) -> Result<(), DeError> {
        if self.len() >= n {
            *self = &self[n..];

            Ok(())
        } else {
            Err(DeError::end_of_input(n))
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "std")]
#[expect(clippy::cast_possible_truncation, reason = "Should never happen")]
impl<'de> Readable<'de> for io::Cursor<&'de [u8]> {
    fn read_bytes(&mut self, buf: &mut [u8]) -> Result<(), DeError> {
        if self.remaining().len() >= buf.len() {
            let start = self.position() as usize;
            let end = start + buf.len();

            buf.copy_from_slice(&self.get_ref()[start..end]);
            self.set_position(end as u64);

            Ok(())
        } else {
            Err(DeError::end_of_input(buf.len()))
        }
    }

    fn take_bytes(&mut self, n: usize) -> Result<&'de [u8], DeError> {
        if self.remaining().len() >= n {
            let start = self.position() as usize;
            let end = start + n;

            let bytes = &self.get_ref()[start..end];
            self.set_position(end as u64);

            Ok(bytes)
        } else {
            Err(DeError::end_of_input(n))
        }
    }

    fn remaining(&self) -> &'de [u8] {
        let start = self.position() as usize;

        self.get_ref().get(start..).unwrap_or(&[])
    }

    fn consume(&mut self, n: usize) -> Result<(), DeError> {
        if self.remaining().len() >= n {
            self.set_position(self.position() + n as u64);

            Ok(())
        } else {
            Err(DeError::end_of_input(n))
        }
    }
}

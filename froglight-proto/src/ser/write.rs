#[cfg(feature = "std")]
use std::io;

use super::SerError;

/// A `no_std`-friendly trait for writing bytes.
///
/// If `std` is enabled, this trait is implemented over [`std::io::Write`].
pub trait Writable {
    /// Writes a single byte to the writer.
    ///
    /// By default, this method calls [`Writable::write_bytes`].
    ///
    /// # Errors
    ///
    /// Returns an error if the writer is unable to accept the byte.
    #[inline]
    fn write_byte(&mut self, byte: u8) -> Result<usize, SerError> {
        self.write_bytes(core::slice::from_ref(&byte))
    }

    /// Writes a slice of bytes to the writer and returns the number
    /// of bytes written.
    ///
    /// # Errors
    ///
    /// Returns an error if the writer is unable to accept the bytes.
    fn write_bytes(&mut self, bytes: &[u8]) -> Result<usize, SerError>;
}

// -------------------------------------------------------------------------------------------------

#[cfg(not(feature = "std"))]
impl Writable for &mut [u8] {
    fn write_bytes(&mut self, bytes: &[u8]) -> Result<usize, SerError> {
        if self.len() >= bytes.len() {
            let (head, tail) = core::mem::take(self).split_at_mut(bytes.len());
            head.copy_from_slice(bytes);
            *self = tail;

            Ok(bytes.len())
        } else {
            Err(SerError::writer_full(bytes.len()))
        }
    }
}

#[cfg(all(not(feature = "std"), feature = "alloc"))]
impl Writable for alloc::vec::Vec<u8> {
    fn write_byte(&mut self, byte: u8) -> Result<usize, SerError> {
        self.push(byte);
        Ok(1)
    }

    fn write_bytes(&mut self, bytes: &[u8]) -> Result<usize, SerError> {
        self.extend_from_slice(bytes);
        Ok(bytes.len())
    }
}

#[cfg(not(feature = "std"))]
impl<W: Writable> Writable for &mut W {
    #[inline]
    fn write_bytes(&mut self, bytes: &[u8]) -> Result<usize, SerError> {
        <W as Writable>::write_bytes(self, bytes)
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "std")]
impl<W: io::Write> Writable for W {
    fn write_bytes(&mut self, bytes: &[u8]) -> Result<usize, SerError> {
        match W::write_all(self, bytes) {
            Ok(()) => Ok(bytes.len()),
            Err(err) => Err(SerError::StdIo(err)),
        }
    }
}

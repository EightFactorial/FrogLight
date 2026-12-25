#[cfg(feature = "std")]
use std::io;

use super::SerError;

/// A `no_std`-friendly trait for writing bytes.
///
/// If `std` is enabled, this trait is implemented over [`std::io::Write`].
pub trait Writable {
    /// Writes a string slice to the writer and returns the number
    /// of bytes written.
    ///
    /// # Errors
    ///
    /// Returns an error if the writer is unable to accept the string.
    fn write_str(&mut self, str: &str) -> Result<usize, SerError>;
}

// -------------------------------------------------------------------------------------------------

#[cfg(not(feature = "std"))]
impl Writable for &mut [u8] {
    fn write_str(&mut self, str: &str) -> Result<usize, SerError> {
        let bytes = str.as_bytes();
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

#[cfg(not(feature = "std"))]
impl Writable for &mut str {
    fn write_str(&mut self, str: &str) -> Result<usize, SerError> {
        if self.len() >= str.len() {
            let Some((head, tail)) = core::mem::take(self).split_at_mut_checked(str.len()) else {
                return Err(SerError::Utf8Error);
            };

            // SAFETY:
            // Both `head` and `str` are valid UTF-8 strings of the same length.
            unsafe {
                let head = head.as_bytes_mut();
                let bytes = str.as_bytes();
                head.copy_from_slice(bytes);
                *self = tail;
            }

            Ok(str.len())
        } else {
            Err(SerError::writer_full(str.len()))
        }
    }
}

#[cfg(not(feature = "std"))]
impl Writable for alloc::vec::Vec<u8> {
    fn write_str(&mut self, str: &str) -> Result<usize, SerError> {
        self.extend_from_slice(bytes);
        Ok(bytes.len())
    }
}

#[cfg(not(feature = "std"))]
impl Writable for alloc::string::String {
    fn write_str(&mut self, str: &str) -> Result<usize, SerError> {
        self.push_str(str);
        Ok(str.len())
    }
}

#[cfg(not(feature = "std"))]
impl<W: Writable> Writable for &mut W {
    #[inline]
    fn write_str(&mut self, str: &str) -> Result<usize, SerError> {
        <W as Writable>::write_str(self, bytes)
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "std")]
impl<W: io::Write> Writable for W {
    fn write_str(&mut self, str: &str) -> Result<usize, SerError> {
        match W::write_all(self, str.as_bytes()) {
            Ok(()) => Ok(str.len()),
            Err(err) => Err(SerError::StdIo(err)),
        }
    }
}

// -------------------------------------------------------------------------------------------------

/// A workaround for implementation rules,
/// where `String` possibly implements `io::Write` in the future.
#[repr(transparent)]
pub(super) struct StringWriter<'a>(pub &'a mut alloc::string::String);

impl Writable for StringWriter<'_> {
    fn write_str(&mut self, str: &str) -> Result<usize, SerError> {
        self.0.push_str(str);
        Ok(str.len())
    }
}

use alloc::string::String;
use core::{
    borrow::Borrow,
    ops::{Deref, DerefMut},
};

/// A fixed-size string type.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FixedStr<const N: usize>([u8; N]);

impl<const N: usize> FixedStr<N> {
    /// Try to create a new [`FixedStr`] from a string slice.
    ///
    /// Returns `None` if the string slice is not of length `N`.
    #[inline]
    #[must_use]
    pub const fn try_from_str(s: &str) -> Option<Self> {
        let bytes = s.as_bytes();
        if bytes.len() == N {
            let mut buf = [0u8; N];
            buf.copy_from_slice(bytes);
            // SAFETY: The buffer is guaranteed to be valid UTF-8
            Some(unsafe { Self::new_unchecked(buf) })
        } else {
            None
        }
    }

    /// Get the length of the string in bytes.
    #[inline]
    #[must_use]
    #[expect(clippy::unused_self, reason = "Parity")]
    pub const fn len(&self) -> usize { N }

    /// Get a reference to the underlying byte slice.
    #[inline]
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] { &self.0 }

    /// Get a reference to the stored string slice.
    #[inline]
    #[must_use]
    pub const fn as_str(&self) -> &str {
        // SAFETY: The buffer is guaranteed to be valid UTF-8
        unsafe { core::str::from_utf8_unchecked(&self.0) }
    }

    /// Get a mutable reference to the stored string slice.
    #[inline]
    #[must_use]
    pub fn as_mut_str(&mut self) -> &mut str {
        // SAFETY: The buffer is guaranteed to be valid UTF-8
        unsafe { core::str::from_utf8_unchecked_mut(&mut self.0) }
    }

    /// Create a new [`FixedStr`] from a byte array.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the byte array is valid UTF-8.
    #[inline]
    #[must_use]
    pub const unsafe fn new_unchecked(buf: [u8; N]) -> Self { Self(buf) }
}

// -------------------------------------------------------------------------------------------------

impl<const N: usize> AsRef<str> for FixedStr<N> {
    #[inline]
    fn as_ref(&self) -> &str { self.as_str() }
}
impl<const N: usize> AsRef<[u8]> for FixedStr<N> {
    #[inline]
    fn as_ref(&self) -> &[u8] { &self.0 }
}

impl<const N: usize> Borrow<str> for FixedStr<N> {
    #[inline]
    fn borrow(&self) -> &str { self.as_str() }
}

impl<const N: usize> Deref for FixedStr<N> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target { self.as_str() }
}
impl<const N: usize> DerefMut for FixedStr<N> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target { self.as_mut_str() }
}

impl<const N: usize> PartialEq<str> for FixedStr<N> {
    #[inline]
    fn eq(&self, other: &str) -> bool { self.as_str() == other }
}
impl<const N: usize> PartialEq<&str> for FixedStr<N> {
    #[inline]
    fn eq(&self, other: &&str) -> bool { self.as_str() == *other }
}
impl<const N: usize> PartialEq<String> for FixedStr<N> {
    #[inline]
    fn eq(&self, other: &String) -> bool { self.as_str() == other.as_str() }
}
impl<const N: usize> PartialEq<&String> for FixedStr<N> {
    #[inline]
    fn eq(&self, other: &&String) -> bool { self.as_str() == other.as_str() }
}

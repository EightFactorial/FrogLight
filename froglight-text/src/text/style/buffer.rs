/// A fixed-size string type.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FixedStr<const N: usize>([u8; N]);

impl<const N: usize> FixedStr<N> {
    /// Create a new [`FixedStr`] from a byte array.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the byte array is valid UTF-8.
    #[inline]
    #[must_use]
    pub const unsafe fn new_unchecked(buf: [u8; N]) -> Self { Self(buf) }

    /// Get a reference to the stored string slice.
    #[inline]
    #[must_use]
    pub const fn as_str(&self) -> &str {
        // SAFETY: The buffer is guaranteed to be valid UTF-8
        unsafe { core::str::from_utf8_unchecked(&self.0) }
    }
}

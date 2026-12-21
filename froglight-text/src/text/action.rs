#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextAction<'a> {
    phantom: core::marker::PhantomData<&'a ()>,
}

impl Default for TextAction<'_> {
    fn default() -> Self { Self::EMPTY }
}

impl TextAction<'_> {
    /// An empty [`TextAction`].
    pub const EMPTY: Self = Self::new();

    /// Creates a new [`TextAction`].
    #[inline]
    #[must_use]
    pub const fn new() -> Self { Self { phantom: core::marker::PhantomData } }
}

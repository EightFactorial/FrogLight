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

    /// Take ownership of the data in this [`TextAction`],
    /// returning a new [`TextAction`] with `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> TextAction<'static> { TextAction::new() }
}

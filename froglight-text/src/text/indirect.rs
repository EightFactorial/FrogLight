use alloc::boxed::Box;
use core::fmt;

use crate::prelude::*;

/// A wrapper around [`Text`] that prevents infinite recursion.
#[derive(Clone)]
pub enum IndirectText<'a> {
    Static(&'static Text<'static>),
    Boxed(Box<Text<'a>>),
}

impl<'a> IndirectText<'a> {
    /// Create a new [`IndirectText`] at compile time from a static reference.
    #[inline]
    #[must_use]
    pub const fn new_static(text: &'static Text<'static>) -> Self { Self::Static(text) }

    /// Create a new [`IndirectText`] at runtime with [`Box`].
    #[inline]
    #[must_use]
    pub fn new(text: Text<'a>) -> Self { Self::Boxed(Box::new(text)) }

    /// Call the closure with a reference to the inner [`Text`].
    #[inline]
    pub fn as_ref_for<F: FnOnce(&Text<'_>) -> R, R>(&self, f: F) -> R {
        match self {
            Self::Static(text) => f(text),
            Self::Boxed(boxed) => f(boxed),
        }
    }

    // ---

    /// Take ownership of the data in this [`IndirectText`],
    /// returning a new [`IndirectText`] with `'static` lifetime.
    #[must_use]
    pub fn into_owned<'b>(self) -> IndirectText<'b> {
        match self {
            Self::Static(text) => IndirectText::Static(text),
            Self::Boxed(boxed) => IndirectText::Boxed(Box::new(boxed.into_owned())),
        }
    }

    /// Reborrow this [`IndirectText`] with a shorter lifetime.
    #[must_use]
    pub fn reborrow<'b>(&'b self) -> IndirectText<'b>
    where
        'a: 'b,
    {
        match self {
            Self::Static(text) => IndirectText::Static(text),
            Self::Boxed(boxed) => IndirectText::Boxed(Box::new(boxed.reborrow())),
        }
    }

    /// Reborrow this [`IndirectText`] with a shorter lifetime.
    #[must_use]
    pub fn reborrow_text<'b>(&'b self) -> Text<'b>
    where
        'a: 'b,
    {
        match self {
            Self::Static(text) => text.reborrow(),
            Self::Boxed(boxed) => boxed.reborrow(),
        }
    }

    /// Shorten the lifetime of this [`IndirectText`].
    #[must_use]
    pub fn into_borrowed<'b>(self) -> IndirectText<'b>
    where
        'a: 'b,
    {
        match self {
            Self::Static(text) => IndirectText::Static(text),
            Self::Boxed(boxed) => IndirectText::Boxed(Box::map(boxed, Text::into_borrowed)),
        }
    }
}

// -------------------------------------------------------------------------------------------------

impl fmt::Debug for IndirectText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_ref_for(|text| fmt::Debug::fmt(text, f))
    }
}

impl Eq for IndirectText<'_> {}
impl PartialEq<IndirectText<'_>> for IndirectText<'_> {
    fn eq(&self, other: &IndirectText<'_>) -> bool {
        match (self, other) {
            (Self::Static(a), IndirectText::Static(b)) => a == b,
            (Self::Boxed(a), IndirectText::Boxed(b)) => Box::as_ref(a) == Box::as_ref(b),
            (Self::Boxed(a), IndirectText::Static(b)) => Box::as_ref(a) == *b,
            (Self::Static(a), IndirectText::Boxed(b)) => Box::as_ref(b) == *a,
        }
    }
}

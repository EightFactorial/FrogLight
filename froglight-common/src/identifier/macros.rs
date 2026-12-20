//! TODO

/// A `const` macro for creating [`Identifier`]s from string literals.
///
/// Just a simple wrapper around [`Identifier::new_static`].
///
/// # Panics
///
/// Panics if the string literal is not a valid [`Identifier`].
///
/// # Examples
///
/// ```rust
/// use froglight_common::prelude::*;
///
/// const DIRT: Identifier<'static> = ident!("froglight:blocks/dirt");
/// static STONE: Identifier<'static> = ident!("froglight:stone");
/// ```
///
/// [`Identifier`]: crate::identifier::Identifier
#[macro_export]
macro_rules! ident {
    ($str:literal) => {
        $crate::identifier::Identifier::new_static($str)
    };
}

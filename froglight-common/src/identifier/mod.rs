//! The [`Identifier`] string-type.
//!
//! Compatible with and without [`alloc`].

#[cfg(feature = "alloc")]
use alloc::{boxed::Box, string::String};
use core::{borrow, cmp, convert, fmt, ops, str};

#[cfg(all(feature = "bevy", feature = "serde"))]
use bevy_reflect::{ReflectDeserialize, ReflectSerialize};
#[cfg(feature = "alloc")]
use hipstr::HipStr;

mod error;
pub use error::IdentifierError;

mod macros;

/// An identifier consisting of a namespace and a path, separated by a colon.
#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "bevy", derive(bevy_reflect::Reflect), reflect(opaque))]
#[cfg_attr(feature = "bevy", reflect(Debug, Clone, PartialEq, PartialOrd, Hash))]
#[cfg_attr(all(feature = "bevy", feature = "serde"), reflect(Serialize, Deserialize))]
pub struct Identifier<'a>(
    #[cfg(feature = "alloc")] HipStr<'a>,
    #[cfg(not(feature = "alloc"))] &'a str,
);

impl Identifier<'static> {
    /// Creates a new [`Identifier`] from the given [`str`].
    ///
    /// # Panics
    ///
    /// Panics if the string is not a valid [`Identifier`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_common::identifier::Identifier;
    ///
    /// let valid = Identifier::new_static("froglight:example");
    /// assert_eq!(valid.as_str(), "froglight:example");
    ///
    /// // PANICS!
    /// // let invalid = Identifier::new_static("example");
    /// ```
    #[must_use]
    pub const fn new_static(s: &'static str) -> Self {
        match Self::validate(s) {
            #[cfg(feature = "alloc")]
            Ok(()) => Self(HipStr::from_static(s)),
            #[cfg(not(feature = "alloc"))]
            Ok(()) => Self(s),
            Err(err) => panic!("{}", err.describe()),
        }
    }

    /// A `const`-friendly equality check for [`Identifier`]s.
    ///
    /// Likely *much* slower than [`PartialEq`] and should only be used in
    /// `const` contexts.
    #[must_use]
    pub const fn const_eq(&self, other: &Self) -> bool {
        if self.as_bytes().len() != other.as_bytes().len() {
            return false;
        }

        let mut index = 0usize;
        while index < self.as_bytes().len() {
            if self.as_bytes()[index] != other.as_bytes()[index] {
                return false;
            }
            index += 1;
        }

        true
    }
}

impl<'a> Identifier<'a> {
    /// Creates a borrowed [`Identifier`] from the given [`str`].
    ///
    /// # Errors
    ///
    /// Returns an error if the string is not a valid [`Identifier`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_common::identifier::Identifier;
    ///
    /// let valid = Identifier::new_borrowed("froglight:example").unwrap();
    /// assert_eq!(valid.as_str(), "froglight:example");
    ///
    /// let missing = Identifier::new_borrowed("example");
    /// assert!(missing.is_err());
    /// ```
    pub fn new_borrowed<T: AsRef<str> + ?Sized>(s: &'a T) -> Result<Self, IdentifierError> {
        let str = s.as_ref();
        match Self::validate(str) {
            #[cfg(feature = "alloc")]
            Ok(()) => Ok(Self(HipStr::borrowed(str))),
            #[cfg(not(feature = "alloc"))]
            Ok(()) => Ok(Self(str)),
            Err(err) => Err(err),
        }
    }

    /// Creates an owned [`Identifier`] from the given [`str`].
    ///
    /// # Errors
    ///
    /// Returns an error if the string is not a valid [`Identifier`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use froglight_common::identifier::Identifier;
    ///
    /// let valid = Identifier::new_owned("froglight:example").unwrap();
    /// assert_eq!(valid.as_str(), "froglight:example");
    ///
    /// let missing = Identifier::new_owned("example");
    /// assert!(missing.is_err());
    /// ```
    #[cfg(feature = "alloc")]
    pub fn new_owned<T: Into<HipStr<'a>> + AsRef<str>>(s: T) -> Result<Self, (T, IdentifierError)> {
        let str = s.as_ref();
        match Self::validate(str) {
            Ok(()) => Ok(Self(s.into())),
            Err(err) => Err((s, err)),
        }
    }

    /// Creates a new, owned [`Identifier`] that reborrows from itself.
    #[must_use]
    pub const fn reborrow(&self) -> Identifier<'_> {
        cfg_select! {
            feature = "alloc" => Identifier(HipStr::borrowed(self.as_str())),
            _ => Identifier(self.as_str()),
        }
    }

    /// Get the namespace component of the [`Identifier`].
    #[inline]
    #[must_use]
    pub const fn namespace(&self) -> &str { self.as_components().0 }

    /// Get the path component of the [`Identifier`].
    #[inline]
    #[must_use]
    pub const fn path(&self) -> &str { self.as_components().1 }

    /// Get the namespace and path components of the [`Identifier`].
    #[must_use]
    pub const fn as_components(&self) -> (&str, &str) {
        let bytes = self.as_bytes();

        let mut index = 0usize;
        while index < bytes.len() {
            if bytes[index] == b':' {
                return self.as_str().split_at(index);
            }
            index += 1;
        }

        // SAFETY: All valid identifiers contain a `:` separator
        unsafe { core::hint::unreachable_unchecked() }
    }

    /// Get the string representation of the [`Identifier`].
    #[inline]
    #[must_use]
    pub const fn as_str(&self) -> &str {
        cfg_select! {
            feature = "alloc" => self.0.as_str(),
            _ => self.0,
        }
    }

    /// Get the byte representation of the [`Identifier`].
    #[inline]
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] { self.as_str().as_bytes() }

    /// Convert the [`Identifier`] into a shared, owned [`Identifier`].
    ///
    /// If the data is borrowed, it will be cloned into an [`Arc`].
    #[inline]
    #[must_use]
    #[cfg(feature = "alloc")]
    pub fn into_owned(self) -> Identifier<'static> { Identifier(self.0.into_owned()) }

    /// Convert the [`Identifier`] into a [`String`].
    ///
    /// If the data is uniquely owned,
    /// it will be converted into a [`String`] without copying.
    #[inline]
    #[must_use]
    #[cfg(feature = "alloc")]
    pub fn into_string(self) -> String { self.0.into_string() }

    /// Convert the [`Identifier`] into a boxed [`str`].
    ///
    /// If the data is uniquely owned,
    /// it will be converted into a boxed [`str`] without copying.
    #[inline]
    #[must_use]
    #[cfg(feature = "alloc")]
    pub fn into_boxed_string(self) -> Box<str> { self.0.into_boxed_str() }

    /// Validates the given string as an [`Identifier`].
    ///
    /// # Errors
    ///
    /// Returns an error if the string is not a valid [`Identifier`].
    #[inline]
    pub const fn validate(s: &str) -> Result<(), IdentifierError> { validate(s) }

    /// Creates a new [`Identifier`] from the given [`str`].
    ///
    /// # Safety
    ///
    /// The caller must ensure that the string is a valid [`Identifier`].
    #[inline]
    #[must_use]
    pub const unsafe fn new_unchecked(s: &'a str) -> Self {
        cfg_select! {
            feature = "alloc" => Self(HipStr::borrowed(s)),
            _ => Self(s),
        }
    }

    /// Creates a new [`Identifier`] from the given [`String`].
    ///
    /// # Safety
    ///
    /// The caller must ensure that the string is a valid [`Identifier`].
    #[inline]
    #[must_use]
    #[cfg(feature = "alloc")]
    pub unsafe fn new_string_unchecked(s: String) -> Self { Self(HipStr::from(s)) }

    /// Creates a new [`Identifier`] from the given [`HipStr`].
    ///
    /// # Safety
    ///
    /// The caller must ensure that the string is a valid [`Identifier`].
    #[inline]
    #[must_use]
    #[cfg(feature = "alloc")]
    pub const unsafe fn new_hip_unchecked(s: HipStr<'a>) -> Self { Self(s) }
}

// -------------------------------------------------------------------------------------------------

/// Returns `Ok` if the string is a valid identifier.
///
/// TODO: Return `RequiresNamespace` if string contains a "/" but no ":".
const fn validate(str: &str) -> Result<(), IdentifierError> {
    static VALID_NAMESPACE: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz_-.";
    static VALID_PATH: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz_-./";

    /// Returns `true` if the slice contains the given byte.
    const fn slice_contains(slice: &[u8], byte: u8) -> bool {
        let mut i = 0;
        while i < slice.len() {
            if slice[i] == byte {
                return true;
            }
            i += 1;
        }
        false
    }

    let mut namespace = true;
    let mut current = 0usize;
    let bytes = str.as_bytes();

    while current < bytes.len() {
        // Get the current character
        let char = bytes[current];
        current += 1;

        if char == b':' {
            // Check for the namespace separator
            if namespace {
                // Switch to path validation
                namespace = false;
            } else {
                // Duplicate separators, invalid identifier
                return Err(IdentifierError::Invalid);
            }
        } else if namespace {
            // Validate namespace characters
            if !slice_contains(VALID_NAMESPACE, char) {
                return Err(IdentifierError::Invalid);
            }
        } else {
            // Validate path characters
            if !slice_contains(VALID_PATH, char) {
                return Err(IdentifierError::Invalid);
            }
        }
    }

    if namespace {
        // If we never switched to the path, there is no namespace separator
        Err(IdentifierError::RequiresNamespace)
    } else {
        // Otherwise, the identifier is valid
        Ok(())
    }
}

// -------------------------------------------------------------------------------------------------

macro_rules! implement {
    (
        @parse
        $( #[$trait_attr:meta] )*
        $trait:path: {
            $(
                #type $assoc_ty:ident = $assoc_ty_val:ty;
            )*

            $(
                $( #[$fn_attr:meta] )*
                $vis:vis fn $fn_name:ident

                $(< $( $lt:tt $( : $clt:tt $(+ $dlt:tt )* )? ),+ >)?

                (&self $(, $fn_arg:ident : $fn_arg_ty:ty )* )

                -> $fn_return:ty;
            )*
        }
    ) => {
        $( #[$trait_attr] )*
        impl $trait for Identifier<'_> {
            $(
                type $assoc_ty = $assoc_ty_val;
            )*

            $(
                $( #[$fn_attr] )*
                $vis fn $fn_name

                $(< $( $lt $( : $clt $(+ $dlt )* )? ),+ >)?

                (&self $(, $fn_arg : $fn_arg_ty )* )

                -> $fn_return {
                    self.0.$fn_name

                    $( $(::< $( $lt $( : $clt $(+ $dlt )* )? ),+ >)? )?

                    ( $( $fn_arg )* )
                }
            )*
        }
    };

    (
        $(
            $( #[$trait_attr:meta] )*
            $trait:path: { $($tt:tt)* }
        )*
    ) => {
        $(
            implement!(@parse $( #[$trait_attr] )* $trait: { $($tt)* });
        )*
    };
}

implement! {
    fmt::Display: {
        #[inline]
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
    }

    fmt::Debug: {
        #[inline]
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
    }

    convert::AsRef<str>: {
        #[inline]
        fn as_ref(&self) -> &str;
    }
    borrow::Borrow<str>: {
        #[inline]
        fn borrow(&self) -> &str;
    }
    ops::Deref: {
        #type Target = str;

        #[inline]
        fn deref(&self) -> &str;
    }

    cmp::PartialEq<str>: {
        #[inline]
        fn eq(&self, other: &str) -> bool;
    }
    #[cfg(feature = "alloc")]
    cmp::PartialEq<String>: {
        #[inline]
        fn eq(&self, other: &String) -> bool;
    }
    #[cfg(feature = "alloc")]
    cmp::PartialEq<HipStr<'_>>: {
        #[inline]
        fn eq(&self, other: &HipStr<'_>) -> bool;
    }

    cmp::PartialOrd<str>: {
        #[inline]
        fn partial_cmp(&self, other: &str) -> Option<cmp::Ordering>;
    }
    #[cfg(feature = "alloc")]
    cmp::PartialOrd<String>: {
        #[inline]
        fn partial_cmp(&self, other: &String) -> Option<cmp::Ordering>;
    }
    #[cfg(feature = "alloc")]
    cmp::PartialOrd<HipStr<'_>>: {
        #[inline]
        fn partial_cmp(&self, other: &HipStr<'_>) -> Option<cmp::Ordering>;
    }
}

#[cfg(feature = "alloc")]
impl str::FromStr for Identifier<'static> {
    type Err = IdentifierError;

    // Validate, then take ownership
    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Identifier::new_borrowed(s).map(Identifier::into_owned)
    }
}

impl<'a> convert::TryFrom<&'a str> for Identifier<'a> {
    type Error = IdentifierError;

    #[inline]
    fn try_from(value: &'a str) -> Result<Self, Self::Error> { Identifier::new_borrowed(value) }
}

#[cfg(feature = "alloc")]
impl<'a> convert::TryFrom<&'a String> for Identifier<'a> {
    type Error = IdentifierError;

    #[inline]
    fn try_from(value: &'a String) -> Result<Self, Self::Error> { Identifier::new_borrowed(value) }
}
#[cfg(feature = "alloc")]
impl convert::TryFrom<String> for Identifier<'static> {
    type Error = IdentifierError;

    #[inline]
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Identifier::new_owned(value).map_err(|(_, err)| err)
    }
}
#[cfg(feature = "alloc")]
impl<'a> convert::TryFrom<HipStr<'a>> for Identifier<'a> {
    type Error = IdentifierError;

    fn try_from(value: HipStr<'a>) -> Result<Self, Self::Error> {
        match Identifier::validate(value.as_str()) {
            Ok(()) => Ok(Identifier(value)),
            Err(err) => Err(err),
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl serde_core::Serialize for Identifier<'_> {
    #[inline]
    fn serialize<S: serde_core::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        serde_core::Serialize::serialize(self.as_str(), ser)
    }
}

#[cfg(feature = "serde")]
#[cfg(feature = "alloc")]
impl<'de> serde_core::Deserialize<'de> for Identifier<'_> {
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let s: &'de str = serde_core::Deserialize::deserialize(de)?;
        match Identifier::new_borrowed(s) {
            Ok(s) => Ok(s.into_owned()),
            Err(err) => Err(serde_core::de::Error::custom(err)),
        }
    }
}

#[cfg(feature = "serde")]
#[cfg(not(feature = "alloc"))]
impl<'de> serde_core::Deserialize<'de> for Identifier<'de> {
    fn deserialize<D: serde_core::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let s: &'de str = serde_core::Deserialize::deserialize(de)?;
        Identifier::new_borrowed(s).map_err(serde_core::de::Error::custom)
    }
}

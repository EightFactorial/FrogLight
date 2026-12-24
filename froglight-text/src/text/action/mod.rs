use hipstr::SmallStr;
#[cfg(feature = "serde")]
use serde_core::{Serialize, Serializer, ser::SerializeStruct};

#[cfg(feature = "serde")]
mod builder;
#[cfg(feature = "serde")]
pub(crate) use builder::ActionBuilder;

mod click;
pub use click::*;

mod hover;
pub use hover::*;

#[derive(Debug, Default, Clone)]
pub struct TextAction<'a> {
    insert: Option<SmallStr<'a>>,
    click: Option<ClickAction<'a>>,
    hover: Option<HoverAction<'a>>,
}

impl<'a> TextAction<'a> {
    /// An empty [`TextAction`] no actions set.
    pub const EMPTY: Self = Self { insert: None, click: None, hover: None };

    /// Create a new [`TextAction`] with no actions set.
    #[inline]
    #[must_use]
    pub const fn empty() -> Self { Self::EMPTY }

    /// Creates a new [`TextAction`] with no actions set.
    #[inline]
    #[must_use]
    pub const fn new(
        insertion: Option<SmallStr<'a>>,
        click_action: Option<ClickAction<'a>>,
        hover_action: Option<HoverAction<'a>>,
    ) -> Self {
        Self { insert: insertion, click: click_action, hover: hover_action }
    }

    // ---

    /// Take ownership of the data in this [`TextAction`],
    /// returning a new [`TextAction`] with `'static` lifetime.
    #[must_use]
    pub fn into_owned<'b>(self) -> TextAction<'b> {
        TextAction {
            insert: self.insert.map(SmallStr::into_owned),
            click: self.click.map(ClickAction::into_owned),
            hover: self.hover.map(HoverAction::into_owned),
        }
    }

    /// Reborrow this [`TextAction`] with a shorter lifetime.
    #[must_use]
    pub fn reborrow<'b>(&'b self) -> TextAction<'b>
    where
        'a: 'b,
    {
        TextAction {
            insert: self.insert.as_ref().map(|s| SmallStr::borrowed(s)),
            click: self.click.as_ref().map(ClickAction::reborrow),
            hover: self.hover.as_ref().map(HoverAction::reborrow),
        }
    }

    /// Shorten the lifetime of this [`TextAction`].
    #[must_use]
    pub fn into_borrowed<'b>(self) -> TextAction<'b>
    where
        'a: 'b,
    {
        TextAction {
            insert: self.insert,
            click: self.click,
            hover: self.hover.map(HoverAction::into_borrowed),
        }
    }
}

impl Eq for TextAction<'_> {}
impl PartialEq<TextAction<'_>> for TextAction<'_> {
    fn eq(&self, other: &TextAction<'_>) -> bool {
        self.insert == other.insert
            && self.click == other.click
            && match (&self.hover, &other.hover) {
                (Some(a), Some(b)) => a == b,
                (None, None) => true,
                _ => false,
            }
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl TextAction<'_> {
    /// Serialize the fields of this [`TextAction`] into the given
    /// [`SerializeStruct`].
    ///
    /// # Errors
    ///
    /// Returns an error if field serialization fails.
    pub(crate) fn serialize_inline<S: Serializer>(
        &self,
        ser: &mut S::SerializeStruct,
    ) -> Result<(), S::Error> {
        if let Some(insert) = &self.insert {
            ser.serialize_field("insertion", insert)?;
        }

        if let Some(click) = &self.click {
            ser.serialize_field("click_event", click)?;
        }

        if let Some(hover) = &self.hover {
            ser.serialize_field("hover_event", hover)?;
        }

        Ok(())
    }

    /// Count the number of fields that will be serialized.
    #[must_use]
    pub(crate) const fn serialize_fields(&self) -> usize {
        self.insert.is_some() as usize
            + self.click.is_some() as usize
            + self.hover.is_some() as usize
    }
}

#[cfg(feature = "serde")]
impl Serialize for TextAction<'_> {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        let mut ser = ser.serialize_struct("TextAction", self.serialize_fields())?;
        self.serialize_inline::<S>(&mut ser)?;
        ser.end()
    }
}

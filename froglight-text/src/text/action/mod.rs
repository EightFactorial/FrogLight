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

#[derive(Debug, Default, Clone, PartialEq, Eq)]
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
    pub const fn new() -> Self { Self::EMPTY }

    /// Creates a new [`TextAction`] with no actions set.
    #[inline]
    #[must_use]
    pub const fn new_from_parts(
        insertion: Option<SmallStr<'a>>,
        click_action: Option<ClickAction<'a>>,
        hover_action: Option<HoverAction<'a>>,
    ) -> Self {
        Self { insert: insertion, click: click_action, hover: hover_action }
    }

    /// Take ownership of the data in this [`TextAction`],
    /// returning a new [`TextAction`] with `'static` lifetime.
    #[must_use]
    pub fn into_owned<'b>(self) -> TextAction<'b> { TextAction::EMPTY }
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

        if let Some(_click) = &self.click {
            // ser.serialize_field("click_event", click)?;
            ser.serialize_field("click_event", "TODO")?;
        }

        if let Some(_hover) = &self.hover {
            // ser.serialize_field("hover_event", hover)?;
            ser.serialize_field("hover_event", "TODO")?;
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

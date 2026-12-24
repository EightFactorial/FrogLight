#[cfg(feature = "serde")]
use alloc::borrow::Cow;

#[cfg(feature = "serde")]
use froglight_platform::types::IndexMap;
use hipstr::SmallStr;
#[cfg(feature = "serde")]
use serde_core::{
    Deserialize, Serialize, Serializer,
    de::{Error, IntoDeserializer, MapAccess},
    ser::SerializeStruct,
};

#[cfg(feature = "serde")]
use super::builder::ActionTreeValue;
use crate::{prelude::*, text::indirect::IndirectText};

#[derive(Debug, Clone)]
pub enum HoverAction<'a> {
    ShowText(IndirectText<'a>),
    ShowItem(SmallStr<'a>),
    ShowEntity(SmallStr<'a>),
}

impl HoverAction<'static> {
    /// Create a new [`HoverAction`] that shows the given [`Text`] when hovered
    /// over.
    #[inline]
    #[must_use]
    pub const fn show_text_static(text: &'static Text<'static>) -> Self {
        Self::ShowText(IndirectText::new_static(text))
    }
}

impl<'a> HoverAction<'a> {
    /// Create a new [`HoverAction`] that shows the given [`Text`] when hovered
    /// over.
    #[must_use]
    pub fn show_text(text: Text<'a>) -> Self { Self::ShowText(IndirectText::new(text)) }

    // ---

    /// Take ownership of the data in this [`HoverAction`],
    /// returning a new [`HoverAction`] with `'static` lifetime.
    #[must_use]
    pub fn into_owned<'b>(self) -> HoverAction<'b> {
        match self {
            Self::ShowText(text) => HoverAction::ShowText(text.into_owned()),
            Self::ShowItem(item) => HoverAction::ShowItem(item.into_owned()),
            Self::ShowEntity(entity) => HoverAction::ShowEntity(entity.into_owned()),
        }
    }

    /// Reborrow this [`HoverAction`] with a shorter lifetime.
    #[must_use]
    pub fn reborrow<'b>(&'b self) -> HoverAction<'b>
    where
        'a: 'b,
    {
        match self {
            Self::ShowText(text) => HoverAction::ShowText(text.reborrow()),
            Self::ShowItem(item) => HoverAction::ShowItem(SmallStr::borrowed(item)),
            Self::ShowEntity(entity) => HoverAction::ShowEntity(SmallStr::borrowed(entity)),
        }
    }

    /// Shorten the lifetime of this [`HoverAction`].
    #[must_use]
    pub fn into_borrowed<'b>(self) -> HoverAction<'b>
    where
        'a: 'b,
    {
        match self {
            Self::ShowText(text) => HoverAction::ShowText(text.into_borrowed()),
            Self::ShowItem(item) => HoverAction::ShowItem(item),
            Self::ShowEntity(entity) => HoverAction::ShowEntity(entity),
        }
    }
}

impl Eq for HoverAction<'_> {}
impl PartialEq<HoverAction<'_>> for HoverAction<'_> {
    #[expect(clippy::match_same_arms, reason = "WIP")]
    fn eq(&self, other: &HoverAction<'_>) -> bool {
        match (self, other) {
            (Self::ShowText(a), HoverAction::ShowText(b)) => a == b,
            (Self::ShowItem(a), HoverAction::ShowItem(b)) => a == b,
            (Self::ShowEntity(a), HoverAction::ShowEntity(b)) => a == b,
            _ => false,
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl Serialize for HoverAction<'_> {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ShowText(text) => {
                let mut ser = ser.serialize_struct("HoverAction", 2)?;
                ser.serialize_field("action", "show_text")?;
                text.as_ref_for(|text| ser.serialize_field("value", text))?;
                ser.end()
            }
            Self::ShowItem(_) => {
                let mut ser = ser.serialize_struct("HoverAction", 1)?;
                ser.serialize_field("action", "show_item")?;
                ser.end()
            }
            Self::ShowEntity(_) => {
                let mut ser = ser.serialize_struct("HoverAction", 1)?;
                ser.serialize_field("action", "show_entity")?;
                ser.end()
            }
        }
    }
}

#[cfg(feature = "serde")]
impl<'a> HoverAction<'a> {
    pub(super) fn deserialize_from_tree<A: MapAccess<'a>>(
        mut tree: IndexMap<Cow<'a, str>, ActionTreeValue<'a>>,
    ) -> Result<Self, A::Error> {
        let tag = tree.swap_remove("action").ok_or_else(|| A::Error::missing_field("action"))?;
        let ActionTreeValue::String(tag) = tag else {
            return Err(A::Error::custom("`action` field must be a string"));
        };

        match tag.as_ref() {
            "show_text" => {
                let value =
                    tree.swap_remove("value").ok_or_else(|| A::Error::missing_field("value"))?;
                let text = Text::deserialize(value.into_deserializer())?;

                Ok(HoverAction::ShowText(IndirectText::new(text)))
            }

            "show_item" => todo!(),
            "show_entity" => todo!(),

            unk => Err(A::Error::unknown_variant(unk, &["show_text", "show_item", "show_entity"])),
        }
    }
}

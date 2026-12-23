use alloc::{boxed::Box, string::String, vec::Vec};
use core::marker::PhantomData;

use froglight_platform::types::IndexMap;
use hipstr::SmallStr;
use serde_core::{
    Deserialize, Deserializer,
    de::{Error, MapAccess, SeqAccess, Visitor},
};

use crate::text::{
    Text, TextAction, TextContent,
    action::{ClickAction, HoverAction},
};

/// A builder for [`TextAction`] instances during deserialization.
pub(crate) struct ActionBuilder<'a> {
    insert: Option<SmallStr<'a>>,
    click: Option<ActionTreeValue<'a>>,
    hover: Option<ActionTreeValue<'a>>,
}

impl<'a> ActionBuilder<'a> {
    /// Create a new [`ContentBuilder`].
    #[must_use]
    pub(crate) const fn new() -> Self { Self { insert: None, click: None, hover: None } }

    /// Handle a field in the deserialization process.
    ///
    /// Returns `Some` if the field was handled,
    /// or `None` if the field was not recognized.
    ///
    /// # Errors
    ///
    /// Returns an error if the field is a duplicate or deserialization fails.
    pub(crate) fn deserialize_field<A: MapAccess<'a>>(
        &mut self,
        field: &'a str,
        map: &mut A,
    ) -> Result<Option<()>, A::Error> {
        match field {
            "insert" => {
                if self.insert.is_some() {
                    Err(Error::duplicate_field("insert"))
                } else {
                    self.insert = Some(map.next_value()?);
                    Ok(Some(()))
                }
            }
            "click_event" => {
                if self.click.is_some() {
                    Err(Error::duplicate_field("click_event"))
                } else {
                    self.click = Some(map.next_value()?);
                    Ok(Some(()))
                }
            }
            "hover_event" => {
                if self.hover.is_some() {
                    Err(Error::duplicate_field("hover_event"))
                } else {
                    self.hover = Some(map.next_value()?);
                    Ok(Some(()))
                }
            }
            _ => Ok(None),
        }
    }

    /// Finalize the builder and return a [`TextAction`].
    ///
    /// # Errors
    ///
    /// Returns an error if the content type cannot be determined.
    #[expect(clippy::unnecessary_wraps, reason = "WIP")]
    pub(crate) fn end<A: MapAccess<'a>>(self) -> Result<TextAction<'a>, A::Error> {
        #[inline]
        #[must_use]
        const fn bool_str(b: bool) -> Option<SmallStr<'static>> {
            if b { Some(SmallStr::borrowed("TODO")) } else { None }
        }

        Ok(TextAction {
            insert: self.insert,
            click: bool_str(self.click.is_some()).map(ClickAction::OpenUrl),
            hover: bool_str(self.hover.is_some())
                .map(|str| HoverAction::ShowText(Box::new(Text::new(TextContent::new_text(str))))),
        })
    }
}

// -------------------------------------------------------------------------------------------------

#[expect(dead_code, reason = "WIP")]
enum ActionTreeValue<'a> {
    Int(i32),
    String(SmallStr<'a>),
    List(Vec<ActionTreeValue<'a>>),
    Map(IndexMap<SmallStr<'a>, ActionTreeValue<'a>>),
}

impl<'de> Deserialize<'de> for ActionTreeValue<'de> {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct TreeVisitor<'a>(PhantomData<&'a ()>);

        impl<'de> Visitor<'de> for TreeVisitor<'de> {
            type Value = ActionTreeValue<'de>;

            fn expecting(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
                f.write_str("a text tree value")
            }

            fn visit_u8<E: Error>(self, v: u8) -> Result<Self::Value, E> {
                self.visit_i32(i32::from(v))
            }

            fn visit_u16<E: Error>(self, v: u16) -> Result<Self::Value, E> {
                self.visit_i32(i32::from(v))
            }

            fn visit_u32<E: Error>(self, v: u32) -> Result<Self::Value, E> {
                self.visit_i32(i32::try_from(v).map_err(|_| Error::custom("u32 out of range"))?)
            }

            fn visit_u64<E: Error>(self, v: u64) -> Result<Self::Value, E> {
                self.visit_i32(i32::try_from(v).map_err(|_| Error::custom("u64 out of range"))?)
            }

            fn visit_u128<E: Error>(self, v: u128) -> Result<Self::Value, E> {
                self.visit_i32(i32::try_from(v).map_err(|_| Error::custom("u128 out of range"))?)
            }

            fn visit_i8<E: Error>(self, v: i8) -> Result<Self::Value, E> {
                self.visit_i32(i32::from(v))
            }

            fn visit_i16<E: Error>(self, v: i16) -> Result<Self::Value, E> {
                self.visit_i32(i32::from(v))
            }

            fn visit_i32<E: Error>(self, v: i32) -> Result<Self::Value, E> {
                Ok(ActionTreeValue::Int(v))
            }

            fn visit_i64<E: Error>(self, v: i64) -> Result<Self::Value, E> {
                self.visit_i32(i32::try_from(v).map_err(|_| Error::custom("i64 out of range"))?)
            }

            fn visit_i128<E: Error>(self, v: i128) -> Result<Self::Value, E> {
                self.visit_i32(i32::try_from(v).map_err(|_| Error::custom("i128 out of range"))?)
            }

            fn visit_borrowed_str<E: Error>(self, v: &'de str) -> Result<Self::Value, E> {
                Ok(ActionTreeValue::String(SmallStr::borrowed(v)))
            }

            fn visit_str<E: Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(ActionTreeValue::String(SmallStr::borrowed(v).into_owned()))
            }

            fn visit_string<E: Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(ActionTreeValue::String(SmallStr::from(v)))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element::<Self::Value>()? {
                    values.push(value);
                }
                Ok(ActionTreeValue::List(values))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut values = IndexMap::with_hasher(<_>::default());
                while let Some((key, value)) = map.next_entry::<SmallStr<'de>, Self::Value>()? {
                    values.insert(key, value);
                }
                Ok(ActionTreeValue::Map(values))
            }
        }

        de.deserialize_any(TreeVisitor(PhantomData))
    }
}

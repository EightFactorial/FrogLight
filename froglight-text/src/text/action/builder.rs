use alloc::{borrow::Cow, string::String, vec::Vec};
use core::marker::PhantomData;

use froglight_platform::types::IndexMap;
use hipstr::SmallStr;
use serde_core::{
    Deserialize, Deserializer,
    de::{
        Error, IntoDeserializer, MapAccess, SeqAccess, Visitor,
        value::{MapDeserializer, SeqDeserializer},
    },
};

use crate::text::{
    TextAction,
    action::{ClickAction, HoverAction},
};

/// A builder for [`TextAction`] instances during deserialization.
pub(crate) struct ActionBuilder<'a> {
    insert: Option<SmallStr<'a>>,
    click: Option<IndexMap<Cow<'a, str>, ActionTreeValue<'a>>>,
    hover: Option<IndexMap<Cow<'a, str>, ActionTreeValue<'a>>>,
}

impl<'a> ActionBuilder<'a> {
    /// Create a new [`ContentBuilder`].
    #[must_use]
    pub(crate) const fn new() -> Self { Self { insert: None, click: None, hover: None } }

    /// Handle a field in the deserialization process.
    ///
    /// Returns `None` if the field was handled,
    /// or `Some` if the field was not recognized.
    ///
    /// # Errors
    ///
    /// Returns an error if the field is a duplicate or deserialization fails.
    pub(crate) fn deserialize_field<A: MapAccess<'a>>(
        &mut self,
        field: Cow<'a, str>,
        map: &mut A,
    ) -> Result<Option<Cow<'a, str>>, A::Error> {
        match field.as_ref() {
            "insert" => {
                if self.insert.is_some() {
                    Err(Error::duplicate_field("insert"))
                } else {
                    self.insert = Some(map.next_value()?);
                    Ok(None)
                }
            }
            "click_event" => {
                if self.click.is_some() {
                    Err(Error::duplicate_field("click_event"))
                } else {
                    self.click = Some(map.next_value()?);
                    Ok(None)
                }
            }
            "hover_event" => {
                if self.hover.is_some() {
                    Err(Error::duplicate_field("hover_event"))
                } else {
                    self.hover = Some(map.next_value()?);
                    Ok(None)
                }
            }
            _ => Ok(Some(field)),
        }
    }

    /// Finalize the builder and return a [`TextAction`].
    ///
    /// # Errors
    ///
    /// Returns an error if the content type cannot be determined.
    pub(crate) fn end<A: MapAccess<'a>>(self) -> Result<TextAction<'a>, A::Error> {
        Ok(TextAction {
            insert: self.insert,
            click: self.click.map(ClickAction::deserialize_from_tree::<A>).transpose()?,
            hover: self.hover.map(HoverAction::deserialize_from_tree::<A>).transpose()?,
        })
    }
}

// -------------------------------------------------------------------------------------------------

#[derive(Debug)]
pub(super) enum ActionTreeValue<'a> {
    Int(i32),
    String(Cow<'a, str>),
    List(Vec<ActionTreeValue<'a>>),
    Map(IndexMap<Cow<'a, str>, ActionTreeValue<'a>>),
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
                Ok(ActionTreeValue::String(Cow::Borrowed(v)))
            }

            fn visit_str<E: Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(ActionTreeValue::String(Cow::Owned(String::from(v))))
            }

            fn visit_string<E: Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(ActionTreeValue::String(Cow::Owned(v)))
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
                while let Some((key, value)) = map.next_entry::<Cow<'de, str>, Self::Value>()? {
                    values.insert(key, value);
                }
                Ok(ActionTreeValue::Map(values))
            }
        }

        de.deserialize_any(TreeVisitor(PhantomData))
    }
}

// -------------------------------------------------------------------------------------------------

#[repr(transparent)]
pub(crate) struct ActionTreeDeserializer<'de, Err: Error>(ActionTreeValue<'de>, PhantomData<Err>);

impl<'de, Err: Error> IntoDeserializer<'de, Err> for ActionTreeValue<'de> {
    type Deserializer = ActionTreeDeserializer<'de, Err>;

    fn into_deserializer(self) -> <Self as IntoDeserializer<'de, Err>>::Deserializer {
        ActionTreeDeserializer(self, PhantomData)
    }
}

impl<'de, Err: Error> Deserializer<'de> for ActionTreeDeserializer<'de, Err> {
    type Error = Err;

    serde_core::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct tuple_struct seq
        map tuple struct enum identifier ignored_any
    }

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.0 {
            ActionTreeValue::Int(v) => visitor.visit_i32(v),
            ActionTreeValue::String(v) => match v {
                Cow::Borrowed(s) => visitor.visit_borrowed_str(s),
                Cow::Owned(s) => visitor.visit_string(s),
            },
            ActionTreeValue::List(v) => visitor.visit_seq(SeqDeserializer::new(v.into_iter())),
            ActionTreeValue::Map(v) => visitor.visit_map(MapDeserializer::new(v.into_iter())),
        }
    }
}

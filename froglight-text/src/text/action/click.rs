#![allow(clippy::enum_glob_use, reason = "Ignored")]

#[cfg(feature = "serde")]
use alloc::borrow::Cow;

#[cfg(feature = "serde")]
use froglight_platform::types::IndexMap;
use hipstr::SmallStr;
#[cfg(feature = "serde")]
use serde_core::{Serialize, Serializer, de::Error, ser::SerializeStruct};

#[cfg(feature = "serde")]
use super::builder::ActionTreeValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClickAction<'a> {
    OpenUrl(SmallStr<'a>),
    OpenFile(SmallStr<'a>),
    RunCommand(SmallStr<'a>),
    SuggestCommand(SmallStr<'a>),
    ChangePage(i32),
    CopyToClipboard(SmallStr<'a>),
    ShowDialog(SmallStr<'a>),
    Custom(SmallStr<'a>),
}

impl<'a> ClickAction<'a> {
    /// Take ownership of the data in this [`ClickAction`],
    /// returning a new [`ClickAction`] with `'static` lifetime.
    #[must_use]
    pub fn into_owned<'b>(self) -> ClickAction<'b> {
        use ClickAction::*;

        match self {
            OpenUrl(url) => OpenUrl(url.into_owned()),
            OpenFile(path) => OpenFile(path.into_owned()),
            RunCommand(command) => RunCommand(command.into_owned()),
            SuggestCommand(command) => SuggestCommand(command.into_owned()),
            ChangePage(page) => ChangePage(page),
            CopyToClipboard(value) => CopyToClipboard(value.into_owned()),
            ShowDialog(dialog) => ShowDialog(dialog.into_owned()),
            Custom(custom) => Custom(custom.into_owned()),
        }
    }

    /// Reborrow this [`ClickAction`] with a shorter lifetime.
    #[must_use]
    pub fn reborrow<'b>(&'b self) -> ClickAction<'b>
    where
        'a: 'b,
    {
        use ClickAction::*;

        match self {
            OpenUrl(url) => OpenUrl(SmallStr::borrowed(url)),
            OpenFile(path) => OpenFile(SmallStr::borrowed(path)),
            RunCommand(command) => RunCommand(SmallStr::borrowed(command)),
            SuggestCommand(command) => SuggestCommand(SmallStr::borrowed(command)),
            ChangePage(page) => ChangePage(*page),
            CopyToClipboard(value) => CopyToClipboard(SmallStr::borrowed(value)),
            ShowDialog(dialog) => ShowDialog(SmallStr::borrowed(dialog)),
            Custom(custom) => Custom(SmallStr::borrowed(custom)),
        }
    }

    /// Shorten the lifetime of this [`ClickAction`].
    #[must_use]
    pub fn into_borrowed<'b>(self) -> ClickAction<'b>
    where
        'a: 'b,
    {
        use ClickAction::*;

        match self {
            OpenUrl(url) => OpenUrl(url),
            OpenFile(path) => OpenFile(path),
            RunCommand(command) => RunCommand(command),
            SuggestCommand(command) => SuggestCommand(command),
            ChangePage(page) => ChangePage(page),
            CopyToClipboard(value) => CopyToClipboard(value),
            ShowDialog(dialog) => ShowDialog(dialog),
            Custom(custom) => Custom(custom),
        }
    }
}

// -------------------------------------------------------------------------------------------------

#[cfg(feature = "serde")]
impl Serialize for ClickAction<'_> {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        match self {
            ClickAction::OpenUrl(url) => {
                let mut ser = ser.serialize_struct("ClickAction", 2)?;
                ser.serialize_field("action", "open_url")?;
                ser.serialize_field("url", url)?;
                ser.end()
            }
            ClickAction::OpenFile(path) => {
                let mut ser = ser.serialize_struct("ClickAction", 2)?;
                ser.serialize_field("action", "open_file")?;
                ser.serialize_field("path", path)?;
                ser.end()
            }
            ClickAction::RunCommand(command) => {
                let mut ser = ser.serialize_struct("ClickAction", 2)?;
                ser.serialize_field("action", "run_command")?;
                ser.serialize_field("command", command)?;
                ser.end()
            }
            ClickAction::SuggestCommand(command) => {
                let mut ser = ser.serialize_struct("ClickAction", 2)?;
                ser.serialize_field("action", "suggest_command")?;
                ser.serialize_field("command", command)?;
                ser.end()
            }
            ClickAction::ChangePage(page) => {
                let mut ser = ser.serialize_struct("ClickAction", 2)?;
                ser.serialize_field("action", "change_page")?;
                ser.serialize_field("page", page)?;
                ser.end()
            }
            ClickAction::CopyToClipboard(value) => {
                let mut ser = ser.serialize_struct("ClickAction", 2)?;
                ser.serialize_field("action", "copy_to_clipboard")?;
                ser.serialize_field("value", value)?;
                ser.end()
            }
            ClickAction::ShowDialog(_) => todo!(),
            ClickAction::Custom(_) => todo!(),
        }
    }
}

#[cfg(feature = "serde")]
impl<'a> ClickAction<'a> {
    pub(super) fn deserialize_from_tree<Err: Error>(
        mut tree: IndexMap<Cow<'a, str>, ActionTreeValue<'a>>,
    ) -> Result<Self, Err> {
        let tag = tree.swap_remove("action").ok_or_else(|| Err::missing_field("action"))?;
        let ActionTreeValue::String(tag) = tag else {
            return Err(Err::custom("`action` field must be a string"));
        };

        match tag.as_ref() {
            "open_url" => {
                let url = tree.swap_remove("url").ok_or_else(|| Err::missing_field("url"))?;
                let ActionTreeValue::String(url) = url else {
                    return Err(Err::custom("`url` field must be a string"));
                };

                Ok(ClickAction::OpenUrl(SmallStr::from(url)))
            }
            "open_file" => {
                let path = tree.swap_remove("path").ok_or_else(|| Err::missing_field("path"))?;
                let ActionTreeValue::String(path) = path else {
                    return Err(Err::custom("`path` field must be a string"));
                };

                Ok(ClickAction::OpenFile(SmallStr::from(path)))
            }
            "run_command" => {
                let command =
                    tree.swap_remove("command").ok_or_else(|| Err::missing_field("command"))?;
                let ActionTreeValue::String(command) = command else {
                    return Err(Err::custom("`command` field must be a string"));
                };

                Ok(ClickAction::RunCommand(SmallStr::from(command)))
            }
            "suggest_command" => {
                let command =
                    tree.swap_remove("command").ok_or_else(|| Err::missing_field("command"))?;
                let ActionTreeValue::String(command) = command else {
                    return Err(Err::custom("`command` field must be a string"));
                };

                Ok(ClickAction::SuggestCommand(SmallStr::from(command)))
            }
            "change_page" => {
                let page = tree.swap_remove("page").ok_or_else(|| Err::missing_field("page"))?;
                let ActionTreeValue::Int(page) = page else {
                    return Err(Err::custom("`page` field must be an integer"));
                };

                Ok(ClickAction::ChangePage(page))
            }
            "copy_to_clipboard" => {
                let value = tree.swap_remove("value").ok_or_else(|| Err::missing_field("value"))?;
                let ActionTreeValue::String(value) = value else {
                    return Err(Err::custom("`value` field must be a string"));
                };

                Ok(ClickAction::CopyToClipboard(SmallStr::from(value)))
            }

            "show_dialog" => todo!(),
            "custom" => todo!(),

            unk => Err(Err::unknown_variant(
                unk,
                &[
                    "open_url",
                    "open_file",
                    "run_command",
                    "suggest_command",
                    "change_page",
                    "copy_to_clipboard",
                    "show_dialog",
                    "custom",
                ],
            )),
        }
    }
}

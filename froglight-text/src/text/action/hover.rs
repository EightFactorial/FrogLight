use alloc::boxed::Box;

use hipstr::SmallStr;

use crate::text::Text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoverAction<'a> {
    ShowText(Box<Text<'a>>),
    ShowItem(SmallStr<'a>),
    ShowEntity(SmallStr<'a>),
}

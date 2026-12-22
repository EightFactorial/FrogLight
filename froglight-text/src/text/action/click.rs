use hipstr::SmallStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClickAction<'a> {
    OpenUrl(SmallStr<'a>),
    OpenFile(SmallStr<'a>),
    RunCommand(SmallStr<'a>),
    SuggestCommand(SmallStr<'a>),
    ChangePage(SmallStr<'a>),
    CopyToClipboard(SmallStr<'a>),
    ShowDialog(SmallStr<'a>),
    Custom(SmallStr<'a>),
}

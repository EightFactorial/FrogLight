//! TODO

use froglight_text::{
    prelude::*,
    text::{TextContent, style::TextOptions},
};
use serde_json::to_string;

#[test]
fn text() {
    const HELLO_WORLD: TextContent = TextContent::new_text_borrowed("Hello, World!");

    const YELLOW: TextStyle = TextStyle::new().with_color(Some(TextColor::Yellow));
    const BLUE_BOLD: TextStyle = TextStyle::new()
        .with_color(Some(TextColor::Blue))
        .with_options(TextOptions::new().with_bold(true));
    const CUSTOM: TextStyle = TextStyle::new().with_color(Some(TextColor::Other(0x12, 0x34, 0x56)));

    // TODO: Fix text content
    let text = Text::new(HELLO_WORLD);
    assert_eq!(to_string(&text).unwrap(), r#"{"type":"text"}"#);

    // TODO: Fix text content
    let text = Text::new_from(HELLO_WORLD, YELLOW)
        .with_children(vec![Text::new_from(HELLO_WORLD.with_tag(false), BLUE_BOLD)]);
    assert_eq!(
        to_string(&text).unwrap(),
        r#"{"type":"text","color":"yellow","extra":[{"color":"blue","bold":true}]}"#
    );

    // TODO: Fix text content
    let text = Text::new_from(HELLO_WORLD.with_tag(false), CUSTOM)
        .with_children(vec![Text::new(HELLO_WORLD)]);
    assert_eq!(to_string(&text).unwrap(), r##"{"color":"#123456","extra":[{"type":"text"}]}"##);
}

#[test]
fn text_style() {
    let mut style = TextStyle::new();
    assert_eq!(style.serialize_fields(), 0);
    assert_eq!(style.to_string(), "{}");

    style.set_color(Some(TextColor::White));
    assert_eq!(style.serialize_fields(), 1);
    assert_eq!(style.to_string(), "{ color=white }");

    style.set_font("froglight:test");
    assert_eq!(style.serialize_fields(), 2);
    assert_eq!(style.to_string(), "{ color=white, font=froglight:test }");

    style.options_mut().set_bold(true);
    style.options_mut().set_italic(true);
    assert_eq!(style.serialize_fields(), 4);
    assert_eq!(
        style.to_string(),
        "{ color=white, font=froglight:test, options={ bold=true, italic=true } }"
    );

    style.options_mut().set_bold(false);
    style.options_mut().set_italic(false);
    assert_eq!(style.serialize_fields(), 4);
    assert_eq!(
        style.to_string(),
        "{ color=white, font=froglight:test, options={ bold=false, italic=false } }"
    );

    style.options_mut().clear_bold();
    style.options_mut().clear_italic();
    assert_eq!(style.serialize_fields(), 2);
    assert_eq!(style.to_string(), "{ color=white, font=froglight:test }");

    style.clear_font();
    style.set_color(None);
    assert_eq!(style.serialize_fields(), 0);
    assert_eq!(style.to_string(), "{}");
}

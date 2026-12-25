//! TODO

use froglight_text::{
    prelude::*,
    text::{TextAction, action::HoverAction, serde::borrowed, style::TextOptions},
};
use serde_json::{Deserializer, from_str, to_string};

macro_rules! assert {
    ($text:expr, $json:expr) => {{
        std::println!("\n  Text: {}", $text.display_pretty());

        let json = to_string(&$text).unwrap();
        assert_eq!(json, $json, "Serialized JSON does not match expected value");
        std::println!("  JSON: {json}");

        let parsed = from_str::<Text<'_>>($json).unwrap();
        assert_eq!(parsed, $text, "Deserialized text does not match expected value");
        std::println!("Parsed: {}\n", parsed.display_pretty());

        let borrowed = borrowed::deserialize(&mut Deserializer::from_str($json)).unwrap();
        assert_eq!(borrowed, parsed, "Deserialized borrowed text does not match expected value");
    }};
}

#[test]
fn text() {
    const BLUE_BOLD: TextStyle = TextStyle::empty()
        .with_color(Some(TextColor::Blue))
        .with_options(TextOptions::empty().with_bold(true));
    const CUSTOM: TextStyle =
        TextStyle::empty().with_color(Some(TextColor::Other(0xAB, 0xCD, 0xEF)));
    const YELLOW: TextStyle = TextStyle::empty().with_color(Some(TextColor::Yellow));
    const RED: TextStyle = TextStyle::empty().with_color(Some(TextColor::Red));
    const WHITE_BOLD: TextStyle = TextStyle::empty()
        .with_color(Some(TextColor::White))
        .with_options(TextOptions::empty().with_bold(true));

    const HELLO_WORLD: TextContent = TextContent::new_text_borrowed("Hello, World!");
    const HOVER_OVER: TextContent = TextContent::new_text_borrowed("Hover over me!");

    const BORDER: Text = Text::new(TextContent::new_text_borrowed("!!"));
    const MEOW: Text = Text::new(TextContent::new_text_borrowed("MEOW").with_tag(false));

    static HOVER: Text = Text::new_static_from_parts(
        HOVER_OVER.with_tag(false),
        TextStyle::empty(),
        TextAction::new(None, None, Some(HoverAction::show_text_static(&SMILE))),
        &[],
    );
    static SMILE: Text = Text::new(TextContent::new_text_borrowed("😊").with_tag(false));

    assert!(
        Text::new_with(HELLO_WORLD.with_tag(false), YELLOW),
        r#"{"text":"Hello, World!","color":"yellow"}"#
    );
    assert!(
        Text::new_with(HELLO_WORLD.with_tag(false), BLUE_BOLD),
        r#"{"text":"Hello, World!","color":"blue","bold":true}"#
    );
    assert!(
        Text::new_with(HELLO_WORLD, CUSTOM),
        r##"{"type":"text","text":"Hello, World!","color":"#ABCDEF"}"##
    );

    assert!(
        BORDER.with_style(RED).with_content_tag(false).with_children(vec![
            MEOW.with_style(WHITE_BOLD).with_content_tag(false),
            BORDER.with_content_tag(false)
        ]),
        r#"{"text":"!!","color":"red","extra":[{"text":"MEOW","color":"white","bold":true},{"text":"!!"}]}"#
    );

    assert!(
        HOVER,
        r#"{"text":"Hover over me!","hover_event":{"action":"show_text","value":{"text":"😊"}}}"#
    );
}

#[test]
fn text_style() {
    let mut style = TextStyle::empty();
    assert_eq!(style.to_string(), "{}");

    style.set_color(Some(TextColor::White));
    assert_eq!(style.to_string(), "{ color=white }");

    style.set_font("froglight:test");
    assert_eq!(style.to_string(), "{ color=white, font=froglight:test }");

    style.options_mut().set_bold(true);
    style.options_mut().set_italic(true);
    assert_eq!(
        style.to_string(),
        "{ color=white, font=froglight:test, options={ bold=true, italic=true } }"
    );

    style.options_mut().set_bold(false);
    style.options_mut().set_italic(false);
    assert_eq!(
        style.to_string(),
        "{ color=white, font=froglight:test, options={ bold=false, italic=false } }"
    );

    style.options_mut().clear_bold();
    style.options_mut().clear_italic();
    assert_eq!(style.to_string(), "{ color=white, font=froglight:test }");

    style.clear_font();
    style.set_color(None);
    assert_eq!(style.to_string(), "{}");
}

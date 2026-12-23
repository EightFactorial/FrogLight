//! TODO
#![expect(clippy::std_instead_of_alloc, reason = "Testing")]

use std::borrow::Cow;

use froglight_text::{
    prelude::*,
    text::{TextAction, TextContent, style::TextOptions},
};

static COLORS: &[TextColor] = &[
    TextColor::Black,
    TextColor::DarkBlue,
    TextColor::DarkGreen,
    TextColor::DarkAqua,
    TextColor::DarkRed,
    TextColor::DarkPurple,
    TextColor::Gold,
    TextColor::Gray,
    TextColor::DarkGray,
    TextColor::Blue,
    TextColor::Green,
    TextColor::Aqua,
    TextColor::Red,
    TextColor::LightPurple,
    TextColor::Yellow,
    TextColor::White,
];

#[test]
fn colors() {
    static MSG: &str = "Hello";

    for bg in COLORS {
        for fg in COLORS {
            print!("{}", Painted::new_with(MSG, TextColor::create_style(*fg, *bg)));
        }
        println!();
    }
}

#[test]
fn colors_bold() {
    static MSG: &str = "Hello";

    for bg in COLORS {
        for fg in COLORS {
            let style = TextColor::create_style(*fg, *bg);
            print!("{}", Painted::new_with(MSG, style.bold()));
        }
        println!();
    }
}

#[test]
fn text_display() {
    const YELLOW_BOLD: TextStyle = TextStyle::new()
        .with_color(Some(TextColor::Yellow))
        .with_options(TextOptions::new().with_bold(true));
    const BLUE_UNDERLINE: TextStyle = TextStyle::new()
        .with_color(Some(TextColor::Blue))
        .with_options(TextOptions::new().with_underline(true));

    const BORDER: TextContent = TextContent::new_text_borrowed("!!");
    const MEOW: TextContent = TextContent::new_text_borrowed(" Meow ");
    const HELLO_WORLD: TextContent = TextContent::new_text_borrowed("Hello World!");

    static TEXT: Text<'static> =
        Text::new_from_parts(BORDER, TextStyle::new(), TextAction::new(), TEXT_INNER);
    const TEXT_INNER: Cow<'static, [Text<'static>]> = Cow::Borrowed(&[
        Text::new_from_parts(MEOW, YELLOW_BOLD, TextAction::new(), TEXT_INNER_INNER),
        Text::new(BORDER),
    ]);
    const TEXT_INNER_INNER: Cow<'static, [Text<'static>]> =
        Cow::Borrowed(&[Text::new_with(HELLO_WORLD, BLUE_UNDERLINE), Text::new(MEOW)]);

    println!("     DEBUG/RAW: {}", TEXT.display_raw());
    println!("DISPLAY/PRETTY: {TEXT}");
}

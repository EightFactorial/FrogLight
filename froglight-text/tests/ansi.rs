//! TODO

use froglight_text::{
    prelude::*,
    text::{TextContent, style::TextOptions},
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
#[rustfmt::skip]
fn text_display() {
    const YELLOW_BOLD: TextStyle = TextStyle::new()
        .with_color(Some(TextColor::Yellow))
        .with_options(TextOptions::new().with_bold(true));
    const BLUE_UNDERLINE: TextStyle = TextStyle::new()
        .with_color(Some(TextColor::Blue))
        .with_options(TextOptions::new().with_underline(true));

    const BORDER: Text = Text::new(TextContent::new_text_borrowed("!!"));
    const HELLO_WORLD: Text = Text::new_with(TextContent::new_text_borrowed("Hello, World!"), YELLOW_BOLD);
    const HELLO_AGAIN: Text = Text::new_with(TextContent::new_text_borrowed("Hello Again!"), BLUE_UNDERLINE);
    const GOODBYE: Text = Text::new(TextContent::new_text_borrowed("Goodbye!"));

    let text = BORDER.with_children(vec![
        HELLO_WORLD.with_children(vec![HELLO_AGAIN, GOODBYE]),
        BORDER,
    ]);

    println!("     DEBUG/RAW: {}", text.display_raw());
    println!("DISPLAY/PRETTY: {text}");
}

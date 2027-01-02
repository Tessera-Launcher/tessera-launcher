use iced::font::Weight;
use iced::{Color, Font};

const fn gray(value: u8) -> Color {
    Color::from_rgb8(value, value, value)
}

pub const BACKGROUND: Color = gray(0x13);
pub const RAIL: Color = gray(0x14);
pub const CARD_HOVER: Color = gray(0x1d);
pub const INSET: Color = gray(0x15);
pub const WARN: Color = Color::from_rgb8(0xe2, 0xb4, 0x3b);
pub const CHROME: Color = gray(0x16);
pub const INPUT: Color = gray(0x15);
pub const MODAL: Color = gray(0x18);
pub const CARD: Color = gray(0x19);
pub const HOVER: Color = gray(0x20);
pub const SELECTED: Color = gray(0x26);
pub const BADGE: Color = gray(0x29);
pub const LINE: Color = gray(0x21);
pub const LINE_STRONG: Color = gray(0x39);

pub const TEXT: Color = gray(0xe8);
pub const TEXT_SECONDARY: Color = gray(0xa2);
pub const TEXT_MUTED: Color = gray(0x6e);

pub const PRIMARY: Color = Color::from_rgb8(0xb8, 0xbb, 0xb7);
pub const PRIMARY_HOVER: Color = Color::from_rgb8(0xd0, 0xd3, 0xcf);
pub const PRIMARY_INK: Color = gray(0x11);
pub const DANGER: Color = Color::from_rgb8(0xf0, 0x6c, 0x6c);
pub const BADGE_RED: Color = Color::from_rgb8(0xe5, 0x45, 0x45);

pub const REGULAR: Font = Font::with_name("Geist");
pub const MEDIUM: Font = Font {
    weight: Weight::Medium,
    ..REGULAR
};
pub const SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..REGULAR
};
pub const BOLD: Font = Font {
    weight: Weight::Bold,
    ..REGULAR
};
pub const UI: Font = Font {
    weight: Weight::Medium,
    ..Font::with_name("Golos UI")
};
pub const UI_STRONG: Font = Font {
    weight: Weight::Bold,
    ..UI
};

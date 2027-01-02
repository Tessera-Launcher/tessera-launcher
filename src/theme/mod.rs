use iced::font::Weight;
use iced::{Color, Font};

const fn gray(value: u8) -> Color {
    Color::from_rgb8(value, value, value)
}

pub const BACKGROUND: Color = gray(0x13);
pub const RAIL: Color = gray(0x14);
pub const SURFACE_HOVER: Color = gray(0x1d);
pub const INSET: Color = gray(0x15);
pub const WARN: Color = Color::from_rgb8(0xe2, 0xb4, 0x3b);
pub const CHROME: Color = gray(0x16);
pub const ELEVATED: Color = gray(0x18);
pub const SURFACE: Color = gray(0x19);
pub const HOVER: Color = gray(0x20);
pub const SELECTED: Color = gray(0x26);
pub const BADGE: Color = gray(0x29);
pub const BORDER: Color = gray(0x21);
pub const BORDER_HOVER: Color = gray(0x39);

pub const TEXT: Color = gray(0xe8);
pub const TEXT_SECONDARY: Color = gray(0xa2);
pub const TEXT_MUTED: Color = gray(0x6e);

pub const ACCENT: Color = Color::from_rgb8(0xb8, 0xbb, 0xb7);
pub const ACCENT_HOVER: Color = Color::from_rgb8(0xd0, 0xd3, 0xcf);
pub const ACCENT_INK: Color = gray(0x11);
pub const DANGER: Color = Color::from_rgb8(0xf0, 0x6c, 0x6c);
pub const BADGE_RED: Color = Color::from_rgb8(0xe5, 0x45, 0x45);

pub const TEXT_TILE: Color = gray(0xc8);
pub const NEUTRAL: Color = gray(0x96);
pub const SOLID: Color = Color::from_rgb8(0x8d, 0x90, 0x8d);
pub const RAIL_ICON: Color = Color::from_rgb8(0x86, 0x8d, 0x85);
pub const TAB_ACTIVE: Color = gray(0x21);
pub const CLOSE_HOVER: Color = Color::from_rgb8(0xc4, 0x2b, 0x1c);

pub const fn alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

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

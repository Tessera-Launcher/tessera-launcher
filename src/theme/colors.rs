/// all the launcher's colors are stored here, so you don't have to change them manually
use iced::Color;

pub const BACKGROUND: Color = Color::from_rgb8(0x0d, 0x0f, 0x0e);
pub const SIDEBAR: Color = Color::from_rgb8(0x0f, 0x11, 0x10);
pub const SURFACE: Color = Color::from_rgb8(0x12, 0x14, 0x13);
pub const ELEVATED: Color = Color::from_rgb8(0x1a, 0x1c, 0x1b);
pub const CARD: Color = Color::from_rgb8(0x15, 0x17, 0x16);

pub const BORDER: Color = Color::from_rgb8(0x22, 0x25, 0x23);
pub const CARD_BORDER: Color = Color::from_rgb8(0x28, 0x2c, 0x29);
pub const BORDER_HOVER: Color = Color::from_rgb8(0x4a, 0x4f, 0x4b);

pub const TEXT_PRIMARY: Color = Color::from_rgb8(0xee, 0xf2, 0xee);
pub const TEXT_SECONDARY: Color = Color::from_rgb8(0xb6, 0xbc, 0xb4);
pub const TEXT_MUTED: Color = Color::from_rgb8(0xa1, 0xa8, 0x9f);
pub const TEXT_FAINT: Color = Color::from_rgb8(0x86, 0x8d, 0x85);

pub const ACCENT: Color = Color::from_rgb8(0xc8, 0xf5, 0x60);
pub const ACCENT_HOVER: Color = Color::from_rgb8(0xd5, 0xff, 0x74);
pub const ACCENT_INK: Color = Color::from_rgb8(0x0f, 0x15, 0x08);
pub const SAGE: Color = Color::from_rgb8(0x8f, 0xb0, 0x76);
pub const WARNING: Color = Color::from_rgb8(0xf2, 0xbf, 0x57);
pub const DANGER: Color = Color::from_rgb8(0xe0, 0x6c, 0x75);

/// Тот же цвет, но полупрозрачный.
pub const fn alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

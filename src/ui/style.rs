//! Стили виджетов.

use iced::widget::{button, container, pick_list, slider, text_input};
use iced::{Border, Color, Shadow, Theme, Vector, border, overlay::menu};

use iced::border::Radius;

use crate::theme::*;

pub fn solid(color: Color) -> impl Fn(&Theme) -> container::Style {
    boxed(color, Color::TRANSPARENT, 0.0)
}

pub fn boxed(background: Color, line: Color, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(background.into()),
        border: Border {
            color: line,
            // Даже прозрачная рамка занимает пиксель: без этого пропадают линии.
            width: if line.a > 0.0 { 1.0 } else { 0.0 },
            radius: radius.into(),
        },
        ..Default::default()
    }
}

/// Фон с независимым скруглением каждого угла.
pub fn rounded(background: Color, radius: Radius) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(background.into()),
        border: Border {
            radius,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Плавающее окно: меню, диалог, подсказка.
pub fn floating(
    background: Color,
    line: Color,
    radius: f32,
) -> impl Fn(&Theme) -> container::Style {
    move |theme| container::Style {
        shadow: Shadow {
            color: Color {
                a: 0.5,
                ..Color::BLACK
            },
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..boxed(background, line, radius)(theme)
    }
}

fn plain(background: Option<Color>, text: Color, radius: f32) -> button::Style {
    button::Style {
        background: background.map(Into::into),
        text_color: text,
        border: border::rounded(radius),
        ..Default::default()
    }
}

/// Без фона, подсвечивается при наведении.
pub fn ghost(text: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        plain(hovered.then_some(HOVER), text, 8.0)
    }
}

/// Кнопка выбора: выбранная залита.
pub fn chip(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = status == button::Status::Hovered;
        let background = if selected {
            Some(SELECTED)
        } else {
            hovered.then_some(HOVER)
        };
        plain(
            background,
            if selected { TEXT } else { TEXT_SECONDARY },
            8.0,
        )
    }
}

pub fn filled(background: Color, text: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let background = if status == button::Status::Hovered {
            SELECTED
        } else {
            background
        };
        plain(Some(background), text, 8.0)
    }
}

/// Главное действие: светлая кнопка.
pub fn primary(_: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => PRIMARY_HOVER,
        button::Status::Disabled => Color { a: 0.4, ..PRIMARY },
        button::Status::Active => PRIMARY,
    };
    plain(Some(background), PRIMARY_INK, 8.0)
}

pub fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut style = text_input::default(theme, status);
    let focused = matches!(status, text_input::Status::Focused { .. });
    style.background = INPUT.into();
    style.border = Border {
        color: if focused {
            LINE_STRONG
        } else {
            Color::TRANSPARENT
        },
        width: 1.0,
        radius: 8.0.into(),
    };
    style.icon = TEXT_MUTED;
    style.placeholder = TEXT_MUTED;
    style.value = TEXT;
    style.selection = LINE_STRONG;
    style
}

/// Выпадающий список как обычный текст («Все категории ▾»).
pub fn dropdown(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let mut style = pick_list::default(theme, status);
    let hovered = !matches!(status, pick_list::Status::Active);
    style.background = if hovered { HOVER } else { Color::TRANSPARENT }.into();
    style.text_color = TEXT_SECONDARY;
    style.handle_color = TEXT_SECONDARY;
    style.placeholder_color = TEXT_SECONDARY;
    style.border = border::rounded(8.0);
    style
}

/// Выпадающий список внутри формы.
pub fn select(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let mut style = dropdown(theme, status);
    style.background = INPUT.into();
    style.text_color = TEXT;
    style
}

pub fn options(theme: &Theme) -> menu::Style {
    let mut style = menu::default(theme);
    style.background = CARD.into();
    style.text_color = TEXT_SECONDARY;
    style.selected_text_color = TEXT;
    style.selected_background = SELECTED.into();
    style.border = Border {
        color: LINE_STRONG,
        width: 1.0,
        radius: 8.0.into(),
    };
    style
}

pub fn memory_slider(theme: &Theme, status: slider::Status) -> slider::Style {
    let mut style = slider::default(theme, status);
    style.rail.backgrounds = (PRIMARY.into(), LINE_STRONG.into());
    style.handle.shape = slider::HandleShape::Circle { radius: 7.0 };
    style.handle.background = PRIMARY.into();
    style.handle.border_width = 0.0;
    style
}

/// Поле без собственного фона: рамку рисует обёртка с иконкой.
pub fn bare_input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut style = input(theme, status);
    style.background = Color::TRANSPARENT.into();
    style.border = Border::default();
    style
}

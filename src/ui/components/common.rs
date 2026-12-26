//! Мелкие кусочки и стили, которые нужны в нескольких местах.

use iced::widget::{Button, Container, Space, Svg, button, container, row, svg, text};
use iced::{Border, Center, Color, Element, Fill};

use crate::data::Loader;
use crate::message::Message;
use crate::theme::colors::{self, alpha};
use crate::theme::{spacing, typography};
use crate::ui::icons;

pub fn icon<'a>(data: &'static [u8], size: f32, color: Color) -> Svg<'a> {
    svg(svg::Handle::from_memory(data))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
}

/// Цветная картинка (логотип, аватар) без перекраски.
pub fn picture<'a>(data: &'static [u8], size: f32) -> Svg<'a> {
    svg(svg::Handle::from_memory(data)).width(size).height(size)
}

pub fn loader_icon(loader: Loader) -> &'static [u8] {
    match loader {
        Loader::Fabric => icons::FABRIC,
        Loader::NeoForge => icons::NEOFORGE,
        Loader::Vanilla => icons::BOX,
    }
}

/// Горизонтальная линия в 1 пиксель.
pub fn divider<'a>() -> Container<'a, Message> {
    container(Space::new())
        .width(Fill)
        .height(1.0)
        .style(|_| container::Style {
            background: Some(colors::BORDER.into()),
            ..Default::default()
        })
}

/// Вертикальная линия заданной высоты.
pub fn separator<'a>(height: f32) -> Container<'a, Message> {
    container(Space::new())
        .width(1.0)
        .height(height)
        .style(|_| container::Style {
            background: Some(colors::BORDER.into()),
            ..Default::default()
        })
}

pub fn fill(color: Color) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(color.into()),
        ..Default::default()
    }
}

pub fn boxed(
    background: Color,
    border: Color,
    radius: f32,
) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(background.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: radius.into(),
        },
        ..Default::default()
    }
}

/// Кнопка без фона, подсвечивается при наведении.
pub fn ghost(
    text_color: Color,
    radius: f32,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: matches!(status, button::Status::Hovered | button::Status::Pressed)
            .then(|| alpha(Color::WHITE, 0.05).into()),
        text_color,
        border: Border {
            radius: radius.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Кнопка с рамкой.
pub fn outline(
    text_color: Color,
    border: Color,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(alpha(Color::WHITE, if hovered { 0.07 } else { 0.03 }).into()),
            text_color,
            border: Border {
                color: if hovered {
                    colors::BORDER_HOVER
                } else {
                    border
                },
                width: 1.0,
                radius: spacing::RADIUS.into(),
            },
            ..Default::default()
        }
    }
}

/// Лаймовая кнопка главного действия.
pub fn primary(_: &iced::Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => colors::ACCENT_HOVER,
        button::Status::Disabled => alpha(colors::ACCENT, 0.5),
        button::Status::Active => colors::ACCENT,
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors::ACCENT_INK,
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Квадратная кнопка с одной иконкой.
pub fn icon_button<'a>(data: &'static [u8], size: f32, on_press: Message) -> Button<'a, Message> {
    button(
        container(icon(data, size * 0.42, colors::TEXT_SECONDARY))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(size)
    .height(size)
    .padding(0)
    .style(outline(colors::TEXT_SECONDARY, colors::CARD_BORDER))
    .on_press(on_press)
}

/// Маленький счётчик рядом с названием вкладки.
pub fn counter<'a>(value: usize, active: bool) -> Element<'a, Message> {
    let color = if active {
        colors::TEXT_PRIMARY
    } else {
        colors::TEXT_FAINT
    };
    container(
        text(value.to_string())
            .size(10.5)
            .font(typography::MONO)
            .color(color),
    )
    .padding([1.0, 6.0])
    .style(fill_rounded(
        alpha(Color::WHITE, if active { 0.1 } else { 0.0 }),
        4.0,
    ))
    .into()
}

pub fn fill_rounded(color: Color, radius: f32) -> impl Fn(&iced::Theme) -> container::Style {
    boxed(color, Color::TRANSPARENT, radius)
}

/// Квадратная плитка с буквами: сервер или мод.
pub fn tile<'a>(letters: String, tone: [u8; 3], size: f32) -> Element<'a, Message> {
    let color = Color::from_rgb8(tone[0], tone[1], tone[2]);
    container(text(letters).size(12.0).font(typography::BOLD).color(color))
        .center_x(size)
        .center_y(size)
        .style(boxed(
            alpha(color, 0.11),
            alpha(color, 0.25),
            spacing::RADIUS,
        ))
        .into()
}

/// Вкладка с подчёркиванием снизу.
pub fn underline_tab<'a>(
    icon_data: Option<&'static [u8]>,
    label: &'static str,
    count: Option<usize>,
    active: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let color = if active {
        colors::TEXT_PRIMARY
    } else {
        colors::TEXT_MUTED
    };

    let mut content = row![].spacing(8.0).align_y(Center);
    if let Some(data) = icon_data {
        content = content.push(icon(data, 14.0, color));
    }
    content = content.push(text(label).size(12.5).font(typography::MEDIUM).color(color));
    if let Some(count) = count {
        content = content.push(counter(count, active));
    }

    let line = if active {
        colors::ACCENT
    } else {
        Color::TRANSPARENT
    };

    iced::widget::column![
        button(content)
            .height(32.0)
            .padding([6.0, 10.0])
            .style(ghost(color, 6.0))
            .on_press(on_press),
        container(Space::new())
            .width(Fill)
            .height(3.0)
            .style(fill_rounded(line, 2.0)),
    ]
    .width(iced::Length::Shrink)
    .spacing(3.0)
    .into()
}

/// Правильная форма слова после числа: 1 мод, 2 мода, 5 модов.
pub fn plural_mods(n: usize) -> &'static str {
    match (n % 10, n % 100) {
        (_, 11..=14) => "модов",
        (1, _) => "мод",
        (2..=4, _) => "мода",
        _ => "модов",
    }
}

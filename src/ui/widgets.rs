//! Небольшие элементы, общие для нескольких экранов.

use iced::widget::{Button, Space, Svg, button, column, container, row, svg, text};
use iced::{Center, Color, Element, Fill, Gradient, Length, gradient};

use crate::message::Message;
use crate::theme::*;
use crate::ui::{icons, style};

pub fn icon<'a>(data: &'static [u8], size: f32, color: Color) -> Svg<'a> {
    svg(svg::Handle::from_memory(data))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
}

/// Цветная картинка без перекраски.
pub fn picture<'a>(data: &'static [u8], size: f32) -> Svg<'a> {
    svg(svg::Handle::from_memory(data)).width(size).height(size)
}

pub fn line<'a>() -> Element<'a, Message> {
    container(Space::new())
        .width(Fill)
        .height(1.0)
        .style(style::solid(LINE))
        .into()
}

pub fn vline<'a>(height: impl Into<Length>) -> Element<'a, Message> {
    container(Space::new())
        .width(1.0)
        .height(height)
        .style(style::solid(LINE))
        .into()
}

/// Квадратная кнопка с иконкой без фона.
pub fn icon_button<'a>(data: &'static [u8], size: f32, on_press: Message) -> Button<'a, Message> {
    button(
        container(icon(data, size * 0.5, TEXT_SECONDARY))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(size)
    .height(size)
    .padding(0)
    .style(style::ghost(TEXT_SECONDARY))
    .on_press(on_press)
}

/// Текст с иконкой слева, для кнопок.
pub fn labelled<'a>(data: &'static [u8], label: &'a str, color: Color) -> Element<'a, Message> {
    row![
        icon(data, 12.0, color),
        text(label).size(11.5).font(SEMIBOLD).color(color),
    ]
    .spacing(6.0)
    .align_y(Center)
    .into()
}

/// Маленькая моноширинная плашка: версия, память.
pub fn badge<'a>(label: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    container(text(label).size(10.0).font(MONO).color(TEXT_SECONDARY))
        .padding([2.0, 6.0])
        .style(style::boxed(BADGE, Color::TRANSPARENT, 4.0))
        .into()
}

fn shaded<'a>(content: Element<'a, Message>, size: f32) -> Element<'a, Message> {
    container(content)
        .center_x(size)
        .center_y(size)
        .style(move |_| container::Style {
            background: Some(
                Gradient::from(
                    gradient::Linear::new(iced::Degrees(135.0))
                        .add_stop(0.0, Color::from_rgb8(0x2d, 0x2e, 0x2e))
                        .add_stop(1.0, Color::from_rgb8(0x20, 0x21, 0x21)),
                )
                .into(),
            ),
            border: iced::border::rounded(size * 0.12),
            ..Default::default()
        })
        .into()
}

/// Плитка сборки с кубиком.
pub fn cube<'a>(size: f32) -> Element<'a, Message> {
    shaded(picture(icons::CUBE, size * 0.45).into(), size)
}

/// Плитка мода с двумя буквами: «Fabric API» → FA, «Sodium» → So.
pub fn letters<'a>(name: &str, size: f32) -> Element<'a, Message> {
    let mut words = name.split_whitespace();
    let initials: String = match (words.next(), words.next()) {
        (Some(a), Some(b)) => a.chars().take(1).chain(b.chars().take(1)).collect(),
        _ => name.chars().take(2).collect(),
    };
    shaded(
        text(initials)
            .size(size * 0.29)
            .font(BOLD)
            .color(Color::from_rgb8(0xc8, 0xc8, 0xc8))
            .into(),
        size,
    )
}

/// Пустое состояние по центру области.
pub fn empty<'a>(
    title: &'a str,
    description: impl text::IntoFragment<'a>,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut content = column![
        text(title).size(14.0).font(SEMIBOLD),
        text(description).size(12.0).color(TEXT_MUTED),
    ]
    .spacing(8.0)
    .align_x(Center);
    if let Some(action) = action {
        content = content.push(action);
    }
    container(content).center_x(Fill).padding(48.0).into()
}

pub fn downloads(n: u64) -> String {
    let short = |value: f64, unit: &str| {
        let text = format!("{value:.1}");
        format!("{}{unit}", text.trim_end_matches(".0"))
    };
    match n {
        1_000_000.. => short(n as f64 / 1e6, "M"),
        1_000.. => short(n as f64 / 1e3, "K"),
        _ => n.to_string(),
    }
}

pub fn size(bytes: u64) -> String {
    if bytes >= 1 << 20 {
        format!("{:.1} MB", bytes as f64 / f64::from(1 << 20))
    } else {
        format!("{} KB", bytes.div_ceil(1024))
    }
}

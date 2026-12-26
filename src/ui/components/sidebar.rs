
use iced::widget::{column, container, row, text};
use iced::{Border, Color, Element, Fill, Length};

use crate::message::Message;

const PANEL: Color = Color::from_rgb(0.055, 0.065, 0.06);
const CARD: Color = Color::from_rgb(0.075, 0.085, 0.08);
const GREEN: Color = Color::from_rgb(0.72, 0.94, 0.30);
const WHITE: Color = Color::from_rgb(0.90, 0.92, 0.89);
const MUTED: Color = Color::from_rgb(0.48, 0.52, 0.49);

pub fn view() -> Element<'static, Message> {
    let content = column![
        text("◆  tessera").size(19).color(WHITE),

        text("СЕРВЕРЫ")
            .size(10)
            .color(MUTED),

        text("Мои сборки")
            .size(11)
            .color(MUTED),

        instance("E", "example.com", "Fabric Opt 1.21.4", true),
        instance("T", "mc.technodev.ru", "NeoForge Tech", false),

        text("НЕДАВНИЕ")
            .size(10)
            .color(MUTED),

        instance("S", "skyhorizon.gg", "Vanilla peaceful", false),
        instance("C", "creative.pixels.ru", "Vanilla 1.21.4", false),
    ]
        .spacing(13)
        .padding(12);

    container(content)
        .width(Length::Fixed(220.0))
        .height(Fill)
        .style(|_| container::Style {
            background: Some(PANEL.into()),
            ..Default::default()
        })
        .into()
}

fn instance(
    icon: &'static str,
    address: &'static str,
    version: &'static str,
    selected: bool,
) -> Element<'static, Message> {
    let background = if selected { CARD } else { PANEL };

    container(
        row![
            text(icon).size(15).color(GREEN),
            column![
                text(address).size(11).color(WHITE),
                text(version).size(9).color(MUTED),
            ]
            .spacing(3),
        ]
            .spacing(9)
    )
        .padding(9)
        .width(Fill)
        .style(move |_| container::Style {
            background: Some(background.into()),
            border: Border {
                radius: 6.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

use iced::widget::{button, column, container, row, text, Space};
use iced::{Border, Color, Element, Fill};

use crate::message::Message;

const CARD: Color = Color::from_rgb(0.075, 0.085, 0.08);
const GREEN: Color = Color::from_rgb(0.72, 0.94, 0.30);
const WHITE: Color = Color::from_rgb(0.90, 0.92, 0.89);
const MUTED: Color = Color::from_rgb(0.48, 0.52, 0.49);

pub fn view() -> Element<'static, Message> {
    let instance_info = column![
        text("FABRIC OPT")
            .size(10)
            .color(GREEN),

        text("Fabric Opt")
            .size(27)
            .color(WHITE),

        row![
            text("Minecraft 1.21.4").size(11).color(MUTED),
            text("•").size(11).color(GREEN),
            text("Fabric 0.16.10").size(11).color(MUTED),
            text("•").size(11).color(GREEN),
            text("Java 21").size(11).color(MUTED),
        ]
        .spacing(8),
    ]
        .spacing(7);

    let play_button = button(
        row![
            text("▶").size(15).color(Color::BLACK),
            text("PLAY").size(14).color(Color::BLACK),
        ]
            .spacing(10)
            .align_y(iced::Alignment::Center)
    )
        .padding([13, 28])
        .style(|_, status| button::Style {
            background: Some(
                if matches!(status, button::Status::Hovered) {
                    Color::from_rgb(0.82, 1.0, 0.40).into()
                } else {
                    GREEN.into()
                }
            ),
            text_color: Color::BLACK,
            border: Border::default().rounded(8),
            ..Default::default()
        })
        .on_press(Message::PlayPressed);

    container(
        row![
            instance_info,
            Space::new().width(Fill),
            play_button,
        ]
            .align_y(iced::Alignment::Center)
    )
        .padding(20)
        .width(Fill)
        .style(|_| container::Style {
            background: Some(CARD.into()),
            border: Border {
                radius: 10.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}
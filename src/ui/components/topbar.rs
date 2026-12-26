use iced::widget::{container, row, text, Space};
use iced::{Element, Fill};

use crate::message::Message;

pub fn view() -> Element<'static, Message> {
    container(
        row![
            text("Fabric Opt 1.21.4  ×").size(11),
            text("NeoForge Tech  ×").size(11),
            text("+").size(16),
            Space::new().width(Fill),
            text("Все сборки").size(11),
            text("☻ harimasa").size(11),
        ]
            .spacing(18)
            .align_y(iced::Alignment::Center)
    )
        .padding(12)
        .into()
}
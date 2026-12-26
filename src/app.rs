/// main application state

use iced::widget::{container, text};
use iced::{Element, Fill};

use crate::message::Message;
use crate::theme::colors;

pub struct Tessera;

impl Tessera {
    pub fn new() -> Self {
        Self
    }

    pub fn update(&mut self, _message: Message) {}

    pub fn view(&self) -> Element<'_, Message> {
        container(
            text("Tessera Launcher")
                .size(32)
                .color(colors::TEXT_PRIMARY),
        )
        .width(Fill)
        .height(Fill)
        .center(Fill)
        .style(|_| container::Style {
            background: Some(colors::BACKGROUND.into()),
            ..Default::default()
        })
        .into()
    }
}
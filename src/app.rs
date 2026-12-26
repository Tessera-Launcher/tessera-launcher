use iced::widget::{container, row, text};
use iced::{Element, Fill};

use crate::message::Message;
use crate::theme::colors;
use crate::ui::components::sidebar;
use crate::ui::pages::home;

pub struct Tessera;

impl Tessera {
    pub fn new() -> Self {
        Self
    }

    pub fn update(&mut self, _message: Message) {}

    pub fn view(&self) -> Element<'_, Message> {
        home::view()
    }
}
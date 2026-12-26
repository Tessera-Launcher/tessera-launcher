use iced::widget::{column, container, row, text};
use iced::{Element, Fill};

use crate::message::Message;
use crate::ui::components::{header, sidebar, topbar};

pub fn view() -> Element<'static, Message> {
    let content = column![
        topbar::view(),
        header::view(),
        text("Fabric Opt").size(24),
        text("1.21.4 • Fabric 0.16.10").size(12),
        text("Установленные моды").size(18),
    ]
        .spacing(15)
        .padding(15)
        .width(Fill);

    row![
        sidebar::view(),
        container(content).width(Fill).height(Fill),
    ]
        .width(Fill)
        .height(Fill)
        .into()
}
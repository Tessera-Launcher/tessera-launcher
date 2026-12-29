use iced::widget::{column, pick_list};
use iced::{Element, Fill};

use super::common::{buttons, field, frame, input};
use crate::app::Tessera;
use crate::message::Message;
use crate::ui::style;

pub(super) fn group<'a>(name: &'a str) -> Element<'a, Message> {
    frame(
        "Новая группа",
        field(
            "Название группы",
            input(
                "Например, Креатив",
                name,
                Message::GroupName,
                Message::SaveGroup,
            ),
        ),
        buttons(
            None,
            "Создать",
            (!name.trim().is_empty()).then_some(Message::SaveGroup),
        ),
    )
}

pub(super) fn server<'a>(app: &'a Tessera, address: &'a str, build: u64) -> Element<'a, Message> {
    let names: Vec<String> = app.library.builds.iter().map(|b| b.name.clone()).collect();
    let selected = app.build(build).map(|b| b.name.clone());
    let body = column![
        field(
            "Адрес сервера",
            input(
                "play.example.com",
                address,
                Message::ServerAddress,
                Message::SaveServer
            ),
        ),
        field(
            "Запускать со сборкой",
            pick_list(names, selected, Message::ServerBuild)
                .width(Fill)
                .text_size(12.0)
                .padding(9.0)
                .style(style::select)
                .menu_style(style::options),
        ),
    ]
    .spacing(12.0);

    frame(
        "Новый сервер",
        body.into(),
        buttons(
            None,
            "Добавить",
            (!address.is_empty()).then_some(Message::SaveServer),
        ),
    )
}

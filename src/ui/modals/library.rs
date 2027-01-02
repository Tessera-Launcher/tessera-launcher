use iced::widget::{column, pick_list};
use iced::{Element, Fill};

use super::common::{buttons, field, frame, input};
use crate::app::Tessera;
use crate::message::Message;
use crate::theme::*;
use crate::ui::style;

pub(super) fn group<'a>(name: &'a str) -> Element<'a, Message> {
    frame(
        tr!("Новая группа", "New group"),
        field(
            tr!("Название группы", "Group name"),
            input(
                tr!("Например, Креатив", "For example, Creative"),
                name,
                Message::GroupName,
                Message::SaveGroup,
            ),
        ),
        buttons(
            None,
            tr!("Создать", "Create"),
            (!name.trim().is_empty()).then_some(Message::SaveGroup),
        ),
    )
}

pub(super) fn server<'a>(app: &'a Tessera, address: &'a str, build: u64) -> Element<'a, Message> {
    let names: Vec<String> = app.library.builds.iter().map(|b| b.name.clone()).collect();
    let selected = app.build(build).map(|b| b.name.clone());
    let body = column![
        field(
            tr!("Адрес сервера", "Server address"),
            input(
                "play.example.com",
                address,
                Message::ServerAddress,
                Message::SaveServer
            ),
        ),
        field(
            tr!("Запускать со сборкой", "Launch with build"),
            pick_list(names, selected, Message::ServerBuild)
                .font(UI)
                .width(Fill)
                .text_size(12.0)
                .padding(9.0)
                .style(style::select)
                .menu_style(style::options),
        ),
    ]
    .spacing(12.0);

    frame(
        tr!("Новый сервер", "New server"),
        body.into(),
        buttons(
            None,
            tr!("Добавить", "Add"),
            (!address.is_empty()).then_some(Message::SaveServer),
        ),
    )
}

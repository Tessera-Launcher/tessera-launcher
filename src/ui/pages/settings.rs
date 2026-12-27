//! Настройки самого лаунчера.

use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Center, Color, Element, Fill};
use lighty_launcher::prelude::AppState;

use crate::app::Tessera;
use crate::backend::account::DEFAULT_CLIENT_ID;
use crate::message::Message;
use crate::theme::*;
use crate::ui::pages::build::PAD;
use crate::ui::style;

fn section<'a>(title: &'a str, body: Element<'a, Message>) -> Element<'a, Message> {
    container(column![text(title).size(13.0).font(SEMIBOLD), body].spacing(12.0))
        .width(Fill)
        .padding(18.0)
        .style(style::boxed(CARD, Color::TRANSPARENT, 10.0))
        .into()
}

fn action<'a>(label: &'a str, message: Option<Message>) -> Element<'a, Message> {
    button(text(label).size(11.5).font(SEMIBOLD))
        .padding([8.0, 14.0])
        .style(style::filled(BADGE, TEXT))
        .on_press_maybe(message)
        .into()
}

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let account: Element<'_, Message> = match &app.account {
        Some(profile) => row![
            column![
                text(&profile.username).size(12.5).font(MEDIUM),
                text(&profile.uuid).size(10.5).font(MONO).color(TEXT_MUTED),
                text("Лицензия Minecraft Java Edition подтверждена")
                    .size(11.0)
                    .color(TEXT_MUTED),
            ]
            .spacing(3.0)
            .width(Fill),
            action("Выйти", Some(Message::SignOut)),
        ]
        .align_y(Center)
        .into(),
        None => row![
            text("Вход не выполнен.")
                .size(12.0)
                .color(TEXT_SECONDARY)
                .width(Fill),
            action("Войти через Microsoft", Some(Message::Account)),
        ]
        .align_y(Center)
        .into(),
    };

    let client = column![
        text_input(DEFAULT_CLIENT_ID, &app.library.client_id)
            .on_input(Message::ClientId)
            .size(12.0)
            .padding(9.0)
            .style(style::input),
        text(format!(
            "Оставьте поле пустым, чтобы использовать встроенный ID, одобренный \
             Mojang ({DEFAULT_CLIENT_ID}). Переменная окружения TESSERA_CLIENT_ID \
             имеет приоритет."
        ))
        .size(11.0)
        .color(TEXT_MUTED),
    ]
    .spacing(8.0);

    let data = row![
        text(AppState::data_dir().display().to_string())
            .size(11.0)
            .font(MONO)
            .color(TEXT_SECONDARY)
            .width(Fill),
        action("Открыть", Some(Message::OpenDataFolder)),
    ]
    .spacing(10.0)
    .align_y(Center);

    let content = column![
        text("Настройки").size(18.0).font(BOLD),
        section("Аккаунт", account),
        section("Вход Microsoft", client.into()),
        section("Папка лаунчера", data.into()),
    ]
    .spacing(12.0)
    .max_width(720.0);

    scrollable(container(content).width(Fill).padding(PAD))
        .height(Fill)
        .into()
}

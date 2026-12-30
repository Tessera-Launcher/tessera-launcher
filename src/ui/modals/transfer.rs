use iced::widget::{Space, button, column, row, text, text_input};
use iced::{Center, Element, Fill};

use super::common::{buttons, field, frame, input};
use crate::app::Tessera;
use crate::message::Message;
use crate::theme::*;
use crate::ui::style;

pub(super) fn export<'a>(
    app: &'a Tessera,
    path: &'a str,
    settings: bool,
    worlds: bool,
) -> Element<'a, Message> {
    let option = |label: &'static str, on: bool, change: fn(bool) -> Message| {
        row![
            button(text(if on { "✓" } else { "" }).size(11.0).center())
                .width(20.0)
                .height(20.0)
                .padding(0)
                .style(move |_, _| button::Style {
                    background: Some(if on { HOVER } else { INPUT }.into()),
                    text_color: TEXT,
                    border: iced::Border {
                        color: TEXT_MUTED,
                        width: 1.0,
                        radius: 5.0.into(),
                    },
                    ..Default::default()
                })
                .on_press(change(!on)),
            text(label).size(12.0),
        ]
        .spacing(9.0)
        .align_y(Center)
    };
    let body = column![
        field(
            tr!("Куда сохранить", "Save to"),
            row![
                input(tr!("путь к файлу .mrpack", "path to the .mrpack file"), path, Message::ExportPath, Message::Export),
                button(text(tr!("Обзор…", "Browse…")).size(11.5).font(MEDIUM))
                    .padding([9.0, 12.0])
                    .style(style::filled(CARD, TEXT))
                    .on_press(Message::PickExport),
            ]
            .spacing(8.0),
        ),
        option(
            tr!("Настройки игры и модов", "Game and mod settings"),
            settings,
            Message::ExportSettings
        ),
        option(tr!("Миры", "Worlds"), worlds, Message::ExportWorlds),
        text(tr!("Файлы с Modrinth добавятся ссылками, остальные попадут в архив целиком. Выключенные моды не экспортируются.", "Modrinth files are added as links, the rest are packed whole. Disabled mods aren't exported."))
            .size(10.5)
            .color(TEXT_MUTED),
    ]
    .spacing(12.0);
    let ready = !app.exporting && !path.trim().is_empty();
    let label = if app.exporting {
        tr!("Собираем…", "Packing…")
    } else {
        tr!("Экспортировать", "Export")
    };
    frame(
        tr!("Экспорт сборки", "Build export"),
        body.into(),
        buttons(None, label, ready.then_some(Message::Export)),
    )
}

pub(super) fn import(path: &str) -> Element<'_, Message> {
    let action = |label: &'static str, message: Option<Message>| {
        button(text(label).size(12.0).font(SEMIBOLD))
            .padding([8.0, 14.0])
            .style(style::primary)
            .on_press_maybe(message)
    };
    let body = column![
        action(
            tr!("Выбрать файл…", "Choose file…"),
            Some(Message::PickPack)
        ),
        text(tr!(
            "или перетащите .mrpack в окно лаунчера, или вставьте путь",
            "or drop an .mrpack into the launcher window, or paste a path"
        ))
        .size(11.0)
        .color(TEXT_MUTED),
        text_input(
            tr!("путь к файлу .mrpack", "path to the .mrpack file"),
            path
        )
        .on_input(Message::ImportPath)
        .on_submit(Message::ImportFile)
        .size(12.0)
        .padding([9.0, 10.0])
        .style(style::input),
    ]
    .spacing(12.0);
    let footer = row![
        Space::new().width(Fill),
        button(text(tr!("Отмена", "Cancel")).size(12.0).font(MEDIUM))
            .padding([8.0, 14.0])
            .style(style::chip(false))
            .on_press(Message::CloseModal),
        action(
            tr!("Импортировать", "Import"),
            (!path.trim().is_empty()).then_some(Message::ImportFile)
        ),
    ]
    .spacing(8.0);
    frame(
        tr!("Импорт сборки", "Import build"),
        body.into(),
        footer.into(),
    )
}

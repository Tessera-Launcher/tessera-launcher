use iced::widget::{Space, button, column, container, row, text};
use iced::{Center, Color, Element, Fill};

use super::catalog::catalog;
use super::dropdown;
use crate::app::{SORTS, Tessera};
use crate::message::Message;
use crate::theme::*;
use crate::ui::pages::build::PAD;
use crate::ui::widgets::{icon, labelled, search};
use crate::ui::{icons, style};

pub fn packs(app: &Tessera) -> Element<'_, Message> {
    let sorts: Vec<&'static str> = SORTS.iter().map(|s| s.0).collect();
    let header = row![
        text(tr!("Готовые сборки", "Modpacks"))
            .size(18.0)
            .font(BOLD),
        Space::new().width(Fill),
        search(
            tr!("Найти сборку...", "Search builds..."),
            &app.search,
            220.0,
            Message::Search
        ),
        dropdown(sorts, app.sort, Message::Sort),
        button(labelled(
            icons::FOLDER,
            tr!("Импорт .mrpack", "Import .mrpack"),
            TEXT
        ))
        .padding([8.0, 12.0])
        .style(style::filled(SURFACE, TEXT))
        .on_press(Message::OpenImport),
    ]
    .spacing(10.0)
    .align_y(Center);

    let mut page = column![header].spacing(12.0);
    if let Some(progress) = &app.import {
        page = page.push(import_banner(progress));
    }
    container(page.push(catalog(app, None)))
        .padding(iced::Padding {
            top: 15.0,
            right: PAD,
            bottom: 14.0,
            left: PAD,
        })
        .height(Fill)
        .into()
}

pub fn import_banner(progress: &str) -> Element<'_, Message> {
    container(
        row![
            icon(icons::REFRESH_CW, 12.0, TEXT_SECONDARY),
            text(trf!(
                "Импорт сборки. {progress}",
                "Importing build. {progress}"
            ))
            .size(11.5)
            .color(TEXT_SECONDARY),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .width(Fill)
    .padding([9.0, 12.0])
    .style(style::boxed(SURFACE, Color::TRANSPARENT, 8.0))
    .into()
}

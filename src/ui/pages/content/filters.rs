use iced::widget::{Space, button, column, container, row, text};
use iced::{Center, Color, Element};

use super::catalog::RIGHT_GAP;
use crate::app::{Tessera, tags};
use crate::i18n::word;
use crate::message::Message;
use crate::model::Kind;
use crate::theme::*;
use crate::ui::widgets::{icon, scroll};
use crate::ui::{icons, style};

const FILTERS_WIDTH: f32 = 250.0;

fn chip<'a>(label: &'static str, selected: bool, message: Message) -> button::Button<'a, Message> {
    button(text(word(label)).size(10.5).font(UI))
        .padding([5.0, 8.0])
        .style(style::chip(selected))
        .on_press(message)
}

fn framed<'a>(
    content: impl Into<Element<'a, Message>>,
    line: Color,
) -> container::Container<'a, Message> {
    container(content)
        .padding(1.0)
        .style(style::boxed(Color::TRANSPARENT, line, 9.0))
}

fn tag<'a>(app: &'a Tessera, slug: &'static str, label: &'static str) -> Element<'a, Message> {
    let excluded = app.filters.exclude.contains(slug);
    let ban = button(icon(
        icons::BAN,
        11.0,
        if excluded { DANGER } else { TEXT_MUTED },
    ))
    .padding([6.0, 6.0])
    .style(style::chip(excluded))
    .on_press(Message::ExcludeCategory(slug));
    framed(
        row![
            chip(
                label,
                app.filters.include.contains(slug),
                Message::IncludeCategory(slug)
            ),
            ban
        ]
        .align_y(Center),
        if excluded {
            Color { a: 0.5, ..DANGER }
        } else {
            LINE_STRONG
        },
    )
    .into()
}

pub(super) fn filters<'a>(app: &'a Tessera) -> Element<'a, Message> {
    let title = |label: &'static str| text(label).size(12.0).font(BOLD);
    let side = |label, selected, message| framed(chip(label, selected, message), LINE_STRONG);

    let mut tags_row = row![].spacing(6.0);
    let kind = app.catalog_kind();
    for &(slug, label) in tags(kind) {
        tags_row = tags_row.push(tag(app, slug, label));
    }

    let mut content = column![].spacing(8.0);
    if matches!(kind, Kind::Mod | Kind::Modpack) {
        content = content.push(title(tr!("Окружение", "Environment"))).push(
            row![
                side(
                    tr!("Клиент", "Client"),
                    app.filters.client,
                    Message::ToggleClient
                ),
                side(
                    tr!("Сервер", "Server"),
                    app.filters.server,
                    Message::ToggleServer
                ),
            ]
            .spacing(6.0),
        );
        content = content.push(Space::new().height(4.0));
    }
    content = content
        .push(title(tr!("Категории", "Categories")))
        .push(tags_row.wrap().vertical_spacing(6.0));
    if !app.filters.is_empty() {
        content = content.push(
            button(
                text(tr!("Сбросить фильтры", "Reset filters"))
                    .font(UI)
                    .size(10.5)
                    .color(TEXT_SECONDARY),
            )
            .padding([5.0, 8.0])
            .style(style::chip(false))
            .on_press(Message::ResetFilters),
        );
    }
    container(scroll(container(content).padding(RIGHT_GAP)))
        .width(FILTERS_WIDTH)
        .padding(iced::Padding {
            top: 12.0,
            right: 3.0,
            bottom: 12.0,
            left: 12.0,
        })
        .style(style::boxed(CARD, Color::TRANSPARENT, 12.0))
        .into()
}

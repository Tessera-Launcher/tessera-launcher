//! Своя шапка окна: вкладки сборок, серверы, аккаунт и кнопки окна.

use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::{Center, Color, Element, Fill};

use crate::app::Tessera;
use crate::message::Message;
use crate::model::Build;
use crate::theme::*;
use crate::ui::widgets::{badge, icon, icon_button, picture, vline};
use crate::ui::{icons, style};

const HEIGHT: f32 = 39.0;

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let tabs: Vec<&Build> = app.library.builds.iter().filter(|b| b.tab).collect();
    // Чем больше вкладок, тем короче названия на них.
    let limit = (64 / tabs.len().max(1)).clamp(3, 22);

    let mut strip = row![].spacing(6.0).align_y(Center).padding([0.0, 6.0]);
    for build in tabs {
        let active = app.current == Some(build.id);
        strip = strip.push(tab(build, active, limit));
    }
    strip = strip.push(icon_button(icons::PLUS, 30.0, Message::NewBuild));

    // Пустое место шапки перетаскивает окно.
    let drag = mouse_area(container(Space::new()).width(Fill).height(Fill))
        .on_press(Message::DragWindow)
        .on_double_click(Message::ToggleMaximize);

    let servers = button(
        row![
            icon(icons::GLOBE, 13.0, TEXT_SECONDARY),
            text("Серверы").size(12.0).font(MEDIUM),
            text(app.library.servers.len().to_string())
                .size(10.0)
                .font(MONO)
                .color(TEXT_MUTED),
        ]
        .spacing(6.0)
        .align_y(Center),
    )
    .padding([6.0, 10.0])
    .style(style::chip(false))
    .on_press(Message::ToggleServers);

    let (name, caption): (&str, &str) = match &app.account {
        Some(profile) => (&profile.username, "Microsoft"),
        None => ("Войти", "Microsoft"),
    };
    let account = button(
        row![
            picture(icons::AVATAR, 22.0),
            column![
                text(name).size(11.5).font(SEMIBOLD),
                text(caption).size(9.5).color(TEXT_MUTED),
            ],
            icon(icons::CHEVRON_DOWN, 12.0, TEXT_MUTED),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .padding([3.0, 8.0])
    .style(style::ghost(TEXT))
    .on_press(Message::Account);

    let controls = row![
        icon_button(icons::MINUS, 30.0, Message::Minimize),
        icon_button(icons::SQUARE, 30.0, Message::ToggleMaximize),
        icon_button(icons::X, 30.0, Message::Close),
    ]
    .spacing(8.0);

    container(
        row![
            strip,
            drag,
            servers,
            vline(16.0),
            account,
            Space::new().width(18.0),
            controls,
            Space::new().width(4.0),
        ]
        .spacing(6.0)
        .align_y(Center),
    )
    .width(Fill)
    .height(HEIGHT)
    .style(style::solid(CHROME))
    .into()
}

fn tab(build: &Build, active: bool, limit: usize) -> Element<'_, Message> {
    let glyph = if active {
        icons::ARROW_UP_DOWN
    } else {
        icons::HEXAGON
    };
    let color = if active { TEXT } else { TEXT_SECONDARY };

    let mut name: String = build.name.chars().take(limit).collect();
    if name.len() < build.name.len() {
        name.push('…');
    }

    let select = button(
        row![
            icon(glyph, 12.0, color),
            text(name)
                .size(11.5)
                .font(MEDIUM)
                .wrapping(text::Wrapping::None),
            badge(build.mc.as_str()),
        ]
        .spacing(7.0)
        .align_y(Center),
    )
    .padding([5.0, 8.0])
    .style(move |_, _| button::Style {
        text_color: color,
        ..Default::default()
    })
    .on_press(Message::OpenTab(build.id));

    let close = button(icon(icons::X, 11.0, TEXT_MUTED))
        .padding(4.0)
        .style(style::ghost(TEXT_MUTED))
        .on_press(Message::CloseTab(build.id));

    let background = if active { HOVER } else { Color::TRANSPARENT };
    container(
        row![select, close]
            .align_y(Center)
            .padding(iced::padding::right(6.0)),
    )
    .height(31.0)
    .center_y(31.0)
    .style(style::boxed(background, Color::TRANSPARENT, 8.0))
    .into()
}

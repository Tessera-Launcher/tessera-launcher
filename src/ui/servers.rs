//! Выдвижная панель серверов.

use iced::widget::{Space, button, column, container, mouse_area, row, scrollable, text};
use iced::{Center, Color, Element, Fill};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::message::Message;
use crate::model::Server;
use crate::theme::*;
use crate::ui::widgets::{icon_button, mix, vline};
use crate::ui::{icons, style};

pub fn view(app: &Tessera, shown: f32) -> Element<'_, Message> {
    let header = row![
        text("Серверы").size(11.5).font(SEMIBOLD).width(Fill),
        icon_button(icons::PLUS, 24.0, Message::NewServer),
        icon_button(icons::X, 24.0, Message::ToggleServers),
    ]
    .spacing(2.0)
    .align_y(Center)
    .padding([0.0, 6.0]);

    let mut list = column![header].spacing(4.0).padding([8.0, 8.0]);
    if app.library.servers.is_empty() {
        list = list.push(
            container(text("Серверов пока нет.").size(11.0).color(TEXT_MUTED)).padding([8.0, 6.0]),
        );
    }
    for (title, pinned) in [("ЗАКРЕПЛЁННЫЕ", true), ("НЕДАВНИЕ", false)] {
        let mut group =
            column![container(text(title).size(10.5).color(TEXT_MUTED)).padding([8.0, 6.0])]
                .spacing(2.0);
        let mut any = false;
        for server in app.library.servers.iter().filter(|s| s.pinned == pinned) {
            group = group.push(server_row(app, server));
            any = true;
        }
        if any {
            list = list.push(group);
        }
    }

    let panel = row![
        container(scrollable(list))
            .width(222.0)
            .height(Fill)
            .style(style::solid(BACKGROUND)),
        vline(Fill),
    ]
    .width(223.0);
    container(panel).width(223.0 * shown).clip(true).into()
}

fn server_row<'a>(app: &'a Tessera, server: &'a Server) -> Element<'a, Message> {
    let hovered = app.anims.value(&Anim::Server(server.address.clone())) > 0.5;
    let letter = server
        .address
        .split('.')
        .rev()
        .nth(1)
        .and_then(|_| server.address.chars().next())
        .unwrap_or('?')
        .to_ascii_uppercase();

    let ping = app.online.get(&server.address).copied();
    let online = ping.map(|p| p.is_some());
    let name_color = if online == Some(false) {
        TEXT_MUTED
    } else {
        TEXT
    };
    let dot_color = match online {
        Some(true) => PRIMARY,
        Some(false) => BADGE,
        None => TEXT_MUTED,
    };

    let join = button(
        row![
            container(
                text(letter.to_string())
                    .size(10.5)
                    .font(BOLD)
                    .color(TEXT_SECONDARY)
            )
            .center_x(22.0)
            .center_y(22.0)
            .style(style::boxed(BADGE, Color::TRANSPARENT, 5.0)),
            container(
                text(&server.address)
                    .size(11.5)
                    .font(MEDIUM)
                    .color(name_color)
                    .wrapping(text::Wrapping::None)
            )
            .width(Fill)
            .clip(true),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .width(Fill)
    .padding([7.0, 6.0])
    .style(|_, _| button::Style {
        text_color: TEXT,
        ..Default::default()
    })
    .on_press(Message::Join(server.address.clone()));

    let side: Element<'a, Message> = if hovered {
        icon_button(
            icons::X,
            22.0,
            Message::RemoveServer(server.address.clone()),
        )
        .into()
    } else {
        let dot = container(Space::new())
            .width(6.0)
            .height(6.0)
            .style(style::boxed(dot_color, Color::TRANSPARENT, 3.0));
        container(dot).center_x(22.0).into()
    };

    let key = Anim::Server(server.address.clone());
    let background = mix(Color::TRANSPARENT, HOVER, app.anims.value(&key));
    let body = container(row![join, side].align_y(Center)).style(style::boxed(
        background,
        Color::TRANSPARENT,
        6.0,
    ));
    mouse_area(body)
        .on_enter(Message::Hover(key.clone(), true))
        .on_exit(Message::Hover(key, false))
        .into()
}

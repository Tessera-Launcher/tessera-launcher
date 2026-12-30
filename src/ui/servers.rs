use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::{Center, Color, Element, Fill};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::backend::ping::Status;
use crate::message::Message;
use crate::model::Server;
use crate::theme::*;
use crate::ui::widgets::scroll;
use crate::ui::widgets::{icon, icon_button, mix, vline};
use crate::ui::{icons, style};

const ROW_HEIGHT: f32 = 38.0;

pub fn view(app: &Tessera, shown: f32) -> Element<'_, Message> {
    let header = row![
        text(tr!("Серверы", "Servers"))
            .size(11.5)
            .font(SEMIBOLD)
            .width(Fill),
        icon_button(icons::PLUS, 24.0, Message::NewServer),
        icon_button(icons::X, 24.0, Message::ToggleServers),
    ]
    .spacing(2.0)
    .align_y(Center)
    .padding([0.0, 6.0]);

    let mut list = column![header].spacing(4.0).padding([8.0, 8.0]);
    if app.library.servers.is_empty() {
        list = list.push(
            container(
                text(tr!("Серверов пока нет.", "No servers yet."))
                    .size(11.0)
                    .color(TEXT_MUTED),
            )
            .padding([8.0, 6.0]),
        );
    }
    for (title, pinned) in [
        (tr!("ЗАКРЕПЛЁННЫЕ", "PINNED"), true),
        (tr!("НЕДАВНИЕ", "RECENT"), false),
    ] {
        let mut group =
            column![container(text(title).size(10.5).color(TEXT_MUTED)).padding([8.0, 6.0])]
                .spacing(2.0);
        let mut any = false;
        let visible = if pinned {
            app.library.prefs.show_pinned
        } else {
            app.library.prefs.show_recent
        };
        for server in app
            .library
            .servers
            .iter()
            .filter(|s| visible && s.pinned == pinned)
        {
            group = group.push(server_row(app, server));
            any = true;
        }
        if any {
            list = list.push(group);
        }
    }

    let panel = row![
        container(scroll(list))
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

    let address = text(&server.address)
        .size(11.5)
        .font(MEDIUM)
        .color(name_color)
        .wrapping(text::Wrapping::None);
    let mut info = column![address].spacing(2.0);
    if hovered {
        info = info.push(
            text(details(app, server, ping))
                .size(9.5)
                .font(MONO)
                .color(TEXT_MUTED)
                .wrapping(text::Wrapping::None),
        );
    }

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
            container(info).width(Fill).clip(true),
        ]
        .spacing(8.0)
        .height(Fill)
        .align_y(Center),
    )
    .width(Fill)
    .height(Fill)
    .padding([0.0, 6.0])
    .style(|_, _| button::Style {
        text_color: TEXT,
        ..Default::default()
    })
    .on_press(Message::Join(server.address.clone()));

    let side: Element<'a, Message> = if hovered {
        row![
            play_button(&server.address),
            pin_button(server),
            icon_button(
                icons::X,
                20.0,
                Message::RemoveServer(server.address.clone()),
            ),
        ]
        .spacing(1.0)
        .align_y(Center)
        .padding(iced::padding::right(3.0))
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
    let body = container(row![join, side].align_y(Center))
        .height(ROW_HEIGHT)
        .style(style::boxed(background, Color::TRANSPARENT, 6.0));
    mouse_area(body)
        .on_enter(Message::Hover(key.clone(), true))
        .on_exit(Message::Hover(key, false))
        .into()
}

fn details(app: &Tessera, server: &Server, ping: Option<Option<Status>>) -> String {
    let delay = match ping {
        Some(Some(status)) => format!("{} ms", status.ms),
        Some(None) => tr!("офлайн", "offline").into(),
        None => "…".into(),
    };
    match app.build(server.build) {
        Some(build) => format!("{delay} · {}", build.name),
        None => trf!("{delay} · нет сборки", "{delay} · no build"),
    }
}

fn play_button<'a>(address: &str) -> Element<'a, Message> {
    button(
        container(icon(icons::PLAY, 10.0, PRIMARY_INK))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(22.0)
    .height(22.0)
    .padding(0)
    .style(style::primary)
    .on_press(Message::Join(address.to_string()))
    .into()
}

fn pin_button<'a>(server: &Server) -> Element<'a, Message> {
    let color = if server.pinned { TEXT } else { TEXT_MUTED };
    button(
        container(icon(icons::PIN, 10.0, color))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(20.0)
    .height(20.0)
    .padding(0)
    .style(style::ghost(color))
    .on_press(Message::TogglePin(server.address.clone()))
    .into()
}

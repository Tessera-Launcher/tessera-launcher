use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Center, Color, Element, Fill};

use crate::app::Tessera;
use crate::data::{SERVERS, Server};
use crate::message::Message;
use crate::theme::colors;
use crate::theme::{spacing, typography};
use crate::ui::components::common::{divider, fill, ghost, icon, loader_icon, tile};
use crate::ui::icons;

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let title = column![
        text("Серверы").size(12.0).font(typography::SEMIBOLD),
        text("Каждый запускается своей сборкой")
            .size(11.0)
            .color(colors::TEXT_MUTED),
    ]
    .spacing(3.0)
    .padding([4.0, 6.0]);

    let content = column![
        title,
        group(
            app,
            icons::PIN,
            "Закреплённые",
            true,
            app.pinned_servers_open,
            Message::TogglePinnedServers,
        ),
        divider(),
        group(
            app,
            icons::HISTORY,
            "Недавние",
            false,
            app.recent_servers_open,
            Message::ToggleRecentServers,
        ),
    ]
    .spacing(8.0)
    .padding(8.0);

    container(scrollable(content))
        .width(spacing::SIDEBAR_WIDTH)
        .height(Fill)
        .style(fill(colors::SIDEBAR))
        .into()
}

fn group<'a>(
    app: &'a Tessera,
    group_icon: &'static [u8],
    label: &'static str,
    pinned: bool,
    open: bool,
    toggle: Message,
) -> Element<'a, Message> {
    let servers: Vec<&Server> = SERVERS.iter().filter(|s| s.pinned == pinned).collect();
    let chevron = if open {
        icons::CHEVRON_DOWN
    } else {
        icons::CHEVRON_RIGHT
    };

    let header = button(
        row![
            icon(group_icon, 12.0, colors::TEXT_FAINT),
            text(label).size(11.0).font(typography::MEDIUM),
            text(servers.len().to_string())
                .size(10.0)
                .font(typography::MONO)
                .color(colors::TEXT_FAINT),
            Space::new().width(Fill),
            icon(chevron, 13.0, colors::TEXT_FAINT),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .width(Fill)
    .padding([7.0, 6.0])
    .style(ghost(colors::TEXT_MUTED, 6.0))
    .on_press(toggle);

    let mut list = column![header].spacing(2.0);
    if open {
        for server in servers {
            list = list.push(server_row(app, server));
        }
    }
    list.into()
}

fn server_row<'a>(app: &'a Tessera, server: &'static Server) -> Element<'a, Message> {
    let Some(profile) = app.profiles.iter().find(|p| p.id == server.profile) else {
        return Space::new().into();
    };

    let name_color = if server.online {
        colors::TEXT_PRIMARY
    } else {
        colors::TEXT_MUTED
    };

    let mut details = row![
        icon(loader_icon(profile.loader), 10.0, colors::TEXT_FAINT),
        text(format!("{} {}", profile.name, profile.mc))
            .size(10.5)
            .color(colors::TEXT_MUTED)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(4.0)
    .align_y(Center);

    if !server.online {
        details = details.push(
            text("● не отвечает")
                .size(9.5)
                .color(colors::DANGER)
                .wrapping(text::Wrapping::None),
        );
    }

    let ping: Element<'_, Message> = if server.online {
        text(format!("{} ms", server.ping))
            .size(9.5)
            .font(typography::MONO)
            .color(colors::TEXT_FAINT)
            .into()
    } else {
        Space::new().into()
    };

    let (action, tone): (&'static [u8], Color) = if server.online {
        (icons::PLAY, colors::TEXT_MUTED)
    } else {
        (icons::WIFI_OFF, colors::TEXT_FAINT)
    };

    button(
        row![
            tile(server.letter.to_string(), server.tone, 28.0),
            column![
                text(server.address)
                    .size(11.5)
                    .font(typography::MEDIUM)
                    .color(name_color),
                container(details).width(Fill).clip(true),
            ]
            .spacing(3.0)
            .width(Fill),
            ping,
            icon(action, 11.0, tone),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .width(Fill)
    .padding([7.0, 6.0])
    .style(ghost(colors::TEXT_PRIMARY, 8.0))
    .on_press(Message::JoinServer(server.address))
    .into()
}

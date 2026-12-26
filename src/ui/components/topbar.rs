use iced::widget::{Space, button, column, container, row, text};
use iced::{Border, Center, Color, Element, Fill};

use crate::app::Tessera;
use crate::data::Profile;
use crate::message::Message;
use crate::theme::colors::{self, alpha};
use crate::theme::{spacing, typography};
use crate::ui::components::common::{
    fill, ghost, icon, icon_button, loader_icon, picture, separator,
};
use crate::ui::icons;

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let logo = container(
        row![
            picture(icons::LOGO, 18.0),
            text("tessera").size(13.0).font(typography::SEMIBOLD),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .width(96.0)
    .padding([0.0, 12.0])
    .center_y(Fill);

    let mut tabs = row![].spacing(4.0).align_y(iced::Bottom);
    for profile in app.profiles.iter().filter(|p| p.open) {
        tabs = tabs.push(tab(profile, app.active == Some(profile.id)));
    }
    tabs = tabs.push(
        container(
            button(icon(icons::PLUS, 16.0, colors::TEXT_MUTED))
                .padding(6.0)
                .style(ghost(colors::TEXT_MUTED, 8.0))
                .on_press(Message::NewProfile),
        )
        .padding([6.0, 4.0]),
    );

    let all = button(
        row![
            icon(icons::LAYOUT_GRID, 13.0, colors::TEXT_SECONDARY),
            text("Все сборки").size(12.0).font(typography::MEDIUM),
            text(app.profiles.len().to_string())
                .size(10.0)
                .font(typography::MONO)
                .color(colors::TEXT_FAINT),
        ]
        .spacing(6.0)
        .align_y(Center),
    )
    .padding([7.0, 10.0])
    .style(ghost(colors::TEXT_SECONDARY, 8.0))
    .on_press(Message::ToggleAllProfiles);

    let account = button(
        row![
            picture(icons::AVATAR, 26.0),
            column![
                text("harimasa").size(12.0).font(typography::MEDIUM),
                text("Microsoft").size(10.0).color(colors::TEXT_FAINT),
            ],
            icon(icons::CHEVRON_DOWN, 13.0, colors::TEXT_FAINT),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .padding([3.0, 6.0])
    .style(ghost(colors::TEXT_PRIMARY, 8.0))
    .on_press(Message::Notice("Вход через Microsoft пока не подключён"));

    let bar = row![
        logo,
        separator(spacing::TOPBAR_HEIGHT),
        container(tabs).padding([0.0, 8.0]).align_bottom(Fill),
        Space::new().width(Fill),
        separator(spacing::TOPBAR_HEIGHT),
        container(all).padding([0.0, 6.0]),
        separator(spacing::TOPBAR_HEIGHT),
        container(
            row![
                icon_button(
                    icons::SQUARE_TERMINAL,
                    32.0,
                    Message::Notice("Терминальный режим (TUI) пока не реализован"),
                ),
                account,
            ]
            .spacing(8.0)
            .align_y(Center)
        )
        .padding([0.0, 10.0]),
    ]
    .align_y(Center);

    container(bar)
        .width(Fill)
        .height(spacing::TOPBAR_HEIGHT)
        .style(fill(colors::BACKGROUND))
        .into()
}

fn tab(profile: &Profile, active: bool) -> Element<'_, Message> {
    let color = if active {
        colors::TEXT_PRIMARY
    } else {
        colors::TEXT_MUTED
    };

    let select = button(
        row![
            icon(loader_icon(profile.loader), 13.0, colors::TEXT_MUTED),
            text(&profile.name)
                .size(12.5)
                .font(if active {
                    typography::MEDIUM
                } else {
                    typography::REGULAR
                })
                .wrapping(text::Wrapping::None)
                .width(Fill),
            text(profile.mc)
                .size(10.0)
                .font(typography::MONO)
                .color(colors::TEXT_FAINT),
        ]
        .spacing(6.0)
        .align_y(Center),
    )
    .width(Fill)
    .padding([9.0, 8.0])
    .style(ghost(color, 6.0))
    .on_press(Message::SelectProfile(profile.id));

    let (action_icon, action) = if profile.pinned {
        (icons::PIN, Message::TogglePin(profile.id))
    } else {
        (icons::X, Message::CloseProfile(profile.id))
    };
    let action = button(icon(action_icon, 11.5, colors::TEXT_MUTED))
        .padding(4.0)
        .style(ghost(color, 6.0))
        .on_press(action);

    let line = if active {
        colors::ACCENT
    } else {
        Color::TRANSPARENT
    };
    let background = if active {
        colors::SURFACE
    } else {
        Color::TRANSPARENT
    };
    let border = if active {
        alpha(colors::ACCENT, 0.35)
    } else {
        Color::TRANSPARENT
    };

    container(column![
        container(Space::new())
            .width(Fill)
            .height(2.0)
            .style(fill(line)),
        row![select, action]
            .spacing(2.0)
            .padding([0.0, 4.0])
            .align_y(Center),
    ])
    .width(176.0)
    .height(38.0)
    .style(move |_| container::Style {
        background: Some(background.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: iced::border::top(8.0),
        },
        ..Default::default()
    })
    .into()
}

/// Выпадающий список всех сборок.
pub fn all_profiles_menu(app: &Tessera) -> Element<'_, Message> {
    let mut list = column![].spacing(2.0);
    for profile in &app.profiles {
        let note = if profile.open {
            profile.mc.to_string()
        } else {
            format!("{} · закрыта", profile.mc)
        };
        let mut line = row![
            icon(loader_icon(profile.loader), 12.0, colors::TEXT_MUTED),
            text(&profile.name).size(12.0).width(Fill),
            text(note)
                .size(10.0)
                .font(typography::MONO)
                .color(colors::TEXT_FAINT),
        ]
        .spacing(8.0)
        .align_y(Center);
        if app.active == Some(profile.id) {
            line = line.push(icon(icons::CHECK, 12.0, colors::ACCENT));
        }
        list = list.push(
            button(line)
                .width(Fill)
                .padding([8.0, 10.0])
                .style(ghost(colors::TEXT_PRIMARY, 8.0))
                .on_press(Message::SelectProfile(profile.id)),
        );
    }

    container(list)
        .width(270.0)
        .padding(6.0)
        .style(crate::ui::components::common::boxed(
            colors::ELEVATED,
            colors::BORDER_HOVER,
            spacing::RADIUS_CARD,
        ))
        .into()
}

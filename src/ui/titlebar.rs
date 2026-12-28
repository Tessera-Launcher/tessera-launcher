//! Своя шапка окна: вкладки сборок, серверы, аккаунт и кнопки окна.

use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::{Center, Color, Element, Fill};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::message::Message;
use crate::model::Build;
use crate::theme::*;
use crate::ui::widgets::{badge, hover, icon, icon_button, mix, picture, vline};
use crate::ui::{icons, style};

const HEIGHT: f32 = 39.0;

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let tabs: Vec<&Build> = app.library.builds.iter().filter(|b| b.tab).collect();
    // Чем больше вкладок, тем короче названия на них.
    let limit = (64 / tabs.len().max(1)).clamp(3, 22);

    let mut strip = row![].spacing(6.0).align_y(Center).padding([0.0, 6.0]);
    for build in tabs {
        let active = app.current == Some(build.id);
        strip = strip.push(tab(app, build, active, limit));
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
            picture(
                if app.account.is_some() {
                    icons::AVATAR_ONLINE
                } else {
                    icons::AVATAR
                },
                22.0
            ),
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
        window_button(app, 0, icons::MINUS, Message::Minimize),
        window_button(app, 1, icons::SQUARE, Message::ToggleMaximize),
        window_button(app, 2, icons::X, Message::Close),
    ];

    container(
        row![
            strip,
            drag,
            servers,
            vline(16.0),
            account,
            Space::new().width(4.0),
            controls,
        ]
        .spacing(10.0)
        .align_y(Center),
    )
    .width(Fill)
    .height(HEIGHT)
    // Верхние углы окна скругляет шапка.
    .style(style::rounded(
        CHROME,
        iced::border::top(if app.window_full {
            0.0
        } else {
            crate::ui::RADIUS
        }),
    ))
    .into()
}

fn window_button<'a>(
    app: &'a Tessera,
    index: u8,
    data: &'static [u8],
    on_press: Message,
) -> Element<'a, Message> {
    let key = Anim::Window(index);
    let t = app.anims.value(&key);
    // Крестик краснеет, как в системных окнах.
    let target = if index == 2 {
        Color::from_rgb8(0xc4, 0x2b, 0x1c)
    } else {
        HOVER
    };
    let background = mix(Color::TRANSPARENT, target, t);
    let button = button(
        container(icon(data, 11.0, mix(TEXT_SECONDARY, Color::WHITE, t)))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(38.0)
    .height(HEIGHT)
    .padding(0)
    .style(move |_, _| button::Style {
        background: Some(background.into()),
        ..Default::default()
    })
    .on_press(on_press);
    hover(key, button)
}

fn tab<'a>(app: &'a Tessera, build: &'a Build, active: bool, limit: usize) -> Element<'a, Message> {
    let glyph = if active {
        icons::ARROW_UP_DOWN
    } else {
        icons::HEXAGON
    };
    let key = Anim::Tab(build.id);
    let t = app.anims.value(&key);
    let color = if active {
        Color::WHITE
    } else {
        mix(TEXT_SECONDARY, TEXT, t)
    };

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

    let background = if active {
        Color::from_rgb8(0x21, 0x21, 0x21)
    } else {
        mix(Color::TRANSPARENT, CARD_HOVER, t)
    };
    let body = container(
        row![select, close]
            .align_y(Center)
            .padding(iced::padding::right(6.0)),
    )
    .height(32.0)
    .center_y(32.0)
    .style(style::boxed(background, Color::TRANSPARENT, 7.0));
    hover(key, body)
}

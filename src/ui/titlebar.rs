use iced::mouse::Interaction;
use iced::widget::{Space, button, column, container, float, mouse_area, row, sensor, stack, text};
use iced::{Center, Color, Element, Fill, Vector};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::message::{Menu, Message};
use crate::model::Build;
use crate::tabs;
use crate::theme::*;
use crate::ui::widgets::{
    avatar_handle, badge, head, hover, icon, icon_button, mix, picture, picture_tile, vline,
};
use crate::ui::{icons, style};

pub const HEIGHT: f32 = 39.0;

const AVATAR: f32 = 22.0;

const WINDOW_BUTTON: f32 = 38.0;
const GAP: f32 = 10.0;
const EDGE: f32 = 4.0;
pub const ACCOUNT_RIGHT: f32 = 3.0 * WINDOW_BUTTON + EDGE + 2.0 * GAP;

fn avatar(app: &Tessera) -> Element<'_, Message> {
    let Some(handle) = app.avatar() else {
        let placeholder = if app.account.is_some() {
            icons::AVATAR_ONLINE
        } else {
            icons::AVATAR
        };
        return picture(placeholder, AVATAR).into();
    };
    let dot = container(Space::new())
        .width(7.0)
        .height(7.0)
        .style(style::boxed(TEXT_MUTED, BACKGROUND, 3.5));
    stack![
        head(handle, AVATAR),
        container(dot)
            .align_right(AVATAR + 1.0)
            .align_bottom(AVATAR + 1.0),
    ]
    .into()
}

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let tabs = app.library.tabs();
    let limit = (64 / tabs.len().max(1)).clamp(3, 22);

    let mut strip = row![]
        .spacing(tabs::GAP)
        .align_y(Center)
        .padding([0.0, tabs::GAP]);
    for build in tabs {
        let active = app.current == Some(build.id);
        strip = strip.push(tab(app, build, active, limit));
    }
    strip = strip.push(icon_button(icons::PLUS, 30.0, Message::NewBuild));

    let drag = mouse_area(container(Space::new()).width(Fill).height(Fill))
        .on_press(Message::DragWindow)
        .on_double_click(Message::ToggleMaximize);

    let servers = button(
        row![
            icon(icons::GLOBE, 13.0, TEXT_SECONDARY),
            text(tr!("Серверы", "Servers")).size(12.0).font(MEDIUM),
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
        None => (tr!("Войти", "Sign in"), "Microsoft"),
    };
    let open = app.menu == Some(Menu::Account);
    let account = button(
        row![
            avatar(app),
            column![
                text(name).size(11.5).font(SEMIBOLD),
                text(caption).size(9.5).color(TEXT_MUTED),
            ],
            icon(icons::CHEVRON_DOWN, 12.0, TEXT_MUTED).rotation(iced::Radians(if open {
                std::f32::consts::PI
            } else {
                0.0
            })),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .padding([3.0, 8.0])
    .style(move |theme, status| {
        if open {
            style::chip(true)(theme, status)
        } else {
            style::ghost(TEXT)(theme, status)
        }
    })
    .on_press(
        if app.account.is_none() && app.library.accounts.is_empty() {
            Message::Account
        } else {
            Message::ToggleMenu(Menu::Account)
        },
    );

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
            Space::new().width(EDGE),
            controls,
        ]
        .spacing(GAP)
        .align_y(Center),
    )
    .width(Fill)
    .height(HEIGHT)
    .style(style::rounded(CHROME, iced::border::top(app.radius())))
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
    let target = if index == 2 {
        Color::from_rgb8(0xc4, 0x2b, 0x1c)
    } else {
        HOVER
    };
    let background = mix(Color::TRANSPARENT, target, t);
    let radius =
        iced::border::Radius::default().top_right(if index == 2 { app.radius() } else { 0.0 });
    let button = button(
        container(icon(data, 11.0, mix(TEXT_SECONDARY, Color::WHITE, t)))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(WINDOW_BUTTON)
    .height(HEIGHT)
    .padding(0)
    .style(move |_, _| button::Style {
        background: Some(background.into()),
        border: iced::Border {
            radius,
            ..Default::default()
        },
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

    let label = container(
        row![
            match &build.avatar {
                Some(name) => picture_tile(avatar_handle(build.id, name), 16.0),
                None => icon(glyph, 12.0, color).into(),
            },
            text(name)
                .size(11.5)
                .font(MEDIUM)
                .color(color)
                .wrapping(text::Wrapping::None),
            badge(build.mc.as_str()),
        ]
        .spacing(7.0)
        .align_y(Center),
    )
    .padding([5.0, 8.0]);
    let select = mouse_area(label)
        .on_press(Message::PressTab(build.id))
        .interaction(if app.tab_offset(build.id) == 0.0 {
            Interaction::Pointer
        } else {
            Interaction::Grabbing
        });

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
    let id = build.id;
    let offset = app.tab_offset(id);
    let floating = float(hover(key, body)).translate(move |_, _| Vector::new(offset, 0.0));
    sensor(floating)
        .key(id)
        .on_show(move |size| Message::TabWidth(id, size.width))
        .on_resize(move |size| Message::TabWidth(id, size.width))
        .into()
}

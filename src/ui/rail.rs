//! Узкая панель с иконками слева.

use iced::widget::{Space, button, column, container, stack, text, tooltip};
use iced::{Center, Color, Element, Fill, Right};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::message::{Message, Page};
use crate::theme::*;
use crate::ui::widgets::{hover, icon, mix};
use crate::ui::{icons, style};

pub const WIDTH: f32 = 52.0;

fn hint<'a>(content: impl Into<Element<'a, Message>>, label: &'a str) -> Element<'a, Message> {
    tooltip(
        content,
        container(text(label).size(12.0))
            .padding([7.0, 10.0])
            .style(style::floating(INPUT, TEXT_MUTED, 8.0)),
        tooltip::Position::Right,
    )
    .gap(6.0)
    .into()
}

fn item<'a>(
    app: &'a Tessera,
    data: &'static [u8],
    label: &'static str,
    selected: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let key = Anim::Rail(label);
    let t = app.anims.value(&key);
    let idle = Color::from_rgb8(0x86, 0x8d, 0x85);
    let (color, background) = if selected {
        (PRIMARY, SELECTED)
    } else {
        (mix(idle, TEXT, t), mix(Color::TRANSPARENT, CARD_HOVER, t))
    };
    let button = button(
        container(icon(data, 16.0, color))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(34.0)
    .height(34.0)
    .padding(0)
    .style(move |_, _| button::Style {
        background: Some(background.into()),
        border: iced::border::rounded(8.0),
        ..Default::default()
    })
    .on_press(on_press);
    hint(hover(key, button), label)
}

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let bell = item(
        app,
        icons::BELL,
        "Уведомления",
        app.notifications_open,
        Message::ToggleNotifications,
    );
    let mut bell = stack![bell];
    if app.unread > 0 {
        let count = container(
            text(app.unread.min(9).to_string())
                .size(8.5)
                .font(BOLD)
                .color(Color::WHITE),
        )
        .center_x(13.0)
        .center_y(13.0)
        .style(style::boxed(BADGE_RED, BADGE_RED, 7.0));
        bell = bell.push(container(count).width(34.0).align_x(Right).padding(2.0));
    }

    let launch = hint(
        button(
            container(icon(icons::PLAY, 14.0, PRIMARY_INK))
                .center_x(Fill)
                .center_y(Fill),
        )
        .width(34.0)
        .height(34.0)
        .padding(0)
        .style(style::primary)
        .on_press_maybe(app.current.map(Message::Play)),
        "Играть",
    );

    let content = column![
        item(
            app,
            icons::LAYOUT_GRID,
            "Контент сборки",
            app.page == Page::Build,
            Message::Open(Page::Build),
        ),
        item(
            app,
            icons::PACKAGE,
            "Все сборки",
            app.page == Page::Library,
            Message::Open(Page::Library),
        ),
        item(
            app,
            icons::STAR,
            "Серверы",
            app.servers_open,
            Message::ToggleServers
        ),
        Space::new().height(Fill),
        bell,
        item(
            app,
            icons::SETTINGS,
            "Настройки",
            app.page == Page::Settings,
            Message::Open(Page::Settings),
        ),
        launch,
    ]
    .spacing(6.0)
    .width(Fill)
    .align_x(Center)
    .padding([8.0, 0.0]);

    container(content)
        .width(WIDTH)
        .height(Fill)
        // Левый нижний угол окна скругляет боковая панель.
        .style(style::rounded(
            RAIL,
            iced::border::Radius::default().bottom_left(if app.window_full {
                0.0
            } else {
                crate::ui::RADIUS
            }),
        ))
        .into()
}

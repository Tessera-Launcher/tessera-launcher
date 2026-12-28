//! Сборка окна из частей и всплывающие слои.

#[allow(dead_code)]
mod icons;
mod modals;
mod pages;
mod rail;
mod servers;
mod style;
mod titlebar;
mod widgets;

use iced::mouse::Interaction;
use iced::widget::{Space, column, container, mouse_area, opaque, row, scrollable, stack, text};
use iced::window::Direction;
use iced::{Bottom, Color, Element, Fill, Length, Padding, Right};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::message::{Message, Page};
use crate::theme::*;
use widgets::{line, vline};

/// Небольшое скругление обычного окна.
pub const RADIUS: f32 = 10.0;

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let radius = if app.window_full { 0.0 } else { RADIUS };
    let page = match (app.page, app.active()) {
        (Page::Build, Some(build)) => pages::build::view(app, build),
        (Page::Settings, _) => pages::settings::view(app),
        _ => pages::library::view(app),
    };

    let mut body = row![rail::view(app), vline(Fill)];
    let drawer = app
        .anims
        .value_or(&Anim::Drawer, if app.servers_open { 1.0 } else { 0.0 });
    body = body.push(if drawer > 0.0 {
        servers::view(app, drawer)
    } else {
        nothing()
    });

    // Новый экран чуть поднимается и проявляется из фона.
    let shown = app.anims.value_or(&Anim::Page, 1.0);
    let veil = container(Space::new())
        .width(Fill)
        .height(Fill)
        .style(style::solid(Color {
            a: 0.6 * (1.0 - shown),
            ..BACKGROUND
        }));
    let page = container(page)
        .width(Fill)
        .height(Fill)
        .padding(Padding::ZERO.top(6.0 * (1.0 - shown)))
        // Правый нижний угол окна рисует страница.
        .style(style::rounded(
            BACKGROUND,
            iced::border::Radius::default().bottom_right(radius),
        ));
    body = body.push(stack![page, veil]);

    let base = container(column![titlebar::view(app), line(), body.height(Fill)])
        .width(Fill)
        .height(Fill)
        .style(style::boxed(BACKGROUND, Color::TRANSPARENT, radius));

    // Слоёв всегда одно и то же число: иначе iced сбрасывает прокрутку и фокус.
    stack![
        base,
        notifications(app),
        modal(app, radius),
        toast(app),
        if app.window_full {
            nothing()
        } else {
            resize_edges()
        },
    ]
    .into()
}

fn nothing<'a>() -> Element<'a, Message> {
    Space::new().into()
}

fn notifications(app: &Tessera) -> Element<'_, Message> {
    if !app.notifications_open {
        return nothing();
    }
    let mut list = column![text("Уведомления").size(12.0).font(SEMIBOLD)].spacing(10.0);
    if app.notifications.is_empty() {
        list = list.push(text("Пока ничего нет.").size(11.5).color(TEXT_MUTED));
    }
    for item in app.notifications.iter().rev().take(20) {
        list = list
            .push(line())
            .push(text(item).size(11.5).color(TEXT_SECONDARY));
    }
    let panel = container(scrollable(list))
        .width(300.0)
        .max_height(360.0)
        .padding(14.0)
        .style(style::floating(CARD, LINE_STRONG, 10.0));

    let placed = container(opaque(panel))
        .width(Fill)
        .height(Fill)
        .align_y(Bottom)
        .padding(Padding {
            left: rail::WIDTH + 6.0,
            bottom: 60.0,
            top: 0.0,
            right: 0.0,
        });
    opaque(mouse_area(placed).on_press(Message::ToggleNotifications))
}

fn modal(app: &Tessera, radius: f32) -> Element<'_, Message> {
    let Some(modal) = &app.modal else {
        return nothing();
    };
    let shown = app.anims.value_or(&Anim::Modal, 1.0);
    let dialog = container(opaque(modals::view(app, modal)))
        .center_x(Fill)
        .center_y(Fill)
        .padding(Padding::ZERO.top(14.0 * (1.0 - shown)))
        .style(style::boxed(
            Color {
                a: 0.75 * shown,
                ..Color::BLACK
            },
            Color::TRANSPARENT,
            radius,
        ));
    opaque(mouse_area(dialog).on_press(Message::CloseModal))
}

fn toast(app: &Tessera) -> Element<'_, Message> {
    let Some((message, _)) = &app.toast else {
        return nothing();
    };
    let card = container(text(message).size(11.5))
        .max_width(380.0)
        .padding([10.0, 14.0])
        .style(style::floating(CARD, LINE_STRONG, 8.0));
    container(card)
        .width(Fill)
        .height(Fill)
        .align_x(Right)
        .align_y(Bottom)
        .padding(Padding {
            top: 16.0,
            right: 16.0,
            left: 16.0,
            bottom: 16.0 * app.anims.value_or(&Anim::Toast, 1.0),
        })
        .into()
}

/// Без системной рамки окно тянут за эти тонкие полоски.
fn resize_edges<'a>() -> Element<'a, Message> {
    const EDGE: f32 = 4.0;
    let grip = |width: Length, height: Length, direction, cursor| -> Element<'a, Message> {
        mouse_area(Space::new().width(width).height(height))
            .on_press(Message::ResizeWindow(direction))
            .interaction(cursor)
            .into()
    };
    let corner = |direction, cursor| grip(EDGE.into(), EDGE.into(), direction, cursor);
    let flat = |direction| {
        grip(
            Fill,
            EDGE.into(),
            direction,
            Interaction::ResizingVertically,
        )
    };
    let tall = |direction| {
        grip(
            EDGE.into(),
            Fill,
            direction,
            Interaction::ResizingHorizontally,
        )
    };

    column![
        row![
            corner(Direction::NorthWest, Interaction::ResizingDiagonallyDown),
            flat(Direction::North),
            corner(Direction::NorthEast, Interaction::ResizingDiagonallyUp),
        ],
        row![
            tall(Direction::West),
            Space::new().width(Fill).height(Fill),
            tall(Direction::East),
        ]
        .height(Fill),
        row![
            corner(Direction::SouthWest, Interaction::ResizingDiagonallyUp),
            flat(Direction::South),
            corner(Direction::SouthEast, Interaction::ResizingDiagonallyDown),
        ],
    ]
    .into()
}

mod account_menu;
mod icons;
mod modals;
mod pages;
mod rail;
mod servers;
mod style;
mod titlebar;
mod widgets;

use iced::mouse::Interaction;
use iced::widget::{Space, column, container, mouse_area, opaque, row, stack, text};
use iced::window::Direction;
use iced::{Bottom, Color, Element, Fill, Length, Padding, Right};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::message::{Menu, Message, Page};
use crate::theme::*;
use crate::ui::widgets::scroll;
use widgets::{line, vline};

pub const RADIUS: f32 = 10.0;

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let radius = app.radius();
    let page = match (app.page, app.active()) {
        (Page::Build, Some(build)) => pages::build::view(app, build),
        (Page::Settings, _) => pages::settings::view(app),
        (Page::Packs, _) => pages::content::packs(app),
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

    let page = container(page)
        .width(Fill)
        .height(Fill)
        .style(style::rounded(
            BACKGROUND,
            iced::border::Radius::default().bottom_right(radius),
        ));
    body = body.push(page);

    let base = container(column![titlebar::view(app), line(), body.height(Fill)])
        .width(Fill)
        .height(Fill)
        .style(style::boxed(BACKGROUND, Color::TRANSPARENT, radius));

    stack![
        base,
        notifications(app),
        menu(app),
        modal(app, radius),
        toast(app),
        if app.hovering_file {
            drop_hint(radius)
        } else {
            nothing()
        },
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
    let mut list = column![
        text(tr!("Уведомления", "Notifications"))
            .size(12.0)
            .font(SEMIBOLD)
    ]
    .spacing(10.0);
    if app.notifications.is_empty() {
        list = list.push(
            text(tr!("Пока ничего нет.", "Nothing here yet."))
                .size(11.5)
                .color(TEXT_MUTED),
        );
    }
    for item in app.notifications.iter().rev().take(20) {
        list = list
            .push(line())
            .push(text(item).size(11.5).color(TEXT_SECONDARY));
    }
    let panel = container(scroll(list))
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

fn menu(app: &Tessera) -> Element<'_, Message> {
    let Some(menu) = app.menu else {
        return nothing();
    };
    let (content, top, right) = match menu {
        Menu::Build => {
            let Some(build) = app.active().filter(|_| app.page == Page::Build) else {
                return nothing();
            };
            (
                pages::build::menu(build),
                titlebar::HEIGHT + 1.0 + pages::build::MENU_TOP,
                pages::build::PAD,
            )
        }
        Menu::Account => (
            account_menu::view(app),
            titlebar::HEIGHT - 1.0,
            titlebar::ACCOUNT_RIGHT,
        ),
    };
    let placed = container(opaque(content))
        .width(Fill)
        .height(Fill)
        .align_x(Right)
        .padding(Padding {
            top,
            right,
            bottom: 0.0,
            left: 0.0,
        });
    opaque(mouse_area(placed).on_press(Message::ToggleMenu(menu)))
}

pub const PAGE_SCROLL: &str = "page";

pub fn scroll_to_top() -> iced::Task<Message> {
    iced::widget::operation::snap_to(PAGE_SCROLL, iced::widget::scrollable::RelativeOffset::START)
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

fn resize_edges<'a>() -> Element<'a, Message> {
    const EDGE: f32 = 6.0;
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

fn drop_hint<'a>(radius: f32) -> Element<'a, Message> {
    let hint = container(
        text(tr!("Отпустите .jar или .mrpack", "Drop a .jar or .mrpack"))
            .size(14.0)
            .font(SEMIBOLD),
    )
    .padding([14.0, 22.0])
    .style(style::boxed(BADGE, LINE_STRONG, 10.0));
    container(hint)
        .center_x(Fill)
        .center_y(Fill)
        .style(style::boxed(
            Color {
                a: 0.7,
                ..BACKGROUND
            },
            Color::TRANSPARENT,
            radius,
        ))
        .into()
}

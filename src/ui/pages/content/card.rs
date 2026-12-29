use iced::widget::{Space, button, column, container, row, text};
use iced::{Center, Color, Element, Fill};

use crate::anim::Anim;
use crate::message::Message;
use crate::theme::*;
use crate::ui::widgets::{hover, icon, mix};
use crate::ui::{icons, style};

const COLUMNS: usize = 2;

const CARD_HEIGHT: f32 = 108.0;

pub(super) const LOGO: f32 = 84.0;

pub(super) fn grid<'a>(cards: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let mut rows = column![].spacing(12.0);
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let mut line = row![].spacing(12.0);
        for _ in 0..COLUMNS {
            line = match cards.next() {
                Some(card) => line.push(container(card).width(Fill)),
                None => line.push(Space::new().width(Fill)),
            };
        }
        rows = rows.push(line);
    }
    rows.into()
}

pub(super) struct Card<'a> {
    pub(super) key: Anim,
    pub(super) logo: Element<'a, Message>,
    pub(super) hover: f32,
    pub(super) name: &'a str,
    pub(super) meta: String,
    pub(super) description: &'a str,
    pub(super) stats: String,
    pub(super) dimmed: bool,
}

pub(super) fn card<'a>(data: Card<'a>, actions: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let title = if data.dimmed { TEXT_MUTED } else { TEXT };
    let mut bottom = row![
        text(data.stats).size(9.5).font(MONO).color(TEXT_MUTED),
        Space::new().width(Fill),
    ]
    .spacing(10.0)
    .align_y(Center);
    for action in actions {
        bottom = bottom.push(action);
    }

    let info = column![
        text(data.name).size(14.0).font(BOLD).color(title),
        text(data.meta).size(10.5).font(MONO).color(TEXT_MUTED),
        container(text(data.description).size(11.5).color(if data.dimmed {
            TEXT_MUTED
        } else {
            TEXT_SECONDARY
        }))
        .height(Fill)
        .clip(true),
        container(bottom).height(24.0).center_y(24.0),
    ]
    .spacing(4.0);

    let body = container(row![data.logo, info].spacing(14.0).height(Fill))
        .width(Fill)
        .height(CARD_HEIGHT)
        .padding([12.0, 14.0])
        .style(style::boxed(
            mix(CARD, CARD_HOVER, data.hover),
            Color::TRANSPARENT,
            12.0,
        ));

    let lifted = container(body).padding(iced::Padding {
        top: 1.0 - data.hover,
        bottom: data.hover,
        left: 0.0,
        right: 0.0,
    });
    hover(data.key, lifted)
}

pub(super) fn delete_button<'a>(on_press: Message) -> Element<'a, Message> {
    button(
        container(icon(icons::TRASH_2, 13.0, TEXT_MUTED))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(26.0)
    .height(26.0)
    .padding(0)
    .style(|_, status| button::Style {
        background: (status == button::Status::Hovered)
            .then_some(Color { a: 0.14, ..DANGER }.into()),
        border: iced::border::rounded(6.0),
        ..Default::default()
    })
    .on_press(on_press)
    .into()
}

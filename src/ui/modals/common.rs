use iced::widget::{Space, button, column, container, pick_list, row, text, text_input};
use iced::{Center, Element, Fill, Length};

use super::WIDTH;
use crate::message::Message;
use crate::theme::*;
use crate::ui::widgets::{cube, icon_button, line};
use crate::ui::{icons, style};

pub(super) fn frame<'a>(
    title: &'a str,
    body: Element<'a, Message>,
    footer: Element<'a, Message>,
) -> Element<'a, Message> {
    let header = row![
        cube(28.0),
        text(title).size(14.0).font(BOLD).width(Fill),
        icon_button(icons::X, 26.0, Message::CloseModal),
    ]
    .spacing(10.0)
    .align_y(Center);

    container(column![
        container(header).padding([13.0, 16.0]),
        line(),
        container(body).padding(16.0),
        line(),
        container(footer).padding([12.0, 16.0]),
    ])
    .width(WIDTH)
    .style(style::floating(ELEVATED, BORDER, 12.0))
    .into()
}

pub(super) fn field<'a>(
    label: &'a str,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![text(label).size(11.0).color(TEXT_SECONDARY), control.into(),]
        .spacing(6.0)
        .width(Fill)
        .into()
}

pub(super) fn input<'a>(
    placeholder: &str,
    value: &str,
    change: impl Fn(String) -> Message + 'a,
    submit: Message,
) -> Element<'a, Message> {
    text_input(placeholder, value)
        .on_input(change)
        .on_submit(submit)
        .size(12.0)
        .padding(9.0)
        .style(style::input)
        .into()
}

pub(super) fn choice<'a>(
    options: &'a [String],
    selected: &str,
    change: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let selected = (!selected.is_empty()).then(|| selected.to_string());
    pick_list(options, selected, change)
        .font(UI)
        .width(Fill)
        .text_size(12.0)
        .padding(9.0)
        .menu_height(Length::Fixed(220.0))
        .style(style::select)
        .menu_style(style::options)
        .into()
}

pub(super) fn buttons<'a>(
    left: Option<Element<'a, Message>>,
    confirm: &'a str,
    message: Option<Message>,
) -> Element<'a, Message> {
    let mut content = row![].spacing(8.0).align_y(Center);
    if let Some(left) = left {
        content = content.push(left);
    }
    content
        .push(Space::new().width(Fill))
        .push(
            button(text(tr!("Отмена", "Cancel")).size(11.5).font(UI))
                .padding([8.0, 12.0])
                .style(style::filled(SURFACE, TEXT))
                .on_press(Message::CloseModal),
        )
        .push(
            button(text(confirm).size(11.5).font(UI))
                .padding([8.0, 12.0])
                .style(style::primary)
                .on_press_maybe(message),
        )
        .into()
}

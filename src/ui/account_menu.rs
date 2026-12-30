use iced::widget::{Space, button, column, container, row, text};
use iced::{Center, Color, Element, Fill};

use crate::app::Tessera;
use crate::message::Message;
use crate::theme::*;
use crate::ui::widgets::{head, icon, line, picture};
use crate::ui::{icons, style};

const WIDTH: f32 = 216.0;
const AVATAR: f32 = 22.0;

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let current = app.account.as_ref().map(|p| p.uuid.as_str());
    let mut list = column![].spacing(2.0);
    for account in &app.library.accounts {
        let active = current == Some(account.uuid.as_str());
        let picture: Element<'_, Message> = match app.account_avatar(&account.uuid) {
            Some(handle) => head(handle, AVATAR),
            None => picture(icons::AVATAR, AVATAR).into(),
        };
        let mark: Element<'_, Message> = if active {
            container(Space::new())
                .width(6.0)
                .height(6.0)
                .style(style::boxed(PRIMARY, Color::TRANSPARENT, 3.0))
                .into()
        } else {
            Space::new().width(6.0).into()
        };
        let content = row![
            picture,
            container(
                text(&account.name)
                    .size(11.5)
                    .font(if active { SEMIBOLD } else { MEDIUM })
                    .wrapping(text::Wrapping::None),
            )
            .width(Fill)
            .clip(true),
            mark,
        ]
        .spacing(9.0)
        .align_y(Center);
        list = list.push(
            button(content)
                .width(Fill)
                .padding([6.0, 8.0])
                .style(style::ghost(if active { TEXT } else { TEXT_SECONDARY }))
                .on_press_maybe(
                    (!active).then(|| action(Message::SwitchAccount(account.uuid.clone()))),
                ),
        );
    }

    if !app.library.accounts.is_empty() {
        list = list.push(container(line()).padding([3.0, 4.0]));
    }
    list = list.push(item(
        icons::PLUS,
        tr!("Добавить аккаунт", "Add account"),
        TEXT,
        Message::AddAccount,
    ));
    if let Some(uuid) = current {
        list = list.push(item(
            icons::LOG_OUT,
            tr!("Выйти из аккаунта", "Sign out"),
            DANGER,
            Message::SignOut(uuid.to_string()),
        ));
    }

    container(list)
        .width(WIDTH)
        .padding(4.0)
        .style(style::floating(CARD, LINE_STRONG, 9.0))
        .into()
}

fn action(message: Message) -> Message {
    Message::MenuAction(Box::new(message))
}

fn item<'a>(
    glyph: &'static [u8],
    label: &'static str,
    color: Color,
    message: Message,
) -> Element<'a, Message> {
    let content = row![
        container(icon(glyph, 13.0, color)).center_x(AVATAR),
        text(label).size(11.5).font(MEDIUM),
    ]
    .spacing(9.0)
    .align_y(Center);
    button(content)
        .width(Fill)
        .padding([6.0, 8.0])
        .style(style::ghost(color))
        .on_press(action(message))
        .into()
}

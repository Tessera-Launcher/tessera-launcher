use iced::widget::{button, column, container, row, text};
use iced::{Center, Color, Element, Fill};

use super::common::{buttons, frame};
use crate::app::{Auth, Tessera};
use crate::message::Message;
use crate::theme::*;
use crate::ui::style;

pub(super) fn login(app: &Tessera) -> Element<'_, Message> {
    let hint = text("Нужен аккаунт Microsoft с лицензией Minecraft Java Edition.")
        .size(11.0)
        .color(TEXT_MUTED);
    let (body, confirm, message): (Element<'_, Message>, &str, Option<Message>) = match &app.auth {
        Auth::Idle => (
            column![
                text(if app.library.accounts.is_empty() {
                    "Войдите в аккаунт Microsoft, на котором куплен Minecraft."
                } else {
                    "Для другого аккаунта выберите его на странице Microsoft."
                })
                .size(12.0),
                hint,
            ]
            .spacing(6.0)
            .into(),
            "Войти",
            Some(Message::SignIn),
        ),
        Auth::Connecting => (
            text("Связываемся с Microsoft…").size(12.0).into(),
            "Войти",
            None,
        ),
        Auth::Code { code, url } => (
            column![
                text("Откройте страницу Microsoft и введите этот код:").size(12.0),
                container(text(code).size(24.0).font(BOLD))
                    .center_x(Fill)
                    .padding(10.0)
                    .style(style::boxed(INPUT, Color::TRANSPARENT, 8.0)),
                row![
                    text(url)
                        .size(11.0)
                        .font(MONO)
                        .color(TEXT_MUTED)
                        .width(Fill),
                    button(text("Скопировать код").size(11.0))
                        .padding([6.0, 10.0])
                        .style(style::filled(CARD, TEXT))
                        .on_press(Message::Copy(code.clone())),
                ]
                .spacing(8.0)
                .align_y(Center),
                hint,
            ]
            .spacing(10.0)
            .into(),
            "Открыть страницу",
            Some(Message::Browse(url.clone())),
        ),
        Auth::Error(error) => (
            column![
                text("Вход не выполнен").size(12.0).font(SEMIBOLD),
                text(error).size(11.5).color(DANGER),
                hint,
            ]
            .spacing(8.0)
            .into(),
            "Повторить",
            Some(Message::SignIn),
        ),
    };

    frame(
        "Вход через Microsoft",
        body,
        buttons(None, confirm, message),
    )
}

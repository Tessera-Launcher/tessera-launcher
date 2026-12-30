use iced::widget::{button, column, container, row, text};
use iced::{Center, Color, Element, Fill};

use super::common::{buttons, frame};
use crate::app::{Auth, Tessera};
use crate::message::Message;
use crate::theme::*;
use crate::ui::style;

pub(super) fn login(app: &Tessera) -> Element<'_, Message> {
    let hint = text(tr!(
        "Нужен аккаунт Microsoft с лицензией Minecraft Java Edition.",
        "You need a Microsoft account that owns Minecraft Java Edition."
    ))
    .size(11.0)
    .color(TEXT_MUTED);
    let (body, confirm, message): (Element<'_, Message>, &str, Option<Message>) = match &app.auth {
        Auth::Idle => (
            column![
                text(if app.library.accounts.is_empty() {
                    tr!(
                        "Войдите в аккаунт Microsoft, на котором куплен Minecraft.",
                        "Sign in to the Microsoft account that owns Minecraft."
                    )
                } else {
                    tr!(
                        "Для другого аккаунта выберите его на странице Microsoft.",
                        "For another account, pick it on the Microsoft page."
                    )
                })
                .size(12.0),
                hint,
            ]
            .spacing(6.0)
            .into(),
            tr!("Войти", "Sign in"),
            Some(Message::SignIn),
        ),
        Auth::Connecting => (
            text(tr!("Связываемся с Microsoft…", "Contacting Microsoft…"))
                .size(12.0)
                .into(),
            tr!("Войти", "Sign in"),
            None,
        ),
        Auth::Code { code, url } => (
            column![
                text(tr!(
                    "Откройте страницу Microsoft и введите этот код:",
                    "Open the Microsoft page and enter this code:"
                ))
                .size(12.0),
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
                    button(text(tr!("Скопировать код", "Copy code")).size(11.0))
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
            tr!("Открыть страницу", "Open page"),
            Some(Message::Browse(url.clone())),
        ),
        Auth::Error(error) => (
            column![
                text(tr!("Вход не выполнен", "Sign-in failed"))
                    .size(12.0)
                    .font(SEMIBOLD),
                text(error).size(11.5).color(DANGER),
                hint,
            ]
            .spacing(8.0)
            .into(),
            tr!("Повторить", "Retry"),
            Some(Message::SignIn),
        ),
    };

    frame(
        tr!("Вход через Microsoft", "Sign in with Microsoft"),
        body,
        buttons(None, confirm, message),
    )
}

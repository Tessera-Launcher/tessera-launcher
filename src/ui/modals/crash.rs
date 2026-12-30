use iced::widget::{Space, button, column, container, row, text};
use iced::{Center, Element, Fill};

use super::common::frame;
use crate::app::Tessera;
use crate::message::Message;
use crate::theme::*;
use crate::ui::style;
use crate::ui::widgets::scroll;

pub(super) fn crash<'a>(
    app: &'a Tessera,
    build: u64,
    title: &'a str,
    reason: &'a str,
) -> Element<'a, Message> {
    let log: Vec<&str> = app
        .logs
        .get(&build)
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect();
    let name = app.build(build).map_or("", |b| b.name.as_str());
    let body = column![
        text(name).size(11.0).color(TEXT_MUTED),
        container(scroll(text(reason).size(12.0).width(Fill))).max_height(180.0),
    ]
    .spacing(8.0);
    let secondary = |label: &'static str, message: Message| {
        button(text(label).size(11.5).font(MEDIUM))
            .padding([8.0, 12.0])
            .style(style::filled(CARD, TEXT))
            .on_press(message)
    };
    let footer = row![
        secondary(
            tr!("Скопировать лог", "Copy log"),
            Message::Copy(log.join("\n"))
        ),
        Space::new().width(Fill),
        secondary(tr!("Закрыть", "Close"), Message::CloseModal),
        button(
            text(tr!("Открыть логи", "Open logs"))
                .size(11.5)
                .font(SEMIBOLD)
        )
        .padding([8.0, 12.0])
        .style(style::primary)
        .on_press(Message::ShowLogs(build)),
    ]
    .spacing(8.0)
    .align_y(Center);
    frame(title, body.into(), footer.into())
}

use iced::widget::{column, container, text};
use iced::{Element, Fill};

use crate::app::Tessera;
use crate::data::Profile;
use crate::message::Message;
use crate::theme::colors;
use crate::theme::{spacing, typography};
use crate::ui::components::common::boxed;

pub fn view<'a>(app: &'a Tessera, profile: &'a Profile) -> Element<'a, Message> {
    let mut lines = column![].spacing(6.0);
    let mut empty = true;

    for (_, line) in app.logs.iter().filter(|(id, _)| *id == profile.id) {
        empty = false;
        lines = lines.push(
            text(line)
                .size(11.0)
                .font(typography::MONO)
                .color(colors::TEXT_SECONDARY),
        );
    }

    if empty {
        lines = lines.push(
            text("Пока пусто. Запустите игру, и здесь появятся записи.")
                .size(12.0)
                .color(colors::TEXT_MUTED),
        );
    }

    container(lines)
        .width(Fill)
        .padding(16.0)
        .style(boxed(
            colors::CARD,
            colors::CARD_BORDER,
            spacing::RADIUS_CARD,
        ))
        .into()
}

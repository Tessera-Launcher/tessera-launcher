//! Пока только показывает настройки; меняются они через шестерёнку.

use iced::widget::{button, column, container, row, text};
use iced::{Element, Fill};

use crate::data::Profile;
use crate::message::Message;
use crate::theme::colors;
use crate::theme::{spacing, typography};
use crate::ui::components::common::{boxed, outline};

pub fn view(profile: &Profile) -> Element<'_, Message> {
    let line = |label: &'static str, value: String| {
        row![
            text(label)
                .size(12.0)
                .color(colors::TEXT_MUTED)
                .width(160.0),
            text(value).size(12.0).font(typography::MONO),
        ]
    };

    let content = column![
        text("Среда и JVM").size(14.0).font(typography::SEMIBOLD),
        line("Java", profile.java.to_string()),
        line("Память для игры", format!("{:.1} GB", profile.memory)),
        button(text("Изменить").size(11.5).font(typography::MEDIUM))
            .padding([7.0, 12.0])
            .style(outline(colors::TEXT_PRIMARY, colors::CARD_BORDER))
            .on_press(Message::OpenSettings),
    ]
    .spacing(12.0);

    container(content)
        .width(Fill)
        .padding(16.0)
        .style(boxed(
            colors::CARD,
            colors::CARD_BORDER,
            spacing::RADIUS_CARD,
        ))
        .into()
}

use iced::widget::{Space, button, column, container, pick_list, row, slider, text, text_input};
use iced::{Center, Element, Fill};

use crate::app::{SettingsDraft, Tessera};
use crate::data::{self, Profile};
use crate::message::Message;
use crate::theme::colors;
use crate::theme::typography;
use crate::ui::components::common::{boxed, ghost, icon, outline, primary};
use crate::ui::icons;
use crate::ui::pages::home::{input_style, menu_style, pick_style};

fn field<'a>(label: String, control: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    column![
        text(label)
            .size(11.5)
            .font(typography::MEDIUM)
            .color(colors::TEXT_SECONDARY),
        control.into(),
    ]
    .spacing(6.0)
    .into()
}

pub fn view<'a>(
    app: &'a Tessera,
    profile: &'a Profile,
    draft: &'a SettingsDraft,
) -> Element<'a, Message> {
    let locked = app.is_locked();

    let close = button(icon(icons::X, 15.0, colors::TEXT_MUTED))
        .padding(6.0)
        .style(ghost(colors::TEXT_MUTED, 8.0))
        .on_press(Message::CloseSettings);

    let head = row![
        column![
            text("Настройки сборки")
                .size(15.0)
                .font(typography::SEMIBOLD),
            text(format!(
                "Minecraft {} · {}",
                profile.mc,
                profile.loader.label()
            ))
            .size(11.5)
            .color(colors::TEXT_MUTED),
        ]
        .spacing(3.0),
        Space::new().width(Fill),
        close,
    ];

    let name = text_input("Название", &draft.name)
        .on_input(Message::DraftName)
        .on_submit(Message::SaveSettings)
        .size(12.5)
        .padding(10.0)
        .style(input_style);

    let mut body = column![head, field("Название сборки".into(), name)].spacing(14.0);

    let versions: Vec<String> = data::loader_versions(profile.loader, profile.mc)
        .iter()
        .map(|v| v.to_string())
        .collect();

    if locked {
        body = body.push(
            text("Пока игра запущена, можно менять только название.")
                .size(11.5)
                .color(colors::WARNING),
        );
    } else {
        if !versions.is_empty() {
            body = body.push(field(
                format!("Версия {}", profile.loader.label()),
                pick_list(
                    versions,
                    Some(draft.loader_version.clone()),
                    Message::DraftVersion,
                )
                .width(Fill)
                .text_size(12.5)
                .padding(10.0)
                .style(pick_style)
                .menu_style(menu_style),
            ));
        }
        body = body.push(field(
            format!("Память для игры: {:.1} GB", draft.memory),
            slider(2.0..=24.0, draft.memory, Message::DraftMemory).step(0.5_f32),
        ));
        body = body.push(field(
            "Java".into(),
            pick_list(data::JAVAS, Some(draft.java), Message::DraftJava)
                .width(Fill)
                .text_size(12.5)
                .padding(10.0)
                .style(pick_style)
                .menu_style(menu_style),
        ));
    }

    let can_save = !draft.name.trim().is_empty();
    let buttons = row![
        Space::new().width(Fill),
        button(text("Отмена").size(12.0).font(typography::MEDIUM))
            .padding([9.0, 14.0])
            .style(outline(colors::TEXT_SECONDARY, colors::CARD_BORDER))
            .on_press(Message::CloseSettings),
        button(text("Сохранить").size(12.0).font(typography::SEMIBOLD))
            .padding([9.0, 16.0])
            .style(primary)
            .on_press_maybe(can_save.then_some(Message::SaveSettings)),
    ]
    .spacing(8.0)
    .align_y(Center);

    container(body.push(buttons))
        .width(440.0)
        .padding(20.0)
        .style(boxed(colors::ELEVATED, colors::BORDER_HOVER, 16.0))
        .into()
}

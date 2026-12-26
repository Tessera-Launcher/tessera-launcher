use iced::widget::{Space, button, column, container, row, text};
use iced::{Center, Element, Fill, Length};

use crate::app::{Launch, Tessera};
use crate::data::{Loader, Profile};
use crate::message::Message;
use crate::theme::colors::{self, alpha};
use crate::theme::{spacing, typography};
use crate::ui::components::common::{
    fill_rounded, icon, icon_button, loader_icon, plural_mods, primary,
};
use crate::ui::icons;

pub fn view<'a>(app: &'a Tessera, profile: &'a Profile) -> Element<'a, Message> {
    let version = if profile.loader == Loader::Vanilla {
        format!("{} · Vanilla", profile.mc)
    } else {
        format!(
            "{} · {} {}",
            profile.mc,
            profile.loader.label(),
            profile.loader_version
        )
    };

    let chip = container(
        row![
            icon(loader_icon(profile.loader), 12.0, colors::TEXT_SECONDARY),
            text(version)
                .size(11.0)
                .font(typography::MONO)
                .color(colors::TEXT_SECONDARY),
        ]
        .spacing(6.0)
        .align_y(Center),
    )
    .padding([6.0, 8.0])
    .style(fill_rounded(alpha(iced::Color::WHITE, 0.04), 8.0));

    let count = profile.installed.len();
    let disabled = profile.installed.iter().filter(|i| !i.enabled).count();
    let mut summary = format!("{count} {}", plural_mods(count));
    if disabled > 0 {
        summary.push_str(&format!(" · отключено {disabled}"));
    }

    let mut meta = row![text(summary).size(12.0).color(colors::TEXT_MUTED)].spacing(16.0);
    if let Some(last) = profile.last_launch {
        meta = meta.push(
            text(format!("Последний запуск: {last}"))
                .size(12.0)
                .color(colors::TEXT_MUTED),
        );
    }

    let info = column![
        row![
            text(&profile.name).size(22.0).font(typography::SEMIBOLD),
            chip,
        ]
        .spacing(10.0)
        .align_y(Center),
        meta,
    ]
    .spacing(8.0);

    let actions = row![
        icon_button(
            icons::FOLDER_OPEN,
            38.0,
            Message::Notice("Открытие папки игры пока не подключено"),
        ),
        icon_button(icons::SETTINGS, 38.0, Message::OpenSettings),
        icon_button(
            icons::HISTORY,
            38.0,
            Message::SubTab(crate::data::SubTab::Logs),
        ),
        play_button(app, profile),
    ]
    .spacing(6.0)
    .align_y(Center);

    let mut content =
        column![row![info, Space::new().width(Fill), actions].align_y(Center)].spacing(12.0);

    if let Launch::Starting {
        profile: id,
        progress,
    } = app.launch
    {
        if id == profile.id {
            content = content.push(progress_rail(progress));
        }
    }

    container(content)
        .width(Fill)
        .padding([16.0, spacing::PAGE])
        .into()
}

fn play_button<'a>(app: &'a Tessera, profile: &'a Profile) -> Element<'a, Message> {
    let (label, data, message) = match app.launch {
        Launch::Starting { profile: id, .. } if id == profile.id => {
            ("Запуск…", icons::REFRESH_CW, None)
        }
        Launch::Running { profile: id } if id == profile.id => {
            ("Остановить", icons::SQUARE, Some(Message::PlayPressed))
        }
        _ => ("Играть", icons::PLAY, Some(Message::PlayPressed)),
    };

    button(
        row![
            container(icon(data, 14.0, colors::ACCENT_INK))
                .center_x(28.0)
                .center_y(28.0)
                .style(fill_rounded(alpha(iced::Color::BLACK, 0.1), 8.0)),
            text(label).size(13.5).font(typography::SEMIBOLD),
        ]
        .spacing(10.0)
        .align_y(Center),
    )
    .width(184.0)
    .height(40.0)
    .padding([6.0, 12.0])
    .style(primary)
    .on_press_maybe(message)
    .into()
}

fn progress_rail<'a>(progress: f32) -> Element<'a, Message> {
    // FillPortion не должен быть нулевым, поэтому ограничиваем 1..=99.
    let done = (progress as u16).clamp(1, 99);

    let bar = row![
        container(Space::new())
            .width(Length::FillPortion(done))
            .height(5.0)
            .style(fill_rounded(colors::ACCENT, 3.0)),
        container(Space::new())
            .width(Length::FillPortion(100 - done))
            .height(5.0)
            .style(fill_rounded(alpha(iced::Color::WHITE, 0.07), 3.0)),
    ];

    row![
        text("Подготовка").size(11.0).color(colors::TEXT_SECONDARY),
        container(bar).width(Fill),
        button(text("Отмена").size(11.0))
            .padding(2.0)
            .style(button::text)
            .on_press(Message::CancelLaunch),
    ]
    .spacing(12.0)
    .align_y(Center)
    .into()
}

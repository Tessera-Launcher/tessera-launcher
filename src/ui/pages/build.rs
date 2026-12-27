//! Открытая сборка: шапка, вкладки и их содержимое.

use iced::widget::{Space, button, column, container, progress_bar, row, scrollable, text};
use iced::{Center, Color, Element, Fill};

use crate::app::{Tessera, now};
use crate::message::{Message, Tab};
use crate::model::{Build, java_major};
use crate::theme::*;
use crate::ui::pages::content;
use crate::ui::widgets::{badge, cube, empty, icon_button, labelled, line};
use crate::ui::{icons, style};

pub const PAD: f32 = 22.0;

pub fn view<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let play: Element<'a, Message> = match &app.run {
        Some(run) if run.request.build == build.id => {
            let label = if run.pid.is_some() {
                labelled(icons::STOP, "Остановить", PRIMARY_INK)
            } else {
                labelled(icons::REFRESH_CW, "Запуск…", PRIMARY_INK)
            };
            button(container(label).center_x(Fill))
                .width(108.0)
                .padding([8.0, 0.0])
                .style(style::primary)
                .on_press_maybe(run.pid.map(|_| Message::Stop))
                .into()
        }
        _ => button(container(labelled(icons::PLAY, "Играть", PRIMARY_INK)).center_x(Fill))
            .width(92.0)
            .padding([8.0, 0.0])
            .style(style::primary)
            .on_press(Message::Play(build.id))
            .into(),
    };

    let header = row![
        cube(36.0),
        text(&build.name).size(18.0).font(BOLD),
        badge(build.version_line()),
        Space::new().width(Fill),
        play,
        icon_button(icons::FOLDER, 30.0, Message::OpenFolder(build.id)),
        icon_button(icons::SETTINGS, 30.0, Message::EditBuild(build.id)),
        icon_button(icons::HISTORY, 30.0, Message::BuildTab(Tab::Logs)),
    ]
    .spacing(8.0)
    .align_y(Center);

    let tabs = row![
        tab(app, Tab::Overview, "Обзор", None),
        tab(app, Tab::Content, "Контент", Some(build.mods.len())),
        tab(app, Tab::Runtime, "Среда и JVM", None),
        tab(app, Tab::Logs, "Логи", None),
    ]
    .spacing(6.0);

    let mut top = column![header].spacing(10.0);
    if let Some(run) = &app.run
        && run.request.build == build.id
        && run.pid.is_none()
    {
        let percent = run
            .progress
            .map(|p| format!(" {:.0}%", p * 100.0))
            .unwrap_or_default();
        top = top.push(
            row![
                text(format!("{}{percent}", run.stage))
                    .size(11.0)
                    .color(TEXT_SECONDARY)
                    .width(220.0),
                progress_bar(0.0..=1.0, run.progress.unwrap_or(0.0))
                    .girth(4.0)
                    .style(|_| progress_bar::Style {
                        background: BADGE.into(),
                        bar: PRIMARY.into(),
                        border: iced::border::rounded(2.0),
                    }),
            ]
            .spacing(10.0)
            .align_y(Center),
        );
    }
    top = top.push(column![tabs, line()]);

    let page = match app.tab {
        Tab::Overview => overview(app, build),
        Tab::Content => content::view(app, build),
        Tab::Runtime => runtime(build),
        Tab::Logs => logs(app, build),
    };

    column![
        container(top).padding(iced::Padding {
            top: 14.0,
            right: PAD,
            bottom: 0.0,
            left: PAD,
        }),
        scrollable(container(page).width(Fill).padding(iced::Padding {
            top: 12.0,
            right: PAD,
            bottom: PAD,
            left: PAD,
        }))
        .height(Fill),
    ]
    .into()
}

fn tab<'a>(
    app: &'a Tessera,
    value: Tab,
    label: &'a str,
    count: Option<usize>,
) -> Element<'a, Message> {
    let active = app.tab == value;
    let color = if active { TEXT } else { TEXT_SECONDARY };
    let mut content = row![text(label).size(12.0).font(MEDIUM).color(color)]
        .spacing(7.0)
        .align_y(Center);
    if let Some(count) = count {
        content = content.push(badge(count.to_string()));
    }
    let underline = if active { TEXT } else { Color::TRANSPARENT };

    column![
        button(content)
            .height(31.0)
            .padding([7.0, 9.0])
            .style(style::ghost(color))
            .on_press(Message::BuildTab(value)),
        container(Space::new())
            .width(Fill)
            .height(2.0)
            .style(style::solid(underline)),
    ]
    .width(iced::Shrink)
    .into()
}

fn ago(time: Option<u64>) -> String {
    let Some(time) = time else {
        return "ещё не запускалась".into();
    };
    match now().saturating_sub(time) {
        0..60 => "только что".into(),
        s @ 60..3600 => format!("{} мин назад", s / 60),
        s @ 3600..86400 => format!("{} ч назад", s / 3600),
        s => format!("{} дн. назад", s / 86400),
    }
}

fn card<'a>(rows: Vec<(&'a str, String)>) -> Element<'a, Message> {
    let mut list = column![].spacing(12.0);
    for (label, value) in rows {
        list = list.push(row![
            text(label).size(12.0).color(TEXT_MUTED).width(180.0),
            text(value).size(12.0).font(MONO),
        ]);
    }
    container(list)
        .width(Fill)
        .padding(18.0)
        .style(style::boxed(CARD, Color::TRANSPARENT, 10.0))
        .into()
}

fn overview<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let enabled = build.mods.iter().filter(|m| m.enabled).count();
    let state = if app.is_running(build.id) {
        "выполняется"
    } else {
        "не запущена"
    };
    card(vec![
        ("Minecraft", build.mc.clone()),
        ("Загрузчик", build.version_line()),
        ("Группа", build.group.clone()),
        (
            "Моды",
            format!("{enabled} включено из {}", build.mods.len()),
        ),
        ("Последний запуск", ago(build.last_launch)),
        ("Состояние", state.into()),
    ])
}

fn runtime<'a>(build: &'a Build) -> Element<'a, Message> {
    column![
        card(vec![
            ("Java", format!("Temurin {}", java_major(&build.mc))),
            ("Сборщик мусора", build.gc.label().into()),
            ("Память (Xmx)", format!("{} GB", build.memory_gb)),
        ]),
        text("Java нужной версии скачивается автоматически при первом запуске.")
            .size(11.5)
            .color(TEXT_MUTED),
        button(text("Изменить").size(11.5).font(SEMIBOLD))
            .padding([8.0, 14.0])
            .style(style::filled(CARD, TEXT))
            .on_press(Message::EditBuild(build.id)),
    ]
    .spacing(12.0)
    .into()
}

fn logs<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let Some(lines) = app.logs.get(&build.id).filter(|l| !l.is_empty()) else {
        return empty(
            "Пока пусто",
            "Запустите игру, и здесь появится её вывод.",
            None,
        );
    };
    let mut all = String::new();
    let mut list = column![].spacing(3.0);
    for entry in lines {
        all.push_str(entry);
        all.push('\n');
        list = list.push(text(entry).size(11.0).font(MONO).color(TEXT_SECONDARY));
    }
    column![
        button(labelled(icons::COPY, "Скопировать лог", TEXT))
            .padding([7.0, 12.0])
            .style(style::filled(CARD, TEXT))
            .on_press(Message::Copy(all)),
        container(list)
            .width(Fill)
            .padding(14.0)
            .style(style::boxed(CARD, Color::TRANSPARENT, 10.0)),
    ]
    .spacing(10.0)
    .into()
}

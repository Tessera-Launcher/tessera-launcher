use iced::widget::{Space, button, column, container, progress_bar, row, text};
use iced::{Center, Color, Element, Fill};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::backend::java;
use crate::message::{Message, Tab};
use crate::model::Build;
use crate::theme::*;
use crate::ui::pages::{content, overview};
use crate::ui::widgets::scroll;
use crate::ui::widgets::{badge, hover, icon_button, labelled, line, mix, pack_tile};
use crate::ui::{icons, style};

pub const PAD: f32 = 22.0;

pub fn view<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let play: Element<'a, Message> = match &app.run {
        Some(run) if run.request.build == build.id => {
            let label = if run.pid.is_some() {
                labelled(icons::STOP, tr!("Остановить", "Stop"), PRIMARY_INK)
            } else {
                labelled(icons::X, tr!("Отменить", "Cancel"), PRIMARY_INK)
            };
            button(container(label).center_x(Fill))
                .width(108.0)
                .padding([9.0, 0.0])
                .style(style::primary)
                .on_press_maybe((!run.stopping || run.pid.is_some()).then_some(Message::Stop))
                .into()
        }
        _ => button(
            container(labelled(icons::PLAY, tr!("Играть", "Play"), PRIMARY_INK)).center_x(Fill),
        )
        .width(92.0)
        .padding([9.0, 0.0])
        .style(style::primary)
        .on_press(Message::Play(build.id))
        .into(),
    };

    let header = row![
        row![
            pack_tile(build),
            text(&build.name).size(18.0).font(BOLD),
            container(
                text(build.version_line())
                    .size(10.5)
                    .font(MONO)
                    .color(TEXT_SECONDARY),
            )
            .padding([3.0, 8.0])
            .style(style::boxed(CARD, Color::TRANSPARENT, 5.0)),
        ]
        .spacing(11.0)
        .align_y(Center),
        Space::new().width(Fill),
        play,
        icon_button(icons::FOLDER, 30.0, Message::OpenFolder(build.id)),
        icon_button(icons::SETTINGS, 30.0, Message::EditBuild(build.id)),
        icon_button(icons::HISTORY, 30.0, Message::BuildTab(Tab::Logs)),
    ]
    .spacing(6.0)
    .align_y(Center);

    let tabs = row![
        tab(app, Tab::Overview, tr!("Обзор", "Overview"), None),
        tab(
            app,
            Tab::Content,
            tr!("Контент", "Content"),
            Some(build.mods.len())
        ),
        tab(app, Tab::Runtime, tr!("Среда и JVM", "Java & JVM"), None),
        tab(app, Tab::Logs, tr!("Логи", "Logs"), None),
    ]
    .spacing(18.0);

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

    let body: Element<'a, Message> = match app.tab {
        Tab::Overview => container(overview::view(app, build))
            .padding(padding(12.0))
            .height(Fill)
            .into(),
        Tab::Logs => container(logs(app, build))
            .padding(padding(12.0))
            .height(Fill)
            .into(),
        Tab::Content => container(content::view(app, build))
            .padding(padding(12.0))
            .height(Fill)
            .into(),
        Tab::Runtime => scrolled(runtime(app, build)),
    };

    column![
        container(top).padding(iced::Padding {
            top: 12.0,
            right: PAD,
            bottom: 0.0,
            left: PAD,
        }),
        body,
    ]
    .into()
}

fn padding(top: f32) -> iced::Padding {
    iced::Padding {
        top,
        right: PAD,
        bottom: 14.0,
        left: PAD,
    }
}

fn scrolled<'a>(page: Element<'a, Message>) -> Element<'a, Message> {
    scroll(container(page).width(Fill).padding(padding(12.0)))
        .height(Fill)
        .into()
}

fn tab<'a>(
    app: &'a Tessera,
    value: Tab,
    label: &'static str,
    count: Option<usize>,
) -> Element<'a, Message> {
    let active = app.tab == value;
    let key = Anim::MainTab(label);
    let color = if active {
        TEXT
    } else {
        mix(TEXT_SECONDARY, TEXT, app.anims.value(&key))
    };
    let mut content = row![text(label).size(12.0).font(MEDIUM).color(color)]
        .spacing(6.0)
        .align_y(Center);
    if let Some(count) = count {
        content = content.push(badge(count.to_string()));
    }
    let underline = if active { PRIMARY } else { Color::TRANSPARENT };
    let button = button(content)
        .height(29.0)
        .padding([6.0, 2.0])
        .style(move |_, _| button::Style {
            text_color: color,
            ..Default::default()
        })
        .on_press(Message::BuildTab(value));

    column![
        hover(key, button),
        container(Space::new())
            .width(Fill)
            .height(2.0)
            .style(style::solid(underline)),
    ]
    .width(iced::Shrink)
    .into()
}

fn env_card<'a>(
    title: &'a str,
    kicker: &'a str,
    value: String,
    note: String,
    action: Option<(&'a str, Message)>,
) -> Element<'a, Message> {
    let mut content = column![
        overview::title(title, kicker),
        text(value).size(14.0).font(BOLD),
        text(note).size(10.5).font(MONO).color(TEXT_SECONDARY),
    ]
    .spacing(10.0);
    if let Some((label, message)) = action {
        content = content.push(
            button(text(label).size(11.5).font(MEDIUM))
                .padding([7.0, 11.0])
                .style(style::filled(CARD, TEXT))
                .on_press(message),
        );
    }
    container(content)
        .width(Fill)
        .height(132.0)
        .padding(14.0)
        .style(style::boxed(CARD, Color::TRANSPARENT, 10.0))
        .into()
}

fn runtime<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let flags: Vec<String> = build
        .gc
        .jvm_flags()
        .iter()
        .map(|f| format!("-XX:{f}"))
        .collect();
    let edit = |label| Some((label, Message::EditBuild(build.id)));
    let major = java::required(&build.mc);
    let source = if app.java.system.contains_key(&major) {
        tr!("Найдена на этом компьютере", "Found on this computer")
    } else if app.java.managed.contains(&major) {
        tr!("Установлена лаунчером", "Installed by the launcher")
    } else {
        tr!(
            "Не найдена, скачается при запуске (Temurin)",
            "Not found, will download at launch (Temurin)"
        )
    };
    column![
        row![
            env_card(
                "Java Runtime",
                "AUTO",
                format!("Java {major} ({})", build.gc.label()),
                source.into(),
                edit(tr!("Изменить Java", "Change Java")),
            ),
            env_card(
                tr!("Выделенная память", "Allocated memory"),
                "XMX",
                format!("{} GB Xmx / 512 MB Xms", app.memory.clamp(build.memory_gb)),
                match app.memory.total {
                    Some(total) => trf!(
                        "В компьютере {total} GB памяти",
                        "This computer has {total} GB of memory"
                    ),
                    None => tr!("Меняется в настройках сборки", "Set in the build settings").into(),
                },
                edit(tr!("Настроить память", "Adjust memory")),
            ),
        ]
        .spacing(12.0),
        row![
            env_card(
                tr!("Аргументы JVM", "JVM arguments"),
                "FLAGS",
                flags.join(" "),
                tr!("Пресет: Стандарт", "Preset: Default").into(),
                None,
            ),
            env_card(
                tr!("Окно игры", "Game window"),
                "DISPLAY",
                tr!("По настройкам Minecraft", "Follows Minecraft settings").into(),
                tr!(
                    "Лаунчер не меняет размер и режим окна",
                    "The launcher doesn't change window size or mode"
                )
                .into(),
                None,
            ),
        ]
        .spacing(12.0),
    ]
    .spacing(12.0)
    .into()
}

fn logs<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let mut list = column![].spacing(5.0);
    let mut all = String::new();
    for entry in app.logs.get(&build.id).into_iter().flatten() {
        all.push_str(entry);
        all.push('\n');
        let color = if entry.starts_with("[Tessera] Игра запущена")
            || entry.starts_with("[Tessera] Game started")
        {
            PRIMARY
        } else {
            TEXT_SECONDARY
        };
        list = list.push(text(entry).size(10.5).font(MONO).color(color));
    }
    let empty = all.is_empty();
    if empty {
        list = list.push(
            text(tr!(
                "Запустите игру, и здесь появится её вывод.",
                "Start the game and its output will appear here."
            ))
            .size(10.5)
            .font(MONO)
            .color(TEXT_MUTED),
        );
    }

    let mut content = column![scroll(list).width(Fill).height(Fill).anchor_bottom()].spacing(8.0);
    if !empty {
        content = content.push(
            button(labelled(
                icons::COPY,
                tr!("Скопировать лог", "Copy log"),
                TEXT,
            ))
            .padding([6.0, 10.0])
            .style(style::filled(CARD, TEXT))
            .on_press(Message::Copy(all)),
        );
    }
    container(content)
        .width(Fill)
        .height(Fill)
        .padding(14.0)
        .style(style::boxed(INSET, LINE, 10.0))
        .into()
}

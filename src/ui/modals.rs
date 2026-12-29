use iced::mouse::Interaction;
use iced::widget::{
    Space, button, column, container, mouse_area, pick_list, row, slider, text, text_input,
};
use iced::{Bottom, Center, Color, Element, Fill, Length};

use crate::app::{Auth, Avatar, Form, Modal, Tessera};
use crate::message::{Field, Message};
use crate::model::{Gc, Loader, java_major};
use crate::theme::*;
use crate::ui::widgets::{
    avatar_handle, badge, cube, emblem_tile, icon_button, line, picture_tile, scroll,
};
use crate::ui::{icons, style};

const WIDTH: f32 = 460.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Java(u8, Gc);

impl std::fmt::Display for Java {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Java {} ({})", self.0, self.1.label())
    }
}

pub fn view<'a>(app: &'a Tessera, modal: &'a Modal) -> Element<'a, Message> {
    match modal {
        Modal::Build(form) => build(app, form),
        Modal::Group(name) => group(name),
        Modal::Server { address, build } => server(app, address, *build),
        Modal::Login => login(app),
        Modal::Import(path) => import(path),
        Modal::Export {
            path,
            settings,
            worlds,
            ..
        } => export(app, path, *settings, *worlds),
        Modal::Crash {
            build,
            title,
            reason,
        } => crash(app, *build, title, reason),
    }
}

fn crash<'a>(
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
        secondary("Скопировать лог", Message::Copy(log.join("\n"))),
        Space::new().width(Fill),
        secondary("Закрыть", Message::CloseModal),
        button(text("Открыть логи").size(11.5).font(SEMIBOLD))
            .padding([8.0, 12.0])
            .style(style::primary)
            .on_press(Message::ShowLogs(build)),
    ]
    .spacing(8.0)
    .align_y(Center);
    frame(title, body.into(), footer.into())
}

fn export<'a>(
    app: &'a Tessera,
    path: &'a str,
    settings: bool,
    worlds: bool,
) -> Element<'a, Message> {
    let option = |label: &'static str, on: bool, change: fn(bool) -> Message| {
        row![
            button(text(if on { "✓" } else { "" }).size(11.0).center())
                .width(20.0)
                .height(20.0)
                .padding(0)
                .style(move |_, _| button::Style {
                    background: Some(if on { HOVER } else { INPUT }.into()),
                    text_color: TEXT,
                    border: iced::Border {
                        color: TEXT_MUTED,
                        width: 1.0,
                        radius: 5.0.into(),
                    },
                    ..Default::default()
                })
                .on_press(change(!on)),
            text(label).size(12.0),
        ]
        .spacing(9.0)
        .align_y(Center)
    };
    let body = column![
        field(
            "Куда сохранить",
            row![
                input("путь к файлу .mrpack", path, Message::ExportPath, Message::Export),
                button(text("Обзор…").size(11.5).font(MEDIUM))
                    .padding([9.0, 12.0])
                    .style(style::filled(CARD, TEXT))
                    .on_press(Message::PickExport),
            ]
            .spacing(8.0),
        ),
        option(
            "Настройки игры и модов",
            settings,
            Message::ExportSettings
        ),
        option("Миры", worlds, Message::ExportWorlds),
        text("Файлы с Modrinth добавятся ссылками, остальные попадут в архив целиком. Выключенные моды не экспортируются.")
            .size(10.5)
            .color(TEXT_MUTED),
    ]
    .spacing(12.0);
    let ready = !app.exporting && !path.trim().is_empty();
    let label = if app.exporting {
        "Собираем…"
    } else {
        "Экспортировать"
    };
    frame(
        "Экспорт сборки",
        body.into(),
        buttons(None, label, ready.then_some(Message::Export)),
    )
}

fn import(path: &str) -> Element<'_, Message> {
    let action = |label: &'static str, message: Option<Message>| {
        button(text(label).size(12.0).font(SEMIBOLD))
            .padding([8.0, 14.0])
            .style(style::primary)
            .on_press_maybe(message)
    };
    let body = column![
        action("Выбрать файл…", Some(Message::PickPack)),
        text("или перетащите .mrpack в окно лаунчера, или вставьте путь")
            .size(11.0)
            .color(TEXT_MUTED),
        text_input("путь к файлу .mrpack", path)
            .on_input(Message::ImportPath)
            .on_submit(Message::ImportFile)
            .size(12.0)
            .padding([9.0, 10.0])
            .style(style::input),
    ]
    .spacing(12.0);
    let footer = row![
        Space::new().width(Fill),
        button(text("Отмена").size(12.0).font(MEDIUM))
            .padding([8.0, 14.0])
            .style(style::chip(false))
            .on_press(Message::CloseModal),
        action(
            "Импортировать",
            (!path.trim().is_empty()).then_some(Message::ImportFile)
        ),
    ]
    .spacing(8.0);
    frame("Импорт сборки", body.into(), footer.into())
}

fn frame<'a>(
    title: &'a str,
    body: Element<'a, Message>,
    footer: Element<'a, Message>,
) -> Element<'a, Message> {
    let header = row![
        cube(28.0),
        text(title).size(14.0).font(BOLD).width(Fill),
        icon_button(icons::X, 26.0, Message::CloseModal),
    ]
    .spacing(10.0)
    .align_y(Center);

    container(column![
        container(header).padding([13.0, 16.0]),
        line(),
        container(body).padding(16.0),
        line(),
        container(footer).padding([12.0, 16.0]),
    ])
    .width(WIDTH)
    .style(style::floating(MODAL, LINE, 12.0))
    .into()
}

fn field<'a>(label: &'a str, control: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    column![text(label).size(11.0).color(TEXT_SECONDARY), control.into(),]
        .spacing(6.0)
        .width(Fill)
        .into()
}

fn input<'a>(
    placeholder: &str,
    value: &str,
    change: impl Fn(String) -> Message + 'a,
    submit: Message,
) -> Element<'a, Message> {
    text_input(placeholder, value)
        .on_input(change)
        .on_submit(submit)
        .size(12.0)
        .padding(9.0)
        .style(style::input)
        .into()
}

fn choice<'a>(
    options: &'a [String],
    selected: &str,
    change: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let selected = (!selected.is_empty()).then(|| selected.to_string());
    pick_list(options, selected, change)
        .width(Fill)
        .text_size(12.0)
        .padding(9.0)
        .menu_height(Length::Fixed(220.0))
        .style(style::select)
        .menu_style(style::options)
        .into()
}

fn buttons<'a>(
    left: Option<Element<'a, Message>>,
    confirm: &'a str,
    message: Option<Message>,
) -> Element<'a, Message> {
    let mut content = row![].spacing(8.0).align_y(Center);
    if let Some(left) = left {
        content = content.push(left);
    }
    content
        .push(Space::new().width(Fill))
        .push(
            button(text("Отмена").size(11.5).font(MEDIUM))
                .padding([8.0, 12.0])
                .style(style::filled(CARD, TEXT))
                .on_press(Message::CloseModal),
        )
        .push(
            button(text(confirm).size(11.5).font(SEMIBOLD))
                .padding([8.0, 12.0])
                .style(style::primary)
                .on_press_maybe(message),
        )
        .into()
}

fn build<'a>(app: &'a Tessera, form: &'a Form) -> Element<'a, Message> {
    let locked = form
        .id
        .is_some_and(|id| app.is_running(id) || app.is_installing(id));

    let mut loaders = row![].spacing(6.0);
    for loader in Loader::ALL {
        loaders = loaders.push(
            button(container(text(loader.label()).size(11.5).font(MEDIUM)).center_x(Fill))
                .width(Fill)
                .padding([8.0, 0.0])
                .style(style::chip(form.loader == loader))
                .on_press_maybe((!locked).then_some(Message::Form(Field::Loader(loader)))),
        );
    }

    let version: Element<'a, Message> = if form.loader == Loader::Vanilla {
        input(
            "не нужна",
            "",
            |_| Message::Form(Field::LoaderVersion(String::new())),
            Message::SaveBuild,
        )
    } else {
        match app.versions.of(form.loader, &form.mc) {
            Some(list) if !list.is_empty() => choice(list, &form.loader_version, |v| {
                Message::Form(Field::LoaderVersion(v))
            }),
            _ => input(
                "версия загрузчика",
                &form.loader_version,
                |v| Message::Form(Field::LoaderVersion(v)),
                Message::SaveBuild,
            ),
        }
    };

    let loader_key = (form.loader, form.mc.clone());
    let failed = (app.versions.game.is_empty() && app.versions.game_error.is_some())
        || (form.loader != Loader::Vanilla
            && app.versions.of(form.loader, &form.mc).is_none()
            && app.versions.errors.contains_key(&loader_key))
        || app.versions.unsupported.contains_key(&form.loader);
    let waiting = app.versions.game.is_empty()
        || (form.loader != Loader::Vanilla && app.versions.games(form.loader).is_empty())
        || (form.loader != Loader::Vanilla
            && form.loader_version.is_empty()
            && app.versions.of(form.loader, &form.mc).is_none());

    let minecraft = if app.versions.game.is_empty() {
        input(
            "например 1.21.4",
            &form.mc,
            |v| Message::Form(Field::Minecraft(v)),
            Message::SaveBuild,
        )
    } else {
        choice(app.versions.games(form.loader), &form.mc, |v| {
            Message::Form(Field::Minecraft(v))
        })
    };

    let major = java_major(&form.mc);
    let mut javas = vec![Java(major, Gc::G1)];
    if major >= 17 {
        javas.push(Java(major, Gc::Z));
    }

    let hint = match app.memory.total {
        Some(total) => format!(
            "В компьютере {total} GB · советуем {} GB",
            app.memory.recommended()
        ),
        None => "Объём памяти компьютера определить не удалось".into(),
    };
    let memory = column![
        row![
            text("Выделенная память (Xmx)")
                .size(11.0)
                .color(TEXT_SECONDARY)
                .width(Fill),
            badge(format!("{} GB", form.memory)),
        ]
        .align_y(Center),
        slider(1..=app.memory.max(), form.memory, |v| {
            Message::Form(Field::Memory(v))
        })
        .style(style::memory_slider),
        row![
            text("1G").size(9.0).font(MONO).color(TEXT_MUTED),
            container(text(hint).size(10.0).color(TEXT_MUTED)).center_x(Fill),
            text(format!("{}G", app.memory.max()))
                .size(9.0)
                .font(MONO)
                .color(TEXT_MUTED),
        ]
        .align_y(Center),
    ]
    .spacing(6.0);

    let mut body = column![identity(form)].spacing(12.0);

    match form.id.and_then(|id| app.build(id)) {
        Some(current) => {
            body = body.push(field(
                "Версия и загрузчик",
                container(
                    text(current.version_line())
                        .size(12.0)
                        .color(TEXT_SECONDARY),
                )
                .width(Fill)
                .padding(9.0)
                .style(style::boxed(CARD, Color::TRANSPARENT, 7.0)),
            ));
        }
        None => {
            body = body.push(field("Ядро / Загрузчик API", loaders)).push(
                row![
                    field("Версия загрузчика / API", version),
                    field("Версия Minecraft", minecraft),
                ]
                .spacing(10.0),
            );
        }
    }

    body = body
        .push(
            row![
                field(
                    "Группа",
                    pick_list(
                        app.library.groups.as_slice(),
                        (!form.group.is_empty()).then(|| form.group.clone()),
                        |g| Message::Form(Field::Group(g)),
                    )
                    .placeholder("Без группы")
                    .width(Fill)
                    .text_size(12.0)
                    .padding(9.0)
                    .style(style::select)
                    .menu_style(style::options),
                ),
                field(
                    "Java / JVM",
                    pick_list(javas, Some(Java(major, form.gc)), |j: Java| {
                        Message::Form(Field::Gc(j.1))
                    })
                    .width(Fill)
                    .text_size(12.0)
                    .padding(9.0)
                    .style(style::select)
                    .menu_style(style::options),
                ),
            ]
            .spacing(10.0),
        )
        .push(memory);

    if locked {
        body = body.push(
            text("Сборка занята: память и Java не изменятся.")
                .size(11.0)
                .color(DANGER),
        );
    } else if form.id.is_none() && failed {
        body = body.push(
            row![
                text("Список версий не загрузился. Проверьте интернет.")
                    .size(11.0)
                    .color(DANGER)
                    .width(Fill),
                button(text("Повторить").size(11.0).font(SEMIBOLD))
                    .padding([3.0, 9.0])
                    .style(style::primary)
                    .on_press(Message::RetryVersions),
            ]
            .spacing(10.0)
            .align_y(Center),
        );
    } else if form.id.is_none() && waiting {
        body = body.push(
            text("Определяем последние версии…")
                .size(11.0)
                .color(TEXT_MUTED),
        );
    } else if let Some(error) = app.form_error(form) {
        body = body.push(text(error).size(11.0).color(DANGER));
    }

    let delete = form.id.map(|id| {
        let label = if form.confirm_delete {
            "Удалить вместе с файлами?"
        } else {
            "Удалить"
        };
        let mut left = row![
            button(text(label).size(11.5).font(SEMIBOLD).color(DANGER))
                .padding([8.0, 8.0])
                .style(style::ghost(DANGER))
                .on_press(Message::DeleteBuild)
        ]
        .spacing(4.0);
        if !form.confirm_delete {
            left = left.push(
                button(text("Экспорт .mrpack").size(11.5).font(MEDIUM))
                    .padding([8.0, 8.0])
                    .style(style::ghost(TEXT))
                    .on_press(Message::OpenExport(id)),
            );
        }
        left.into()
    });

    let title = if form.id.is_some() {
        "Настройки сборки"
    } else {
        "Новая сборка"
    };
    frame(
        title,
        body.into(),
        buttons(
            delete,
            "Сохранить",
            app.form_error(form).is_none().then_some(Message::SaveBuild),
        ),
    )
}

fn identity<'a>(form: &'a Form) -> Element<'a, Message> {
    let (tile, custom): (Element<'a, Message>, bool) = match (&form.avatar, form.id) {
        (Avatar::New(_, handle), _) => (picture_tile(handle.clone(), 56.0), true),
        (Avatar::Keep(Some(name)), Some(id)) => (picture_tile(avatar_handle(id, name), 56.0), true),
        _ => (emblem_tile(form.loader, 56.0), false),
    };
    let tile = mouse_area(tile)
        .on_press(Message::PickAvatar)
        .interaction(Interaction::Pointer);
    let link = |label: &'static str, message: Message| {
        button(text(label).size(10.5).color(TEXT_MUTED))
            .padding(0)
            .style(style::ghost(TEXT_MUTED))
            .on_press(message)
    };
    let mut label = row![
        text("Название сборки")
            .size(11.0)
            .color(TEXT_SECONDARY)
            .width(Fill),
        link("Выбрать картинку", Message::PickAvatar),
    ]
    .spacing(10.0);
    if custom {
        label = label.push(link("Убрать", Message::RemoveAvatar));
    }
    row![
        tile,
        column![
            label,
            input(
                "Название",
                &form.name,
                |v| Message::Form(Field::Name(v)),
                Message::SaveBuild
            ),
        ]
        .spacing(6.0),
    ]
    .spacing(12.0)
    .align_y(Bottom)
    .into()
}

fn group<'a>(name: &'a str) -> Element<'a, Message> {
    frame(
        "Новая группа",
        field(
            "Название группы",
            input(
                "Например, Креатив",
                name,
                Message::GroupName,
                Message::SaveGroup,
            ),
        ),
        buttons(
            None,
            "Создать",
            (!name.trim().is_empty()).then_some(Message::SaveGroup),
        ),
    )
}

fn server<'a>(app: &'a Tessera, address: &'a str, build: u64) -> Element<'a, Message> {
    let names: Vec<String> = app.library.builds.iter().map(|b| b.name.clone()).collect();
    let selected = app.build(build).map(|b| b.name.clone());
    let body = column![
        field(
            "Адрес сервера",
            input(
                "play.example.com",
                address,
                Message::ServerAddress,
                Message::SaveServer
            ),
        ),
        field(
            "Запускать со сборкой",
            pick_list(names, selected, Message::ServerBuild)
                .width(Fill)
                .text_size(12.0)
                .padding(9.0)
                .style(style::select)
                .menu_style(style::options),
        ),
    ]
    .spacing(12.0);

    frame(
        "Новый сервер",
        body.into(),
        buttons(
            None,
            "Добавить",
            (!address.is_empty()).then_some(Message::SaveServer),
        ),
    )
}

fn login(app: &Tessera) -> Element<'_, Message> {
    let hint = text("Нужен аккаунт Microsoft с лицензией Minecraft Java Edition.")
        .size(11.0)
        .color(TEXT_MUTED);
    let (body, confirm, message): (Element<'_, Message>, &str, Option<Message>) = match &app.auth {
        Auth::Idle => (
            column![
                text("Войдите в аккаунт Microsoft, на котором куплен Minecraft.").size(12.0),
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

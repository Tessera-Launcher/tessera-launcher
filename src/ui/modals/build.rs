use iced::mouse::Interaction;
use iced::widget::{button, column, container, mouse_area, pick_list, row, slider, text};
use iced::{Bottom, Center, Color, Element, Fill};

use super::common::{buttons, choice, field, frame, input};
use crate::app::{Avatar, Form, Tessera};
use crate::message::{Field, Message};
use crate::model::{Gc, Loader, java_major};
use crate::theme::*;
use crate::ui::style;
use crate::ui::widgets::{avatar_handle, badge, emblem_tile, picture_tile};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Java(u8, Gc);

impl std::fmt::Display for Java {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Java {} ({})", self.0, self.1.label())
    }
}

pub(super) fn build<'a>(app: &'a Tessera, form: &'a Form) -> Element<'a, Message> {
    let locked = form
        .id
        .is_some_and(|id| app.is_running(id) || app.is_installing(id));

    let mut loaders = row![].spacing(6.0);
    for loader in Loader::ALL {
        loaders = loaders.push(
            button(container(text(loader.label()).size(11.5).font(UI)).center_x(Fill))
                .width(Fill)
                .padding([8.0, 0.0])
                .style(style::chip(form.loader == loader))
                .on_press_maybe((!locked).then_some(Message::Form(Field::Loader(loader)))),
        );
    }

    let version: Element<'a, Message> = if form.loader == Loader::Vanilla {
        input(
            tr!("не нужна", "not needed"),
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
                tr!("версия загрузчика", "loader version"),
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
            tr!("например 1.21.4", "e.g. 1.21.4"),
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
        Some(total) => trf!(
            "В компьютере {total} GB · советуем {} GB",
            "This computer has {total} GB · we suggest {} GB",
            app.memory.recommended()
        ),
        None => tr!(
            "Объём памяти компьютера определить не удалось",
            "Couldn't detect the amount of memory"
        )
        .into(),
    };
    let memory = column![
        row![
            text(tr!("Выделенная память (Xmx)", "Allocated memory (Xmx)"))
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
            text("1G").size(9.0).color(TEXT_MUTED),
            container(text(hint).size(10.0).color(TEXT_MUTED)).center_x(Fill),
            text(format!("{}G", app.memory.max()))
                .size(9.0)
                .color(TEXT_MUTED),
        ]
        .align_y(Center),
    ]
    .spacing(6.0);

    let mut body = column![identity(form)].spacing(12.0);

    match form.id.and_then(|id| app.build(id)) {
        Some(current) => {
            body = body.push(field(
                tr!("Версия и загрузчик", "Version and loader"),
                container(
                    text(current.version_line())
                        .size(12.0)
                        .color(TEXT_SECONDARY),
                )
                .width(Fill)
                .padding(9.0)
                .style(style::boxed(SURFACE, Color::TRANSPARENT, 7.0)),
            ));
        }
        None => {
            body = body
                .push(field(
                    tr!("Ядро / Загрузчик API", "Core / API loader"),
                    loaders,
                ))
                .push(
                    row![
                        field(
                            tr!("Версия загрузчика / API", "Loader / API version"),
                            version
                        ),
                        field(tr!("Версия Minecraft", "Minecraft version"), minecraft),
                    ]
                    .spacing(10.0),
                );
        }
    }

    body = body
        .push(
            row![
                field(
                    tr!("Группа", "Group"),
                    pick_list(
                        app.library.groups.as_slice(),
                        (!form.group.is_empty()).then(|| form.group.clone()),
                        |g| Message::Form(Field::Group(g)),
                    )
                    .font(UI)
                    .placeholder(tr!("Без группы", "No group"))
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
                    .font(UI)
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
            text(tr!(
                "Сборка занята: память и Java не изменятся.",
                "The build is busy: memory and Java won't change."
            ))
            .size(11.0)
            .color(DANGER),
        );
    } else if form.id.is_none() && failed {
        body = body.push(
            row![
                text(tr!(
                    "Список версий не загрузился. Проверьте интернет.",
                    "Couldn't load the version list. Check your connection."
                ))
                .size(11.0)
                .color(DANGER)
                .width(Fill),
                button(text(tr!("Повторить", "Retry")).size(11.0).font(UI))
                    .padding([3.0, 9.0])
                    .style(style::primary)
                    .on_press(Message::RetryVersions),
            ]
            .spacing(10.0)
            .align_y(Center),
        );
    } else if form.id.is_none() && waiting {
        body = body.push(
            text(tr!(
                "Определяем последние версии…",
                "Finding the latest versions…"
            ))
            .size(11.0)
            .color(TEXT_MUTED),
        );
    } else if let Some(error) = app.form_error(form) {
        body = body.push(text(error).size(11.0).color(DANGER));
    }

    let delete = form.id.map(|id| {
        let label = if form.confirm_delete {
            tr!("Удалить вместе с файлами?", "Delete with all files?")
        } else {
            tr!("Удалить", "Delete")
        };
        let mut left = row![
            button(text(label).size(11.5).font(UI).color(DANGER))
                .padding([8.0, 8.0])
                .style(style::ghost(DANGER))
                .on_press(Message::DeleteBuild)
        ]
        .spacing(4.0);
        if !form.confirm_delete {
            left = left.push(
                button(
                    text(tr!("Экспорт .mrpack", "Export .mrpack"))
                        .size(11.5)
                        .font(UI),
                )
                .padding([8.0, 8.0])
                .style(style::ghost(TEXT))
                .on_press(Message::OpenExport(id)),
            );
        }
        left.into()
    });

    let title = if form.id.is_some() {
        tr!("Настройки сборки", "Build settings")
    } else {
        tr!("Новая сборка", "New build")
    };
    frame(
        title,
        body.into(),
        buttons(
            delete,
            tr!("Сохранить", "Save"),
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
        button(text(label).font(UI).size(10.5).color(TEXT_MUTED))
            .padding(0)
            .style(style::ghost(TEXT_MUTED))
            .on_press(message)
    };
    let mut label = row![
        text(tr!("Название сборки", "Build name"))
            .size(11.0)
            .color(TEXT_SECONDARY)
            .width(Fill),
        link(
            tr!("Выбрать картинку", "Choose picture"),
            Message::PickAvatar
        ),
    ]
    .spacing(10.0);
    if custom {
        label = label.push(link(tr!("Убрать", "Remove"), Message::RemoveAvatar));
    }
    row![
        tile,
        column![
            label,
            input(
                tr!("Название", "Name"),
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

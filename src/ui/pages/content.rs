use iced::widget::{Space, button, column, container, pick_list, row, text};
use iced::{Center, Color, Element, Fill};

use crate::anim::Anim;
use crate::app::{CATEGORIES, INSTALLED_SORTS, SORTS, SOURCES, Tessera, tags};
use crate::backend::modrinth::Hit;
use crate::message::{Message, Section};
use crate::model::{Build, InstalledMod, Kind, Loader};
use crate::theme::*;
use crate::ui::pages::build::PAD;
use crate::ui::widgets::{
    downloads, empty, hover, icon, labelled, logo, mix, scroll, search, size, switch,
};
use crate::ui::{icons, style};

const COLUMNS: usize = 2;
const FILTERS_WIDTH: f32 = 250.0;
const CARD_HEIGHT: f32 = 108.0;
const LOGO: f32 = 84.0;
const RIGHT_GAP: iced::Padding = iced::Padding {
    top: 0.0,
    right: 10.0,
    bottom: 0.0,
    left: 0.0,
};

pub fn view<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let kind = app.kind;
    let installed_count = build.mods.iter().filter(|m| m.kind == kind).count();

    let section = |value: Section, label: &'a str, count: Option<usize>| {
        let active = app.section == value;
        let mut content = row![text(label).size(11.5).font(MEDIUM)]
            .spacing(6.0)
            .align_y(Center);
        if let Some(count) = count {
            content = content.push(text(count.to_string()).size(10.0).color(TEXT_MUTED));
        }
        button(content)
            .padding([6.0, 12.0])
            .style(style::chip(active))
            .on_press(Message::Section(value))
    };

    let search = search("Поиск по контенту...", &app.search, 200.0, Message::Search);

    let categories: Vec<&'static str> = CATEGORIES.iter().map(|c| c.0).collect();
    let sorts: Vec<&'static str> = SORTS.iter().map(|s| s.0).collect();
    let mut toolbar = row![
        section(Section::Installed, "Установленные", Some(installed_count)),
        section(Section::Catalog, "Каталог", None),
        Space::new().width(Fill),
        search,
        dropdown(&SOURCES[..], app.source, Message::Source),
    ]
    .spacing(6.0)
    .align_y(Center);
    if app.section == Section::Installed && kind == Kind::Mod {
        toolbar = toolbar.push(dropdown(categories, app.category, Message::Category));
    }
    let toolbar = toolbar.push(match app.section {
        Section::Installed => dropdown(
            &INSTALLED_SORTS[..],
            app.installed_sort,
            Message::SortInstalled,
        ),
        Section::Catalog => dropdown(sorts, app.sort, Message::Sort),
    });

    let blocked = build.loader == Loader::Vanilla && kind.needs_loader();
    let body = match app.section {
        _ if blocked => empty(
            "Нужен Fabric или NeoForge",
            "Эта сборка на Vanilla, моды и шейдеры на ней не работают.",
            Some(
                button(text("Новая сборка").size(12.0).font(SEMIBOLD))
                    .padding([8.0, 14.0])
                    .style(style::primary)
                    .on_press(Message::NewBuild)
                    .into(),
            ),
        ),
        Section::Installed => scroll(container(installed(app, build)).padding(RIGHT_GAP))
            .id(crate::ui::PAGE_SCROLL)
            .height(Fill)
            .into(),
        Section::Catalog if app.source == "CurseForge" => empty(
            "CurseForge пока не подключён",
            "Для него нужен отдельный API-ключ. Контент берётся с Modrinth.",
            None,
        ),
        Section::Catalog => catalog(app, Some(build)),
    };

    let mut kinds = row![].spacing(6.0);
    for value in Kind::CONTENT {
        kinds = kinds.push(
            button(text(value.label()).size(11.5).font(MEDIUM))
                .padding([5.0, 11.0])
                .style(style::chip(value == kind))
                .on_press(Message::ContentKind(value)),
        );
    }
    column![kinds, toolbar, body]
        .spacing(10.0)
        .height(Fill)
        .into()
}

pub fn packs(app: &Tessera) -> Element<'_, Message> {
    let sorts: Vec<&'static str> = SORTS.iter().map(|s| s.0).collect();
    let header = row![
        text("Готовые сборки").size(18.0).font(BOLD),
        Space::new().width(Fill),
        search("Найти сборку...", &app.search, 220.0, Message::Search),
        dropdown(sorts, app.sort, Message::Sort),
        button(labelled(icons::FOLDER, "Импорт .mrpack", TEXT))
            .padding([8.0, 12.0])
            .style(style::filled(CARD, TEXT))
            .on_press(Message::OpenImport),
    ]
    .spacing(10.0)
    .align_y(Center);

    let mut page = column![header].spacing(12.0);
    if let Some(progress) = &app.import {
        page = page.push(import_banner(progress));
    }
    container(page.push(catalog(app, None)))
        .padding(iced::Padding {
            top: 15.0,
            right: PAD,
            bottom: 14.0,
            left: PAD,
        })
        .height(Fill)
        .into()
}

pub fn import_banner(progress: &str) -> Element<'_, Message> {
    container(
        row![
            icon(icons::REFRESH_CW, 12.0, TEXT_SECONDARY),
            text(format!("Импорт сборки. {progress}"))
                .size(11.5)
                .color(TEXT_SECONDARY),
        ]
        .spacing(8.0)
        .align_y(Center),
    )
    .width(Fill)
    .padding([9.0, 12.0])
    .style(style::boxed(CARD, Color::TRANSPARENT, 8.0))
    .into()
}

fn dropdown<'a>(
    options: impl std::borrow::Borrow<[&'static str]> + 'a,
    selected: &'static str,
    on_select: fn(&'static str) -> Message,
) -> Element<'a, Message> {
    pick_list(options, Some(selected), on_select)
        .width(selected.chars().count() as f32 * 6.4 + 30.0)
        .handle(pick_list::Handle::Static(pick_list::Icon {
            font: REGULAR,
            code_point: '▾',
            size: Some(11.0.into()),
            line_height: text::LineHeight::default(),
            shaping: text::Shaping::Advanced,
        }))
        .font(MEDIUM)
        .text_size(11.5)
        .padding([6.0, 9.0])
        .style(style::dropdown)
        .menu_style(style::options)
        .into()
}

fn grid<'a>(cards: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let mut rows = column![].spacing(12.0);
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let mut line = row![].spacing(12.0);
        for _ in 0..COLUMNS {
            line = match cards.next() {
                Some(card) => line.push(container(card).width(Fill)),
                None => line.push(Space::new().width(Fill)),
            };
        }
        rows = rows.push(line);
    }
    rows.into()
}

fn installed<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let query = app.search.trim().to_lowercase();
    let category = CATEGORIES
        .iter()
        .find(|c| c.0 == app.category && app.kind == Kind::Mod)
        .and_then(|c| c.1);

    let mut shown: Vec<&InstalledMod> = build
        .mods
        .iter()
        .filter(|m| m.kind == app.kind)
        .filter(|m| category.is_none_or(|c| m.categories.iter().any(|v| v == c)))
        .filter(|m| {
            query.is_empty()
                || format!("{} {} {}", m.name, m.author, m.description)
                    .to_lowercase()
                    .contains(&query)
        })
        .collect();
    if app.installed_sort == INSTALLED_SORTS[1] {
        shown.sort_by_key(|m| m.name.to_lowercase());
    } else {
        shown.sort_by_key(|m| std::cmp::Reverse(m.downloads));
    }

    if shown.is_empty() {
        let total = build.mods.iter().filter(|m| m.kind == app.kind).count();
        let (title, hint) = if total == 0 {
            ("Здесь пока пусто", "Откройте каталог и установите первое.")
        } else {
            ("Ничего не найдено", "Измените поиск или категорию.")
        };
        return empty(title, hint, None);
    }
    grid(
        shown
            .into_iter()
            .map(|m| installed_card(app, build, m))
            .collect(),
    )
}

fn catalog<'a>(app: &'a Tessera, build: Option<&'a Build>) -> Element<'a, Message> {
    let list = scroll(container(results(app, build)).padding(RIGHT_GAP))
        .id(crate::ui::PAGE_SCROLL)
        .width(Fill)
        .height(Fill);
    row![list, filters(app)].spacing(12.0).into()
}

fn results<'a>(app: &'a Tessera, build: Option<&'a Build>) -> Element<'a, Message> {
    if let Some(error) = &app.catalog.error {
        return empty(
            "Каталог не загрузился",
            error.as_str(),
            Some(
                button(text("Повторить").size(12.0).font(SEMIBOLD))
                    .padding([8.0, 14.0])
                    .style(style::primary)
                    .on_press(Message::Section(Section::Catalog))
                    .into(),
            ),
        );
    }
    if app.catalog.loading {
        return empty("Загрузка каталога…", "Спрашиваем Modrinth.", None);
    }
    let note = match build {
        None => "Откроются как новая сборка".to_string(),
        Some(build) => match app.kind {
            Kind::Mod => format!("Только моды для {} {}", build.loader.label(), build.mc),
            Kind::Shader => format!("Шейдеры для {} · нужен Iris, он установится сам", build.mc),
            Kind::DataPack => format!(
                "Датапаки для {} · копируются в миры при запуске игры",
                build.mc
            ),
            _ => format!("Только для Minecraft {}", build.mc),
        },
    };
    let mut content = column![text(note).size(10.5).color(TEXT_MUTED)].spacing(8.0);
    if app.catalog.hits.is_empty() {
        content = content.push(empty(
            "Ничего не найдено",
            "Измените запрос или фильтры.",
            None,
        ));
    } else {
        let mut cards = column![].spacing(12.0);
        for hit in &app.catalog.hits {
            cards = cards.push(catalog_card(app, build, hit));
        }
        content = content.push(cards);
    }
    if app.pages.len() > 1 || app.catalog.next.is_some() {
        content = content.push(pager(app));
    }
    content.into()
}

fn pager<'a>(app: &'a Tessera) -> Element<'a, Message> {
    let step = |label: &'static str, message: Option<Message>| {
        let color = if message.is_some() { TEXT } else { TEXT_MUTED };
        button(text(label).size(11.5).font(MEDIUM).color(color))
            .padding([6.0, 14.0])
            .style(style::filled(CARD, color))
            .on_press_maybe(message)
    };
    let previous = (app.pages.len() > 1).then_some(Message::PreviousPage);
    let next = app.catalog.next.map(|_| Message::NextPage);
    container(
        row![
            step("← Назад", previous),
            text(format!("Страница {}", app.pages.len()))
                .size(11.5)
                .color(TEXT_SECONDARY),
            step("Вперёд →", next),
        ]
        .spacing(14.0)
        .align_y(Center),
    )
    .center_x(Fill)
    .padding([6.0, 0.0])
    .into()
}

fn chip<'a>(label: &'static str, selected: bool, message: Message) -> button::Button<'a, Message> {
    button(text(label).size(10.5).font(MEDIUM))
        .padding([5.0, 8.0])
        .style(style::chip(selected))
        .on_press(message)
}

fn framed<'a>(
    content: impl Into<Element<'a, Message>>,
    line: Color,
) -> container::Container<'a, Message> {
    container(content)
        .padding(1.0)
        .style(style::boxed(Color::TRANSPARENT, line, 9.0))
}

fn tag<'a>(app: &'a Tessera, slug: &'static str, label: &'static str) -> Element<'a, Message> {
    let excluded = app.filters.exclude.contains(slug);
    let ban = button(icon(
        icons::BAN,
        11.0,
        if excluded { DANGER } else { TEXT_MUTED },
    ))
    .padding([6.0, 6.0])
    .style(style::chip(excluded))
    .on_press(Message::ExcludeCategory(slug));
    framed(
        row![
            chip(
                label,
                app.filters.include.contains(slug),
                Message::IncludeCategory(slug)
            ),
            ban
        ]
        .align_y(Center),
        if excluded {
            Color { a: 0.5, ..DANGER }
        } else {
            LINE_STRONG
        },
    )
    .into()
}

fn filters<'a>(app: &'a Tessera) -> Element<'a, Message> {
    let title = |label: &'static str| text(label).size(12.0).font(BOLD);
    let side = |label, selected, message| framed(chip(label, selected, message), LINE_STRONG);

    let mut tags_row = row![].spacing(6.0);
    let kind = app.catalog_kind();
    for &(slug, label) in tags(kind) {
        tags_row = tags_row.push(tag(app, slug, label));
    }

    let mut content = column![].spacing(8.0);
    if matches!(kind, Kind::Mod | Kind::Modpack) {
        content = content.push(title("Окружение")).push(
            row![
                side("Клиент", app.filters.client, Message::ToggleClient),
                side("Сервер", app.filters.server, Message::ToggleServer),
            ]
            .spacing(6.0),
        );
        content = content.push(Space::new().height(4.0));
    }
    content = content
        .push(title("Категории"))
        .push(tags_row.wrap().vertical_spacing(6.0));
    if !app.filters.is_empty() {
        content = content.push(
            button(text("Сбросить фильтры").size(10.5).color(TEXT_SECONDARY))
                .padding([5.0, 8.0])
                .style(style::chip(false))
                .on_press(Message::ResetFilters),
        );
    }
    container(scroll(container(content).padding(RIGHT_GAP)))
        .width(FILTERS_WIDTH)
        .padding(iced::Padding {
            top: 12.0,
            right: 3.0,
            bottom: 12.0,
            left: 12.0,
        })
        .style(style::boxed(CARD, Color::TRANSPARENT, 12.0))
        .into()
}

struct Card<'a> {
    key: Anim,
    logo: Element<'a, Message>,
    hover: f32,
    name: &'a str,
    meta: String,
    description: &'a str,
    stats: String,
    dimmed: bool,
}

fn card<'a>(data: Card<'a>, actions: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let title = if data.dimmed { TEXT_MUTED } else { TEXT };
    let mut bottom = row![
        text(data.stats).size(9.5).font(MONO).color(TEXT_MUTED),
        Space::new().width(Fill),
    ]
    .spacing(10.0)
    .align_y(Center);
    for action in actions {
        bottom = bottom.push(action);
    }

    let info = column![
        text(data.name).size(14.0).font(BOLD).color(title),
        text(data.meta).size(10.5).font(MONO).color(TEXT_MUTED),
        container(text(data.description).size(11.5).color(if data.dimmed {
            TEXT_MUTED
        } else {
            TEXT_SECONDARY
        }))
        .height(Fill)
        .clip(true),
        container(bottom).height(24.0).center_y(24.0),
    ]
    .spacing(4.0);

    let body = container(row![data.logo, info].spacing(14.0).height(Fill))
        .width(Fill)
        .height(CARD_HEIGHT)
        .padding([12.0, 14.0])
        .style(style::boxed(
            mix(CARD, CARD_HOVER, data.hover),
            Color::TRANSPARENT,
            12.0,
        ));

    let lifted = container(body).padding(iced::Padding {
        top: 1.0 - data.hover,
        bottom: data.hover,
        left: 0.0,
        right: 0.0,
    });
    hover(data.key, lifted)
}

fn delete_button<'a>(on_press: Message) -> Element<'a, Message> {
    button(
        container(icon(icons::TRASH_2, 13.0, TEXT_MUTED))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(26.0)
    .height(26.0)
    .padding(0)
    .style(|_, status| button::Style {
        background: (status == button::Status::Hovered)
            .then_some(Color { a: 0.14, ..DANGER }.into()),
        border: iced::border::rounded(6.0),
        ..Default::default()
    })
    .on_press(on_press)
    .into()
}

fn installed_card<'a>(
    app: &'a Tessera,
    build: &'a Build,
    item: &'a InstalledMod,
) -> Element<'a, Message> {
    let mut meta: Vec<&str> = Vec::new();
    if !item.author.is_empty() {
        meta.push(&item.author);
    }
    if crate::backend::files::is_local(&item.slug) {
        meta.push("версия неизвестна");
    } else if item.version.is_empty() {
        meta.push("версия подберётся при запуске");
    } else {
        meta.push(&item.version);
    }

    let mut actions: Vec<Element<'a, Message>> = Vec::new();
    let key = (build.id, item.kind, item.slug.clone());
    let busy = app.installing.contains(&key);
    if busy {
        actions.push(text("Загрузка…").size(11.0).color(TEXT_SECONDARY).into());
    } else if item.file.is_none() && !crate::backend::files::is_local(&item.slug) {
        actions.push(
            button(text("Скачать").size(10.0).font(SEMIBOLD))
                .padding([4.0, 8.0])
                .style(style::filled(BADGE, TEXT))
                .on_press(Message::Install(item.kind, item.slug.clone()))
                .into(),
        );
    } else if let Some(version) = app.updates.get(&key) {
        actions.push(
            button(
                text(format!("Обновить до {version}"))
                    .size(10.0)
                    .font(SEMIBOLD),
            )
            .padding([4.0, 8.0])
            .style(style::filled(BADGE, TEXT))
            .on_press(Message::Install(item.kind, item.slug.clone()))
            .into(),
        );
    }
    let slug = item.slug.clone();
    let rest = if item.enabled { 1.0 } else { 0.0 };
    let position = app
        .anims
        .value_or(&Anim::Switch(build.id, item.slug.clone()), rest);
    actions.push(switch(
        position,
        36.0,
        20.0,
        Message::ToggleMod(item.kind, slug),
    ));
    actions.push(delete_button(Message::DeleteMod(
        item.kind,
        item.slug.clone(),
    )));

    let key = Anim::Card(item.slug.clone());
    card(
        Card {
            hover: app.anims.value(&key),
            key,
            logo: logo(
                app,
                item.icon_url.as_deref(),
                &item.name,
                LOGO,
                if item.enabled { 1.0 } else { 0.45 },
            ),
            name: &item.name,
            meta: meta.join(" · "),
            description: &item.description,
            stats: if crate::backend::files::is_local(&item.slug) {
                format!("{} · локальный файл", size(item.size))
            } else {
                format!(
                    "{} · ↓ {} · Modrinth",
                    size(item.size),
                    downloads(item.downloads)
                )
            },
            dimmed: !item.enabled,
        },
        actions,
    )
}

fn catalog_card<'a>(
    app: &'a Tessera,
    build: Option<&'a Build>,
    hit: &'a Hit,
) -> Element<'a, Message> {
    let kind = app.catalog_kind();
    let busy = build.is_some_and(|b| app.installing.contains(&(b.id, kind, hit.slug.clone())));
    let present = build.is_some_and(|b| {
        b.mods
            .iter()
            .any(|m| m.kind == kind && m.slug == hit.slug && m.file.is_some())
    });
    let action: Element<'a, Message> = if busy {
        row![
            icon(icons::REFRESH_CW, 11.0, TEXT_SECONDARY),
            text("Установка…").size(11.0).color(TEXT_SECONDARY),
        ]
        .spacing(5.0)
        .align_y(Center)
        .into()
    } else if present {
        text("Установлен").size(11.0).color(TEXT_MUTED).into()
    } else {
        let message = match build {
            Some(_) => Some(Message::Install(kind, hit.slug.clone())),
            None => app
                .import
                .is_none()
                .then(|| Message::InstallPack(hit.slug.clone())),
        };
        button(labelled(icons::DOWNLOAD, "Установить", TEXT))
            .padding([4.0, 10.0])
            .style(style::filled(BADGE, TEXT))
            .on_press_maybe(message)
            .into()
    };

    let key = Anim::Card(hit.slug.clone());
    card(
        Card {
            hover: app.anims.value(&key),
            key,
            logo: logo(app, hit.icon_url.as_deref(), &hit.title, LOGO, 1.0),
            name: &hit.title,
            meta: hit.author.clone(),
            description: &hit.description,
            stats: format!("↓ {} · Modrinth", downloads(hit.downloads)),
            dimmed: false,
        },
        vec![action],
    )
}

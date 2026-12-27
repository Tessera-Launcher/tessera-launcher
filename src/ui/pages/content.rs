//! Вкладка «Контент»: установленные моды и каталог Modrinth.

use iced::widget::{Space, button, column, container, pick_list, row, text, text_input, toggler};
use iced::{Center, Color, Element, Fill};

use crate::app::{CATEGORIES, SORTS, SOURCES, Tessera};
use crate::backend::modrinth::Hit;
use crate::message::{Message, Section};
use crate::model::{Build, InstalledMod, Loader};
use crate::theme::*;
use crate::ui::widgets::{downloads, empty, icon, icon_button, labelled, letters, size};
use crate::ui::{icons, style};

const COLUMNS: usize = 2;
const CARD_HEIGHT: f32 = 148.0;

pub fn view<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    if build.loader == Loader::Vanilla {
        return empty(
            "Vanilla работает без модов",
            "Выберите Fabric или NeoForge в настройках сборки, чтобы ставить моды.",
            Some(
                button(text("Настройки сборки").size(12.0).font(SEMIBOLD))
                    .padding([8.0, 14.0])
                    .style(style::primary)
                    .on_press(Message::EditBuild(build.id))
                    .into(),
            ),
        );
    }

    let available = app
        .catalog
        .hits
        .iter()
        .filter(|h| !build.mods.iter().any(|m| m.slug == h.slug))
        .count();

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

    let search = text_input("Поиск по контенту…", &app.search)
        .on_input(Message::Search)
        .icon(text_input::Icon {
            font: iced::Font::DEFAULT,
            code_point: '⌕',
            size: Some(14.0.into()),
            spacing: 6.0,
            side: text_input::Side::Left,
        })
        .size(11.5)
        .padding([7.0, 10.0])
        .width(190.0)
        .style(style::input);

    let categories: Vec<&'static str> = CATEGORIES.iter().map(|c| c.0).collect();
    let sorts: Vec<&'static str> = SORTS.iter().map(|s| s.0).collect();
    let toolbar = row![
        section(Section::Installed, "Установленные", Some(build.mods.len())),
        section(
            Section::Catalog,
            "Каталог",
            (!app.catalog.hits.is_empty()).then_some(available),
        ),
        Space::new().width(Fill),
        search,
        dropdown(&SOURCES[..], app.source, Message::Source),
        dropdown(categories, app.category, Message::Category),
        dropdown(sorts, app.sort, Message::Sort),
    ]
    .spacing(6.0)
    .align_y(Center);

    let body = if app.source == "CurseForge" {
        empty(
            "CurseForge пока не подключён",
            "Для него нужен отдельный API-ключ. Сейчас моды берутся с Modrinth.",
            None,
        )
    } else {
        match app.section {
            Section::Installed => installed(app, build),
            Section::Catalog => catalog(app, build),
        }
    };
    column![toolbar, body].spacing(12.0).into()
}

/// Фильтр в виде текста со стрелкой, по ширине выбранного значения.
fn dropdown<'a>(
    options: impl std::borrow::Borrow<[&'static str]> + 'a,
    selected: &'static str,
    on_select: fn(&'static str) -> Message,
) -> Element<'a, Message> {
    pick_list(options, Some(selected), on_select)
        .width(selected.chars().count() as f32 * 6.7 + 34.0)
        .handle(pick_list::Handle::Arrow {
            size: Some(9.0.into()),
        })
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
        .find(|c| c.0 == app.category)
        .and_then(|c| c.1);

    let mut shown: Vec<&InstalledMod> = build
        .mods
        .iter()
        .filter(|m| category.is_none_or(|c| m.categories.iter().any(|v| v == c)))
        .filter(|m| {
            query.is_empty()
                || format!("{} {} {}", m.name, m.author, m.description)
                    .to_lowercase()
                    .contains(&query)
        })
        .collect();
    match app.sort {
        "По названию" => shown.sort_by(|a, b| a.name.cmp(&b.name)),
        "По популярности" => shown.sort_by_key(|m| std::cmp::Reverse(m.downloads)),
        _ => {}
    }

    if shown.is_empty() {
        let (title, hint) = if build.mods.is_empty() {
            ("Модов пока нет", "Откройте каталог и установите первый.")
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

fn catalog<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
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
    let cards: Vec<Element<'a, Message>> = app
        .catalog
        .hits
        .iter()
        .filter(|h| !build.mods.iter().any(|m| m.slug == h.slug))
        .map(|h| catalog_card(app, build, h))
        .collect();
    if cards.is_empty() {
        return empty("Ничего не найдено", "Попробуйте другой запрос.", None);
    }
    grid(cards)
}

struct Card<'a> {
    name: &'a str,
    meta: String,
    description: &'a str,
    stats: String,
    dimmed: bool,
}

fn card<'a>(data: Card<'a>, actions: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let title = if data.dimmed { TEXT_MUTED } else { TEXT };
    let mut bottom = row![
        text(data.stats).size(10.0).font(MONO).color(TEXT_MUTED),
        Space::new().width(Fill),
    ]
    .spacing(8.0)
    .align_y(Center);
    for action in actions {
        bottom = bottom.push(action);
    }

    let info = column![
        text(data.name).size(13.5).font(SEMIBOLD).color(title),
        text(data.meta).size(10.5).font(MONO).color(TEXT_MUTED),
        container(text(data.description).size(11.0).color(if data.dimmed {
            TEXT_MUTED
        } else {
            TEXT_SECONDARY
        }))
        .height(Fill)
        .clip(true),
        container(bottom).height(24.0).center_y(24.0),
    ]
    .spacing(6.0);

    container(
        row![letters(data.name, 112.0), info]
            .spacing(16.0)
            .height(Fill),
    )
    .width(Fill)
    .height(CARD_HEIGHT)
    .padding(16.0)
    .style(style::boxed(CARD, Color::TRANSPARENT, 10.0))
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
    if item.version.is_empty() {
        meta.push("версия подберётся при запуске");
    } else {
        meta.push(&item.version);
    }

    let mut actions: Vec<Element<'a, Message>> = Vec::new();
    let busy = app.installing.contains(&(build.id, item.slug.clone()));
    if busy {
        actions.push(text("Загрузка…").size(11.0).color(TEXT_SECONDARY).into());
    } else if let Some(version) = app.updates.get(&(build.id, item.slug.clone())) {
        actions.push(
            button(
                text(format!("Обновить до {version}"))
                    .size(10.0)
                    .font(SEMIBOLD),
            )
            .padding([4.0, 8.0])
            .style(style::filled(BADGE, TEXT))
            .on_press(Message::Install(item.slug.clone()))
            .into(),
        );
    }
    let slug = item.slug.clone();
    actions.push(
        toggler(item.enabled)
            .size(18.0)
            .on_toggle(move |_| Message::ToggleMod(slug.clone()))
            .style(style::switch)
            .into(),
    );
    actions.push(icon_button(icons::TRASH_2, 24.0, Message::DeleteMod(item.slug.clone())).into());

    card(
        Card {
            name: &item.name,
            meta: meta.join(" · "),
            description: &item.description,
            stats: format!(
                "{} · ↓ {} · Modrinth",
                size(item.size),
                downloads(item.downloads)
            ),
            dimmed: !item.enabled,
        },
        actions,
    )
}

fn catalog_card<'a>(app: &'a Tessera, build: &'a Build, hit: &'a Hit) -> Element<'a, Message> {
    let action: Element<'a, Message> = if app.installing.contains(&(build.id, hit.slug.clone())) {
        row![
            icon(icons::REFRESH_CW, 11.0, TEXT_SECONDARY),
            text("Установка…").size(11.0).color(TEXT_SECONDARY),
        ]
        .spacing(5.0)
        .align_y(Center)
        .into()
    } else {
        button(labelled(icons::DOWNLOAD, "Установить", TEXT))
            .padding([4.0, 10.0])
            .style(style::filled(BADGE, TEXT))
            .on_press(Message::Install(hit.slug.clone()))
            .into()
    };

    card(
        Card {
            name: &hit.title,
            meta: hit.author.clone(),
            description: &hit.description,
            stats: format!("↓ {} · Modrinth", downloads(hit.downloads)),
            dimmed: false,
        },
        vec![action],
    )
}

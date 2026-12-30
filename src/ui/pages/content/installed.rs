use iced::Element;
use iced::widget::{button, text};

use super::card::{Card, LOGO, card, delete_button, grid};
use crate::anim::Anim;
use crate::app::{CATEGORIES, INSTALLED_SORTS, Tessera};
use crate::message::Message;
use crate::model::{Build, InstalledMod, Kind};
use crate::theme::*;
use crate::ui::style;
use crate::ui::widgets::{downloads, empty, logo, size, switch};

pub(super) fn installed<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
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
            (
                tr!("Здесь пока пусто", "Nothing here yet"),
                tr!(
                    "Откройте каталог и установите первое.",
                    "Open the catalog and install something."
                ),
            )
        } else {
            (
                tr!("Ничего не найдено", "Nothing found"),
                tr!(
                    "Измените поиск или категорию.",
                    "Change the search or category."
                ),
            )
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
        meta.push(tr!("версия неизвестна", "version unknown"));
    } else if item.version.is_empty() {
        meta.push(tr!(
            "версия подберётся при запуске",
            "version chosen at launch"
        ));
    } else {
        meta.push(&item.version);
    }

    let mut actions: Vec<Element<'a, Message>> = Vec::new();
    let key = (build.id, item.kind, item.slug.clone());
    let busy = app.installing.contains(&key);
    if busy {
        actions.push(
            text(tr!("Загрузка…", "Downloading…"))
                .size(11.0)
                .color(TEXT_SECONDARY)
                .into(),
        );
    } else if item.file.is_none() && !crate::backend::files::is_local(&item.slug) {
        actions.push(
            button(text(tr!("Скачать", "Download")).size(10.0).font(SEMIBOLD))
                .padding([4.0, 8.0])
                .style(style::filled(BADGE, TEXT))
                .on_press(Message::Install(item.kind, item.slug.clone()))
                .into(),
        );
    } else if let Some(version) = app.updates.get(&key) {
        actions.push(
            button(
                text(trf!("Обновить до {version}", "Update to {version}"))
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
            description: crate::i18n::word(&item.description),
            stats: if crate::backend::files::is_local(&item.slug) {
                trf!("{} · локальный файл", "{} · local file", size(item.size))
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

mod card;
mod catalog;
mod filters;
mod installed;
mod packs;

use iced::widget::{Space, button, column, container, pick_list, row, text};
use iced::{Center, Element, Fill};

use self::catalog::{RIGHT_GAP, catalog};
use self::installed::installed;
use crate::app::{CATEGORIES, INSTALLED_SORTS, SORTS, SOURCES, Tessera};
use crate::i18n::{Shown, word};
use crate::message::{Message, Section};
use crate::model::{Build, Kind, Loader};
use crate::theme::*;
use crate::ui::style;
use crate::ui::widgets::{empty, scroll, search};

pub use packs::import_banner;
pub use packs::packs;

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

    let search = search(
        tr!("Поиск по контенту...", "Search content..."),
        &app.search,
        200.0,
        Message::Search,
    );

    let categories: Vec<&'static str> = CATEGORIES.iter().map(|c| c.0).collect();
    let sorts: Vec<&'static str> = SORTS.iter().map(|s| s.0).collect();
    let mut toolbar = row![
        section(
            Section::Installed,
            tr!("Установленные", "Installed"),
            Some(installed_count)
        ),
        section(Section::Catalog, tr!("Каталог", "Catalog"), None),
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
            tr!("Нужен Fabric или NeoForge", "Fabric or NeoForge required"),
            tr!(
                "Эта сборка на Vanilla, моды и шейдеры на ней не работают.",
                "This build is Vanilla, mods and shaders don't work on it."
            ),
            Some(
                button(
                    text(tr!("Новая сборка", "New build"))
                        .size(12.0)
                        .font(SEMIBOLD),
                )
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
            tr!(
                "CurseForge пока не подключён",
                "CurseForge isn't connected yet"
            ),
            tr!(
                "Для него нужен отдельный API-ключ. Контент берётся с Modrinth.",
                "It needs a separate API key. Content comes from Modrinth."
            ),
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

fn dropdown<'a>(
    options: impl std::borrow::Borrow<[&'static str]> + 'a,
    selected: &'static str,
    on_select: fn(&'static str) -> Message,
) -> Element<'a, Message> {
    let shown: Vec<Shown> = options.borrow().iter().copied().map(Shown).collect();
    pick_list(shown, Some(Shown(selected)), move |choice: Shown| {
        on_select(choice.0)
    })
    .width(word(selected).chars().count() as f32 * 6.4 + 30.0)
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

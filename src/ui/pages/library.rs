use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::{Center, Color, Element, Fill};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::message::{Message, Page};
use crate::model::{Build, Loader};
use crate::theme::*;
use crate::ui::pages::build::PAD;
use crate::ui::pages::content::import_banner;
use crate::ui::widgets::scroll;
use crate::ui::widgets::{
    badge, build_tile, empty, hover, icon, icon_button, labelled, line, mix, search,
};
use crate::ui::{icons, style};

const COLUMNS: usize = 3;
const SOLID: Color = Color::from_rgb8(0x8d, 0x90, 0x8d);

fn plural<'a>(count: usize, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    match (count % 10, count % 100) {
        (_, 11..=14) => many,
        (1, _) => one,
        (2..=4, _) => few,
        _ => many,
    }
}

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let builds = &app.library.builds;
    let open = builds.iter().filter(|b| b.tab).count();

    let header = row![
        text(tr!("Все сборки", "All builds")).size(18.0).font(BOLD),
        text(trf!(
            "{} {} · {open} во вкладках",
            "{} {} · {open} in tabs",
            builds.len(),
            if crate::i18n::english() {
                if builds.len() == 1 {
                    "profile"
                } else {
                    "profiles"
                }
            } else {
                plural(builds.len(), "профиль", "профиля", "профилей")
            }
        ))
        .size(10.5)
        .color(TEXT_MUTED),
        Space::new().width(Fill),
        button(labelled(icons::FOLDER, tr!("Группа", "Group"), TEXT))
            .padding([8.0, 12.0])
            .style(style::filled(CARD, TEXT))
            .on_press(Message::NewGroup),
        button(labelled(
            icons::DOWNLOAD,
            tr!("Готовые сборки", "Modpacks"),
            TEXT
        ))
        .padding([8.0, 12.0])
        .style(style::filled(CARD, TEXT))
        .on_press(Message::Open(Page::Packs)),
        button(labelled(
            icons::FOLDER,
            tr!("Импорт .mrpack", "Import .mrpack"),
            TEXT
        ))
        .padding([8.0, 12.0])
        .style(style::filled(CARD, TEXT))
        .on_press(Message::OpenImport),
        button(labelled(
            icons::PLUS,
            tr!("Новая сборка", "New build"),
            PRIMARY_INK
        ))
        .padding([8.0, 14.0])
        .style(style::primary)
        .on_press(Message::NewBuild),
    ]
    .spacing(10.0)
    .align_y(Center);

    let filter = |value: Option<&str>, label: String, count: usize| {
        let selected = app.group.as_deref() == value;
        button(
            row![
                text(label).size(11.5).font(UI),
                text(count.to_string())
                    .font(UI)
                    .size(10.0)
                    .color(TEXT_MUTED),
            ]
            .spacing(5.0)
            .align_y(Center),
        )
        .padding([6.0, 10.0])
        .style(style::chip(selected))
        .on_press(Message::Group(value.map(String::from)))
    };

    let mut filters = row![filter(None, tr!("Все", "All").into(), builds.len())].spacing(6.0);
    for group in &app.library.groups {
        let count = builds.iter().filter(|b| &b.group == group).count();
        filters = filters.push(filter(Some(group.as_str()), group.clone(), count));
    }

    let search = search(
        tr!("Найти сборку...", "Search builds..."),
        &app.library_search,
        220.0,
        Message::LibrarySearch,
    );

    let query = app.library_search.trim().to_lowercase();
    let shown: Vec<&Build> = builds
        .iter()
        .filter(|b| app.group.as_ref().is_none_or(|g| &b.group == g))
        .filter(|b| query.is_empty() || b.name.to_lowercase().contains(&query))
        .collect();

    let cards = if shown.is_empty() {
        empty(
            tr!("Здесь пусто", "Nothing here"),
            tr!(
                "Создайте сборку или измените фильтр.",
                "Create a build or change the filter."
            ),
            None,
        )
    } else {
        let mut rows = column![].spacing(12.0);
        for chunk in shown.chunks(COLUMNS) {
            let mut cells = row![].spacing(12.0);
            for build in chunk {
                cells = cells.push(card(app, build));
            }
            for _ in chunk.len()..COLUMNS {
                cells = cells.push(Space::new().width(Fill));
            }
            rows = rows.push(cells);
        }
        rows.into()
    };

    let status: Element<'_, Message> = match &app.import {
        Some(progress) => container(import_banner(progress))
            .padding(iced::Padding {
                top: 0.0,
                right: PAD,
                bottom: 10.0,
                left: PAD,
            })
            .into(),
        None => Space::new().into(),
    };

    column![
        container(header).padding(iced::Padding {
            top: 15.0,
            right: PAD,
            bottom: 12.0,
            left: PAD,
        }),
        status,
        container(row![filters, Space::new().width(Fill), search].align_y(Center))
            .padding([0.0, PAD]),
        scroll(container(cards).padding(iced::Padding {
            top: 14.0,
            right: PAD,
            bottom: PAD,
            left: PAD,
        }))
        .height(Fill),
    ]
    .into()
}

fn card<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let mut title = row![text(&build.name).size(12.5).font(SEMIBOLD)]
        .spacing(6.0)
        .align_y(Center);
    if build.tab {
        title = title.push(badge("TAB"));
    }

    let running = app.is_running(build.id);
    let active = app.current == Some(build.id);
    let key = Anim::Build(build.id);
    let t = app.anims.value(&key);
    let solid = active || running;
    let play = button(
        container(icon(
            if running { icons::STOP } else { icons::PLAY },
            10.0,
            if solid {
                PRIMARY_INK
            } else {
                mix(PRIMARY, PRIMARY_INK, t)
            },
        ))
        .center_x(Fill)
        .center_y(Fill),
    )
    .width(27.0)
    .height(27.0)
    .padding(0)
    .style(move |_, _| iced::widget::button::Style {
        background: Some(mix(if solid { SOLID } else { BADGE }, SOLID, t).into()),
        border: iced::border::rounded(6.0),
        ..Default::default()
    })
    .on_press(if running {
        Message::Stop
    } else {
        Message::Play(build.id)
    });

    let top = row![
        build_tile(build),
        column![
            title,
            text(if build.group.is_empty() {
                tr!("Без группы", "No group")
            } else {
                &build.group
            })
            .size(10.5)
            .color(TEXT_MUTED)
        ]
        .spacing(3.0)
        .width(Fill),
        icon_button(icons::SETTINGS, 27.0, Message::EditBuild(build.id))
            .style(style::filled(HOVER, TEXT_SECONDARY)),
        play,
    ]
    .spacing(10.0)
    .align_y(Center);

    let loader = if build.loader == Loader::Vanilla {
        "Vanilla".to_string()
    } else {
        format!("{} {}", build.loader.label(), build.loader_version)
    };
    let chips = row![
        badge(loader),
        badge(format!("MC {}", build.mc)),
        badge(format!("XMX {}G", build.memory_gb)),
    ]
    .spacing(6.0);

    let content = column![top, line(), chips].spacing(9.0);

    let lit = if active { 1.0 } else { t };
    let body = mouse_area(
        container(content)
            .width(Fill)
            .padding(12.0)
            .style(style::boxed(
                mix(CARD, CARD_HOVER, lit),
                Color::TRANSPARENT,
                10.0,
            )),
    )
    .on_press(Message::ShowBuild(build.id))
    .interaction(iced::mouse::Interaction::Pointer);
    let lifted = container(body).padding(iced::Padding {
        top: 1.0 - t,
        bottom: t,
        left: 0.0,
        right: 0.0,
    });
    hover(key, lifted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_russian_plural_form() {
        let form = |n| plural(n, "профиль", "профиля", "профилей");
        assert_eq!(form(1), "профиль");
        assert_eq!(form(3), "профиля");
        assert_eq!(form(5), "профилей");
        assert_eq!(form(11), "профилей");
        assert_eq!(form(21), "профиль");
        assert_eq!(form(112), "профилей");
    }
}

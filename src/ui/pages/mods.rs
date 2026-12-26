use iced::widget::{Space, button, column, container, pick_list, row, text, text_input};
use iced::{Border, Center, Color, Element, Fill};

use crate::app::Tessera;
use crate::data::{self, Loader, Mod, Profile, Section, Source};
use crate::message::Message;
use crate::theme::colors::{self, alpha};
use crate::theme::{spacing, typography};
use crate::ui::components::common::{
    boxed, divider, icon, icon_button, outline, primary, underline_tab,
};
use crate::ui::components::mod_card;
use crate::ui::icons;
use crate::ui::pages::home::{input_style, menu_style, pick_style};

const COLUMNS: usize = 3;

pub fn view<'a>(app: &'a Tessera, profile: &'a Profile) -> Element<'a, Message> {
    if profile.loader == Loader::Vanilla {
        return placeholder(
            "Vanilla работает без модов",
            "Создайте сборку Fabric или NeoForge, чтобы ставить моды.",
            Some(
                button(text("Новая сборка").size(12.0).font(typography::SEMIBOLD))
                    .padding([9.0, 16.0])
                    .style(primary)
                    .on_press(Message::NewProfile)
                    .into(),
            ),
        );
    }

    let catalog: Vec<&'static Mod> = data::MODS
        .iter()
        .filter(|m| m.loader == profile.loader)
        .collect();
    let is_installed = |m: &Mod| profile.installed.iter().any(|i| i.slug == m.slug);

    let installed_count = profile.installed.len();
    let available = catalog.iter().filter(|m| !is_installed(m)).count();
    let outdated = profile
        .installed
        .iter()
        .filter(|i| {
            data::find_mod(profile.loader, i.slug)
                .and_then(|m| m.update)
                .is_some_and(|new| new != i.version)
        })
        .count();

    let mut sections = row![
        underline_tab(
            None,
            "Установленные",
            Some(installed_count),
            app.section == Section::Installed,
            Message::Section(Section::Installed),
        ),
        underline_tab(
            None,
            "Каталог",
            Some(available),
            app.section == Section::Catalog,
            Message::Section(Section::Catalog),
        ),
        Space::new().width(Fill),
        text(format!(
            "Совместимо с {} {}",
            profile.loader.label(),
            profile.mc
        ))
        .size(11.0)
        .color(colors::TEXT_MUTED),
    ]
    .spacing(12.0)
    .align_y(Center);

    if outdated > 0 {
        sections = sections.push(
            button(
                row![
                    icon(icons::CIRCLE_ARROW_UP, 12.0, colors::WARNING),
                    text(format!("Обновить все · {outdated}"))
                        .size(11.5)
                        .font(typography::MEDIUM),
                ]
                .spacing(6.0)
                .align_y(Center),
            )
            .padding([6.0, 10.0])
            .style(outline(colors::WARNING, colors::CARD_BORDER))
            .on_press(Message::UpdateAll),
        );
    }

    let placeholder_text = match app.section {
        Section::Installed => "Поиск по установленным…",
        Section::Catalog => "Поиск в каталоге…",
    };

    let toolbar = row![
        text_input(placeholder_text, &app.search)
            .on_input(Message::Search)
            .size(12.0)
            .padding(8.0)
            .width(Fill)
            .style(input_style),
        source_switch(app.source),
        pick_list(data::CATEGORIES, Some(app.category), Message::Category)
            .text_size(12.0)
            .padding([8.0, 10.0])
            .style(pick_style)
            .menu_style(menu_style),
        pick_list(data::SORTS, Some(app.sort), Message::Sort)
            .text_size(12.0)
            .padding([8.0, 10.0])
            .style(pick_style)
            .menu_style(menu_style),
        icon_button(icons::REFRESH_CW, 32.0, Message::Refresh),
        icon_button(
            icons::ELLIPSIS,
            32.0,
            Message::Notice("Дополнительные действия пока не подключены"),
        ),
    ]
    .spacing(6.0)
    .align_y(Center);

    let query = app.search.trim().to_lowercase();
    let mut shown: Vec<&'static Mod> = catalog
        .iter()
        .copied()
        .filter(|m| is_installed(m) == (app.section == Section::Installed))
        .filter(|m| app.source.is_none_or(|source| m.source == source))
        .filter(|m| app.category == data::ALL_CATEGORIES || m.category == app.category)
        .filter(|m| {
            query.is_empty()
                || format!("{} {} {} {}", m.name, m.author, m.desc, m.slug)
                    .to_lowercase()
                    .contains(&query)
        })
        .collect();

    match app.sort {
        data::SORT_UPDATED => shown.sort_by(|a, b| b.updated.cmp(a.updated)),
        data::SORT_NAME => shown.sort_by(|a, b| a.name.cmp(b.name)),
        data::SORT_SIZE => shown.sort_by(|a, b| b.size_kb.cmp(&a.size_kb)),
        _ => shown.sort_by(|a, b| b.downloads_k.cmp(&a.downloads_k)),
    }

    let mut content = column![column![sections, divider()].spacing(0.0), toolbar].spacing(12.0);

    if shown.is_empty() {
        content = content.push(placeholder(
            "Ничего не найдено",
            "Измените поиск или фильтры.",
            None,
        ));
    } else {
        let cards: Vec<Element<'a, Message>> = shown
            .into_iter()
            .map(|m| mod_card::view(app, profile, m))
            .collect();
        content = content.push(grid(cards));
    }

    let filtered =
        !query.is_empty() || app.source.is_some() || app.category != data::ALL_CATEGORIES;

    // Рекомендации, пока в сборке мало модов.
    if app.section == Section::Installed && !filtered && installed_count > 0 && installed_count <= 3
    {
        let mut suggested: Vec<&'static Mod> = catalog
            .iter()
            .copied()
            .filter(|m| !is_installed(m))
            .filter(|m| {
                !m.conflicts_with
                    .iter()
                    .any(|c| profile.installed.iter().any(|i| i.slug == *c))
            })
            .collect();
        suggested.sort_by(|a, b| b.downloads_k.cmp(&a.downloads_k));
        suggested.truncate(COLUMNS);

        if !suggested.is_empty() {
            let cards: Vec<Element<'a, Message>> =
                suggested.into_iter().map(mod_card::suggestion).collect();
            content = content
                .push(divider())
                .push(
                    row![
                        text("Рекомендуемые из каталога")
                            .size(11.5)
                            .font(typography::SEMIBOLD),
                        Space::new().width(Fill),
                        button(text("Весь каталог").size(11.0))
                            .padding(2.0)
                            .style(button::text)
                            .on_press(Message::Section(Section::Catalog)),
                    ]
                    .align_y(Center),
                )
                .push(grid(cards));
        }
    }

    content.into()
}

/// Раскладывает карточки по три в ряд.
fn grid(cards: Vec<Element<'_, Message>>) -> Element<'_, Message> {
    let mut rows = column![].spacing(spacing::GAP);
    let mut cards = cards.into_iter().peekable();

    while cards.peek().is_some() {
        let mut line = row![].spacing(spacing::GAP);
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

fn source_switch<'a>(current: Option<Source>) -> Element<'a, Message> {
    let option = |label: &'static str, value: Option<Source>| {
        let active = current == value;
        button(text(label).size(11.5).font(typography::MEDIUM))
            .padding([5.0, 10.0])
            .style(move |_, status| button::Style {
                background: (active || status == button::Status::Hovered)
                    .then(|| alpha(Color::WHITE, if active { 0.09 } else { 0.05 }).into()),
                text_color: if active {
                    colors::TEXT_PRIMARY
                } else {
                    colors::TEXT_MUTED
                },
                border: Border {
                    radius: 6.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
            .on_press(Message::Source(value))
    };

    container(
        row![
            option("Все", None),
            option(Source::Modrinth.label(), Some(Source::Modrinth)),
            option(Source::CurseForge.label(), Some(Source::CurseForge)),
        ]
        .spacing(2.0),
    )
    .padding(3.0)
    .style(boxed(colors::ELEVATED, colors::BORDER, spacing::RADIUS))
    .into()
}

fn placeholder<'a>(
    title: &'static str,
    description: &'static str,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut content = column![
        text(title).size(14.0).font(typography::SEMIBOLD),
        text(description).size(12.0).color(colors::TEXT_MUTED),
    ]
    .spacing(8.0)
    .align_x(Center);

    if let Some(action) = action {
        content = content.push(action);
    }

    container(content)
        .center_x(Fill)
        .center_y(280.0)
        .style(boxed(
            Color::TRANSPARENT,
            colors::CARD_BORDER,
            spacing::RADIUS_CARD,
        ))
        .into()
}

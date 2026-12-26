use iced::widget::{Space, button, column, container, row, text};
use iced::{Center, Color, Element, Fill};

use crate::app::Tessera;
use crate::data::{self, Installed, Mod, Profile};
use crate::message::Message;
use crate::theme::colors::{self, alpha};
use crate::theme::{spacing, typography};
use crate::ui::components::common::{boxed, divider, icon, icon_button, outline, tile};
use crate::ui::icons;

/// Две буквы для плитки мода: «Fabric API» → FA, «Sodium» → So.
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    match (words.next(), words.next()) {
        (Some(a), Some(b)) => a.chars().take(1).chain(b.chars().take(1)).collect(),
        _ => name.chars().take(2).collect(),
    }
}

fn badge<'a>(data: &'static [u8], label: String, color: Color) -> Element<'a, Message> {
    container(
        row![
            icon(data, 10.5, color),
            text(label).size(10.5).font(typography::MEDIUM).color(color),
        ]
        .spacing(4.0)
        .align_y(Center),
    )
    .padding([2.0, 6.0])
    .style(boxed(alpha(color, 0.08), alpha(color, 0.35), 6.0))
    .into()
}

fn labelled<'a>(
    data: &'static [u8],
    label: &'static str,
    color: Color,
    on_press: Message,
) -> Element<'a, Message> {
    button(
        row![
            icon(data, 12.0, color),
            text(label).size(11.5).font(typography::MEDIUM),
        ]
        .spacing(6.0)
        .align_y(Center),
    )
    .height(28.0)
    .padding([7.0, 8.0])
    .style(outline(color, colors::CARD_BORDER))
    .on_press(on_press)
    .into()
}

pub fn view<'a>(
    app: &'a Tessera,
    profile: &'a Profile,
    item: &'static Mod,
) -> Element<'a, Message> {
    let installed: Option<&Installed> = profile.installed.iter().find(|i| i.slug == item.slug);
    let enabled = installed.is_none_or(|i| i.enabled);
    let has_update = installed
        .zip(item.update)
        .is_some_and(|(i, new)| i.version != new);
    let details = installed.is_some() && app.details == Some(item.slug);

    let name_of = |slug: &str| data::find_mod(profile.loader, slug).map_or("?", |m| m.name);
    let is_installed = |slug: &str| profile.installed.iter().any(|i| i.slug == slug);
    let is_active = |slug: &str| {
        profile
            .installed
            .iter()
            .any(|i| i.slug == slug && i.enabled)
    };

    let missing: Vec<&str> = item
        .depends_on
        .iter()
        .copied()
        .filter(|slug| {
            if installed.is_some() {
                !is_active(slug)
            } else {
                !is_installed(slug)
            }
        })
        .collect();
    let conflicts: Vec<&str> = item
        .conflicts_with
        .iter()
        .copied()
        .filter(|slug| is_installed(slug))
        .collect();

    let title_color = if enabled {
        colors::TEXT_PRIMARY
    } else {
        colors::TEXT_FAINT
    };
    let version = installed.map_or(item.version, |i| i.version);

    let head = row![
        tile(initials(item.name), item.tone, 34.0),
        column![
            row![
                text(item.name)
                    .size(13.5)
                    .font(typography::SEMIBOLD)
                    .color(title_color)
                    .width(Fill),
                text(item.source.label())
                    .size(10.5)
                    .color(colors::TEXT_FAINT),
            ],
            row![
                text(item.author).size(11.5).color(colors::TEXT_MUTED),
                text("·").size(11.5).color(colors::TEXT_FAINT),
                text(version)
                    .size(10.5)
                    .font(typography::MONO)
                    .color(colors::TEXT_MUTED),
            ]
            .spacing(5.0)
            .align_y(Center),
        ]
        .spacing(3.0),
    ]
    .spacing(12.0);

    let description = container(text(item.desc).size(12.0).color(if enabled {
        colors::TEXT_SECONDARY
    } else {
        colors::TEXT_FAINT
    }))
    .height(36.0)
    .clip(true);

    let mut badges = row![].spacing(6.0);
    if installed.is_some() && enabled {
        badges = badges.push(badge(icons::CHECK, "Установлено".into(), colors::SAGE));
    }
    if !enabled {
        badges = badges.push(badge(icons::POWER, "Отключено".into(), colors::TEXT_MUTED));
    }
    if has_update {
        badges = badges.push(badge(
            icons::CIRCLE_ARROW_UP,
            "Есть обновление".into(),
            colors::WARNING,
        ));
    }
    if !missing.is_empty() {
        let names: Vec<&str> = missing.iter().map(|s| name_of(s)).collect();
        let color = if installed.is_some() {
            colors::DANGER
        } else {
            colors::WARNING
        };
        badges = badges.push(badge(
            icons::LINK_2,
            format!("Требует: {}", names.join(", ")),
            color,
        ));
    }
    if !conflicts.is_empty() {
        let names: Vec<&str> = conflicts.iter().map(|s| name_of(s)).collect();
        badges = badges.push(badge(
            icons::TRIANGLE_ALERT,
            format!("Конфликт: {}", names.join(", ")),
            colors::DANGER,
        ));
    }

    let stats = row![
        text(item.size).size(11.0).color(colors::TEXT_MUTED),
        text("·").size(11.0).color(colors::TEXT_FAINT),
        icon(icons::DOWNLOAD, 11.0, colors::TEXT_MUTED),
        text(item.downloads).size(11.0).color(colors::TEXT_MUTED),
    ]
    .spacing(5.0)
    .align_y(Center);

    let mut actions = row![].spacing(6.0).align_y(Center);
    if installed.is_none() {
        actions = actions.push(labelled(
            icons::DOWNLOAD,
            "Установить",
            colors::TEXT_PRIMARY,
            Message::Install(item.slug),
        ));
    } else if app.more == Some(item.slug) {
        actions = actions
            .push(labelled(
                icons::TRASH_2,
                "Удалить из сборки",
                colors::DANGER,
                Message::Uninstall(item.slug),
            ))
            .push(icon_button(icons::X, 28.0, Message::ToggleMore(item.slug)));
    } else {
        if has_update {
            actions = actions.push(labelled(
                icons::CIRCLE_ARROW_UP,
                "Обновить",
                colors::WARNING,
                Message::Update(item.slug),
            ));
        }
        if !missing.is_empty() {
            // Установка самого мода доберёт недостающее, а выключенное включаем.
            let message = missing
                .iter()
                .find(|slug| is_installed(slug))
                .and_then(|slug| data::find_mod(profile.loader, slug))
                .map(|m| Message::ToggleMod(m.slug))
                .or_else(|| {
                    data::find_mod(profile.loader, missing[0]).map(|m| Message::Install(m.slug))
                });
            if let Some(message) = message {
                actions = actions.push(labelled(
                    icons::DOWNLOAD,
                    "Исправить",
                    colors::DANGER,
                    message,
                ));
            }
        }
        actions = actions
            .push(icon_button(
                icons::POWER,
                28.0,
                Message::ToggleMod(item.slug),
            ))
            .push(icon_button(
                icons::SETTINGS,
                28.0,
                Message::ToggleDetails(item.slug),
            ))
            .push(icon_button(
                icons::ELLIPSIS,
                28.0,
                Message::ToggleMore(item.slug),
            ));
    }

    let footer = row![stats, Space::new().width(Fill), actions].align_y(Center);

    let mut content = column![head, description, badges, divider(), footer].spacing(9.0);

    if details {
        let needs = if item.depends_on.is_empty() {
            "нет зависимостей".to_string()
        } else {
            item.depends_on
                .iter()
                .map(|s| name_of(s))
                .collect::<Vec<_>>()
                .join(", ")
        };
        content = content.push(divider()).push(
            text(format!("обновлён: {}\nнужны: {needs}", item.updated))
                .size(10.5)
                .font(typography::MONO)
                .color(colors::TEXT_MUTED),
        );
    }

    let border = if details {
        colors::ACCENT
    } else if has_update {
        alpha(colors::WARNING, 0.5)
    } else {
        colors::CARD_BORDER
    };

    let card = container(content).width(Fill).padding(14.0).style(boxed(
        colors::CARD,
        border,
        spacing::RADIUS_CARD,
    ));

    // Карточка с раскрытыми деталями растёт по содержимому.
    if details {
        card.into()
    } else {
        card.height(spacing::CARD_HEIGHT).into()
    }
}

/// Узкая карточка для блока «Рекомендуемые».
pub fn suggestion<'a>(item: &'static Mod) -> Element<'a, Message> {
    let content = row![
        tile(initials(item.name), item.tone, 30.0),
        column![
            text(item.name).size(11.5).font(typography::MEDIUM),
            text(format!("{} · {}", item.category, item.size))
                .size(10.5)
                .color(colors::TEXT_MUTED),
        ]
        .spacing(2.0)
        .width(Fill),
        button(text("Установить").size(11.0).font(typography::MEDIUM))
            .padding([6.0, 10.0])
            .style(outline(colors::TEXT_PRIMARY, colors::CARD_BORDER))
            .on_press(Message::Install(item.slug)),
    ]
    .spacing(10.0)
    .align_y(Center);

    container(content)
        .width(Fill)
        .padding(10.0)
        .style(boxed(colors::CARD, colors::CARD_BORDER, 10.0))
        .into()
}

use iced::widget::{Space, button, column, container, row, text};
use iced::{Center, Color, Element, Fill, FillPortion};

use crate::anim::Anim;
use crate::app::{Tessera, clock};
use crate::message::{Message, Tab};
use crate::model::{Build, InstalledMod, Kind, Server};
use crate::theme::*;
use crate::ui::widgets::scroll;
use crate::ui::widgets::{labelled, line, logo, switch};
use crate::ui::{icons, style};

pub fn title<'a>(label: &'a str, kicker: &'a str) -> Element<'a, Message> {
    row![
        text(label).size(12.0).font(SEMIBOLD),
        text(kicker).size(9.0).font(MONO).color(TEXT_MUTED),
    ]
    .spacing(7.0)
    .align_y(Center)
    .into()
}

fn link<'a>(label: &'a str, message: Message) -> Element<'a, Message> {
    button(text(label).size(11.0))
        .padding([3.0, 6.0])
        .style(style::ghost(TEXT_SECONDARY))
        .on_press(message)
        .into()
}

fn panel<'a>(
    head: Element<'a, Message>,
    body: Element<'a, Message>,
) -> iced::widget::Container<'a, Message> {
    container(column![container(head).height(26.0).center_y(26.0), line(), body].spacing(9.0))
        .width(Fill)
        .padding([13.0, 14.0])
        .style(style::boxed(CARD, Color::TRANSPARENT, 11.0))
}

pub fn view<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    row![
        container(modules(app, build)).width(FillPortion(145)),
        column![quick_server(app), activity(app)]
            .spacing(10.0)
            .width(FillPortion(100)),
    ]
    .spacing(12.0)
    .height(Fill)
    .into()
}

fn modules<'a>(app: &'a Tessera, build: &'a Build) -> Element<'a, Message> {
    let updates = app
        .updates
        .keys()
        .filter(|(id, _, _)| *id == build.id)
        .count();
    let mut head = row![
        title(
            tr!("Модули активной сборки", "Active build modules"),
            "SNAPSHOT"
        ),
        Space::new().width(Fill),
    ]
    .spacing(8.0)
    .align_y(Center);
    if updates > 0 {
        head = head.push(
            button(
                row![
                    crate::ui::widgets::icon(icons::CLOCK, 11.0, WARN),
                    text(trf!("Обновить · {updates}", "Update · {updates}"))
                        .size(10.5)
                        .font(MONO),
                ]
                .spacing(6.0)
                .align_y(Center),
            )
            .padding([5.0, 10.0])
            .style(|_, _| iced::widget::button::Style {
                background: Some(Color { a: 0.09, ..WARN }.into()),
                text_color: WARN,
                border: iced::border::rounded(7.0),
                ..Default::default()
            })
            .on_press(Message::UpdateAll),
        );
    }
    head = head.push(link(
        tr!("Все моды →", "All mods →"),
        Message::BuildTab(Tab::Content),
    ));

    let body: Element<'a, Message> = if !build.mods.iter().any(|m| m.kind == Kind::Mod) {
        column![
            text(tr!(
                "В этой сборке пока нет модов.",
                "This build has no mods yet."
            ))
            .size(11.5)
            .color(TEXT_MUTED),
            button(labelled(
                icons::PLUS,
                tr!("Открыть контент", "Open content"),
                TEXT
            ))
            .padding([7.0, 11.0])
            .style(style::filled(BADGE, TEXT))
            .on_press(Message::BuildTab(Tab::Content)),
        ]
        .spacing(10.0)
        .into()
    } else {
        let mut list = column![].spacing(7.0);
        for item in build.mods.iter().filter(|m| m.kind == Kind::Mod) {
            list = list.push(module_row(app, build, item));
        }
        scroll(list).height(Fill).into()
    };

    panel(head.into(), body).height(Fill).into()
}

fn module_row<'a>(
    app: &'a Tessera,
    build: &'a Build,
    item: &'a InstalledMod,
) -> Element<'a, Message> {
    let version = if crate::backend::files::is_local(&item.slug) {
        tr!("локальный файл", "local file")
    } else if item.version.is_empty() {
        tr!("версия подберётся при запуске", "version chosen at launch")
    } else {
        &item.version
    };
    let meta = if item.author.is_empty() {
        version.to_string()
    } else {
        format!("{} · {version}", item.author)
    };
    let mut content = row![
        logo(app, item.icon_url.as_deref(), &item.name, 28.0, 1.0),
        column![
            text(&item.name).size(12.0).font(SEMIBOLD),
            text(meta).size(10.0).font(MONO).color(TEXT_MUTED),
        ]
        .spacing(2.0)
        .width(Fill),
    ]
    .spacing(9.0)
    .align_y(Center);
    if app
        .updates
        .contains_key(&(build.id, item.kind, item.slug.clone()))
    {
        content = content.push(
            container(text("Update").size(9.5).font(MONO).color(WARN))
                .padding([2.0, 6.0])
                .style(style::boxed(
                    Color { a: 0.09, ..WARN },
                    Color::TRANSPARENT,
                    4.0,
                )),
        );
    }
    let slug = item.slug.clone();
    let rest = if item.enabled { 1.0 } else { 0.0 };
    let position = app
        .anims
        .value_or(&Anim::Switch(build.id, item.slug.clone()), rest);
    content = content.push(switch(
        position,
        26.0,
        15.0,
        Message::ToggleMod(item.kind, slug),
    ));
    container(content)
        .width(Fill)
        .padding([7.0, 8.0])
        .style(style::boxed(INSET, Color::TRANSPARENT, 8.0))
        .into()
}

fn quick_server(app: &Tessera) -> Element<'_, Message> {
    let head = row![
        title(tr!("Быстрый сервер", "Quick server"), "PINNED"),
        Space::new().width(Fill),
        link(
            tr!("Все серверы →", "All servers →"),
            if app.servers_open {
                Message::Escape
            } else {
                Message::ToggleServers
            },
        ),
    ]
    .align_y(Center);

    let servers = &app.library.servers;
    let server: Option<&Server> = servers.iter().find(|s| s.pinned).or(servers.first());
    let body: Element<'_, Message> = match server {
        None => text(tr!("Серверов пока нет.", "No servers yet."))
            .size(11.5)
            .color(TEXT_MUTED)
            .into(),
        Some(server) => {
            let mut note = app
                .build(server.build)
                .map(|b| format!("{} {}", b.name, b.mc))
                .unwrap_or_default();
            match app.online.get(&server.address) {
                Some(Some(status)) => note.push_str(&format!(" · {}", status.label())),
                Some(None) => note.push_str(tr!(" · не отвечает", " · not responding")),
                None => {}
            }
            let letter = server
                .address
                .chars()
                .next()
                .unwrap_or('?')
                .to_ascii_uppercase();
            container(
                row![
                    container(text(letter.to_string()).size(10.0).font(BOLD))
                        .center_x(22.0)
                        .center_y(22.0)
                        .style(style::boxed(BADGE, Color::TRANSPARENT, 5.0)),
                    column![
                        text(&server.address).size(11.5).font(MEDIUM),
                        text(note).size(10.0).font(MONO).color(TEXT_MUTED),
                    ]
                    .spacing(2.0)
                    .width(Fill),
                    button(text(tr!("Войти", "Join")).size(10.5).font(MEDIUM))
                        .padding([4.0, 9.0])
                        .style(style::ghost(PRIMARY))
                        .on_press(Message::Join(server.address.clone())),
                ]
                .spacing(8.0)
                .align_y(Center),
            )
            .padding([8.0, 10.0])
            .style(style::boxed(INSET, Color::TRANSPARENT, 8.0))
            .into()
        }
    };

    panel(head.into(), body).into()
}

fn activity(app: &Tessera) -> Element<'_, Message> {
    let mut list = column![].spacing(7.0);
    if app.library.activity.is_empty() {
        list = list.push(
            text(tr!(
                "Здесь появятся запуски и изменения модов.",
                "Launches and mod changes will show up here."
            ))
            .size(11.0)
            .color(TEXT_MUTED),
        );
    }
    for entry in app.library.activity.iter().rev() {
        list = list.push(
            row![
                text(clock(entry.time))
                    .size(9.5)
                    .font(MONO)
                    .color(TEXT_MUTED)
                    .width(34.0),
                text(crate::i18n::word(&entry.text))
                    .size(11.0)
                    .color(TEXT_SECONDARY),
                text(&entry.subject)
                    .size(11.0)
                    .font(SEMIBOLD)
                    .color(if entry.warn { WARN } else { TEXT_SECONDARY }),
            ]
            .spacing(8.0)
            .align_y(Center),
        );
    }
    panel(
        title(tr!("Недавние действия", "Recent activity"), "LOG"),
        scroll(list).width(Fill).height(Fill).into(),
    )
    .height(Fill)
    .into()
}

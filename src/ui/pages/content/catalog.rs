use iced::widget::{button, column, container, row, text};
use iced::{Center, Element, Fill};

use super::card::{Card, LOGO, card};
use super::filters::filters;
use crate::anim::Anim;
use crate::app::Tessera;
use crate::backend::modrinth::Hit;
use crate::message::{Message, Section};
use crate::model::{Build, Kind};
use crate::theme::*;
use crate::ui::widgets::{downloads, empty, icon, labelled, logo, scroll};
use crate::ui::{icons, style};

pub(super) const RIGHT_GAP: iced::Padding = iced::Padding {
    top: 0.0,
    right: 10.0,
    bottom: 0.0,
    left: 0.0,
};

pub(super) fn catalog<'a>(app: &'a Tessera, build: Option<&'a Build>) -> Element<'a, Message> {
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

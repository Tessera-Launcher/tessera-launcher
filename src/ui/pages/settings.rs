use iced::widget::{button, column, container, row, text};
use iced::{Center, Color, Element, Fill};

use crate::app::Tessera;
use crate::backend::folders;
use crate::message::{Folder, Message};
use crate::model::Account;
use crate::theme::*;
use crate::ui::pages::build::PAD;
use crate::ui::style;
use crate::ui::widgets::head;
use crate::ui::widgets::scroll;

fn section<'a>(title: &'a str, body: Element<'a, Message>) -> Element<'a, Message> {
    container(column![text(title).size(13.0).font(SEMIBOLD), body].spacing(12.0))
        .width(Fill)
        .padding(18.0)
        .style(style::boxed(CARD, Color::TRANSPARENT, 10.0))
        .into()
}

fn action<'a>(label: &'a str, message: Option<Message>) -> Element<'a, Message> {
    button(text(label).size(11.5).font(SEMIBOLD))
        .padding([8.0, 14.0])
        .style(style::filled(BADGE, TEXT))
        .on_press_maybe(message)
        .into()
}

fn small<'a>(label: &'a str, message: Message) -> Element<'a, Message> {
    button(text(label).size(11.0).font(MEDIUM))
        .padding([5.0, 10.0])
        .style(style::ghost(TEXT))
        .on_press(message)
        .into()
}

fn account_row<'a>(app: &'a Tessera, account: &'a Account) -> Element<'a, Message> {
    let active = app.account.as_ref().is_some_and(|p| p.uuid == account.uuid);
    let mut line = row![
        app.account_avatar(&account.uuid)
            .map(|handle| head(handle, 32.0)),
        column![
            text(&account.name).size(12.5).font(MEDIUM),
            text(&account.uuid).size(10.0).font(MONO).color(TEXT_MUTED),
        ]
        .spacing(2.0)
        .width(Fill),
    ]
    .spacing(12.0)
    .align_y(Center);
    line = line.push(if active {
        Element::from(text("Активный").size(11.0).color(PRIMARY))
    } else {
        action(
            "Выбрать",
            Some(Message::SwitchAccount(account.uuid.clone())),
        )
    });
    line.push(small("Выйти", Message::SignOut(account.uuid.clone())))
        .into()
}

fn accounts(app: &Tessera) -> Element<'_, Message> {
    let mut list = column![].spacing(10.0);
    if app.library.accounts.is_empty() {
        list = list.push(text("Вход не выполнен.").size(12.0).color(TEXT_SECONDARY));
    }
    for account in &app.library.accounts {
        list = list.push(account_row(app, account));
    }
    let (label, message) = if app.library.accounts.is_empty() {
        ("Войти через Microsoft", Message::Account)
    } else {
        ("Добавить аккаунт", Message::AddAccount)
    };
    list.push(action(label, Some(message))).into()
}

fn folder_row<'a>(
    title: &'a str,
    path: String,
    folder: Folder,
    custom: bool,
    locked: bool,
) -> Element<'a, Message> {
    let mut line = row![
        column![
            text(title).size(12.0).font(MEDIUM),
            text(path).size(10.0).font(MONO).color(TEXT_MUTED),
        ]
        .spacing(2.0)
        .width(Fill),
        small("Открыть", Message::OpenLocation(folder)),
    ]
    .spacing(6.0)
    .align_y(Center);
    if custom && !locked {
        line = line.push(small("Сбросить", Message::ResetFolder(folder)));
    }
    if folder != Folder::Data {
        line = line.push(action(
            "Изменить",
            (!locked).then_some(Message::ChooseFolder(folder)),
        ));
    }
    line.into()
}

fn storage(app: &Tessera) -> Element<'_, Message> {
    let chosen = &app.library.folders;
    let shown = |path: std::path::PathBuf| path.display().to_string();
    let logs = chosen
        .logs
        .clone()
        .map_or("В папке каждой сборки".to_string(), shown);
    let mut list = column![
        folder_row(
            "Сборки",
            shown(folders::builds()),
            Folder::Builds,
            chosen.builds.is_some(),
            app.moving,
        ),
        folder_row(
            "Кэш: Java и значки",
            shown(folders::cache()),
            Folder::Cache,
            chosen.cache.is_some(),
            app.moving,
        ),
        folder_row(
            "Логи запуска",
            logs,
            Folder::Logs,
            chosen.logs.is_some(),
            app.moving,
        ),
        folder_row(
            "Настройки лаунчера",
            shown(folders::default_builds()),
            Folder::Data,
            false,
            true,
        ),
    ]
    .spacing(12.0);
    if app.moving {
        list = list.push(
            text("Переносим сборки, не закрывайте лаунчер…")
                .size(11.0)
                .color(WARN),
        );
    }
    list.into()
}

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let content = column![
        text("Настройки").size(18.0).font(BOLD),
        section("Аккаунты Microsoft", accounts(app)),
        section("Папки", storage(app)),
    ]
    .spacing(12.0)
    .max_width(720.0);

    scroll(container(content).width(Fill).padding(PAD))
        .height(Fill)
        .into()
}

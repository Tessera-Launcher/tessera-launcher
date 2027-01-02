use std::fmt;

use iced::widget::{button, column, container, pick_list, row, text};
use iced::{Center, Color, Element, Fill};

use crate::app::Tessera;
use crate::backend::folders;
use crate::message::{Folder, Message};
use crate::model::{Account, Language, LogLevel};
use crate::theme::*;
use crate::ui::pages::build::PAD;
use crate::ui::style;
use crate::ui::widgets::scroll;
use crate::ui::widgets::{head, switch};

fn section<'a>(title: &'a str, body: Element<'a, Message>) -> Element<'a, Message> {
    container(column![text(title).size(13.0).font(SEMIBOLD), body].spacing(12.0))
        .width(Fill)
        .padding(18.0)
        .style(style::boxed(SURFACE, Color::TRANSPARENT, 10.0))
        .into()
}

fn action<'a>(label: &'a str, message: Option<Message>) -> Element<'a, Message> {
    button(text(label).size(11.5).font(UI))
        .padding([8.0, 14.0])
        .style(style::filled(BADGE, TEXT))
        .on_press_maybe(message)
        .into()
}

fn small<'a>(label: &'a str, message: Message) -> Element<'a, Message> {
    button(text(label).size(11.0).font(UI))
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
            text(&account.uuid).size(10.0).color(TEXT_MUTED),
        ]
        .spacing(2.0)
        .width(Fill),
    ]
    .spacing(12.0)
    .align_y(Center);
    line = line.push(if active {
        Element::from(text(tr!("Активный", "Active")).size(11.0).color(ACCENT))
    } else {
        action(
            tr!("Выбрать", "Select"),
            Some(Message::SwitchAccount(account.uuid.clone())),
        )
    });
    line.push(small(
        tr!("Выйти", "Sign out"),
        Message::SignOut(account.uuid.clone()),
    ))
    .into()
}

fn accounts(app: &Tessera) -> Element<'_, Message> {
    let mut list = column![].spacing(10.0);
    if app.library.accounts.is_empty() {
        list = list.push(
            text(tr!("Вход не выполнен.", "Not signed in."))
                .size(12.0)
                .color(TEXT_SECONDARY),
        );
    }
    for account in &app.library.accounts {
        list = list.push(account_row(app, account));
    }
    let (label, message) = if app.library.accounts.is_empty() {
        (
            tr!("Войти через Microsoft", "Sign in with Microsoft"),
            Message::Account,
        )
    } else {
        (tr!("Добавить аккаунт", "Add account"), Message::AddAccount)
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
            text(path).size(10.0).color(TEXT_MUTED),
        ]
        .spacing(2.0)
        .width(Fill),
        small(tr!("Открыть", "Open"), Message::OpenLocation(folder)),
    ]
    .spacing(6.0)
    .align_y(Center);
    if custom && !locked {
        line = line.push(small(
            tr!("Сбросить", "Reset"),
            Message::ResetFolder(folder),
        ));
    }
    if folder != Folder::Data {
        line = line.push(action(
            tr!("Изменить", "Change"),
            (!locked).then_some(Message::ChooseFolder(folder)),
        ));
    }
    line.into()
}

fn storage(app: &Tessera) -> Element<'_, Message> {
    let chosen = &app.library.folders;
    let shown = |path: std::path::PathBuf| path.display().to_string();
    let logs = chosen.logs.clone().map_or(
        tr!("В папке каждой сборки", "Inside each build folder").to_string(),
        shown,
    );
    let mut list = column![
        folder_row(
            tr!("Сборки", "Builds"),
            shown(folders::builds()),
            Folder::Builds,
            chosen.builds.is_some(),
            app.moving,
        ),
        folder_row(
            tr!("Кэш: Java и значки", "Cache: Java and icons"),
            shown(folders::cache()),
            Folder::Cache,
            chosen.cache.is_some(),
            app.moving,
        ),
        folder_row(
            tr!("Логи запуска", "Launch logs"),
            logs,
            Folder::Logs,
            chosen.logs.is_some(),
            app.moving,
        ),
        folder_row(
            tr!("Настройки лаунчера", "Launcher settings"),
            shown(folders::default_builds()),
            Folder::Data,
            false,
            true,
        ),
    ]
    .spacing(12.0);
    if app.moving {
        list = list.push(
            text(tr!(
                "Переносим сборки, не закрывайте лаунчер…",
                "Moving builds, don't close the launcher…"
            ))
            .size(11.0)
            .color(WARN),
        );
    }
    list.into()
}

const EVERY: [Every; 5] = [Every(0), Every(15), Every(30), Every(60), Every(300)];
const TIMEOUTS: [Timeout; 4] = [Timeout(1), Timeout(3), Timeout(5), Timeout(10)];
const LANGUAGES: [Tongue; 3] = [
    Tongue(Language::System),
    Tongue(Language::Russian),
    Tongue(Language::English),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tongue(Language);

impl fmt::Display for Tongue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            Language::System => tr!("Как в системе", "System"),
            Language::Russian => "Русский",
            Language::English => "English",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Detail(LogLevel);

const LEVELS: [Detail; 4] = [
    Detail(LogLevel::Errors),
    Detail(LogLevel::Warnings),
    Detail(LogLevel::Info),
    Detail(LogLevel::Debug),
];

impl fmt::Display for Detail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            LogLevel::Errors => tr!("Только ошибки", "Errors only"),
            LogLevel::Warnings => tr!("Ошибки и предупреждения", "Errors and warnings"),
            LogLevel::Info => tr!("Обычный", "Normal"),
            LogLevel::Debug => tr!("Подробный", "Detailed"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Every(u16);

impl fmt::Display for Every {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            0 => f.write_str(tr!("Только при открытии", "Only on opening")),
            seconds if seconds < 60 => f.write_str(&trf!("{seconds} с", "{seconds} s")),
            seconds => f.write_str(&trf!("{} мин", "{} min", seconds / 60)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Timeout(u8);

impl fmt::Display for Timeout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&trf!("{} с", "{} s", self.0))
    }
}

fn setting<'a>(label: &'a str, control: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    row![text(label).size(12.0).width(Fill), control.into()]
        .spacing(10.0)
        .align_y(Center)
        .into()
}

fn choice<'a, T>(
    options: &'a [T],
    selected: T,
    on_select: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message>
where
    T: ToString + PartialEq + Clone + 'a,
{
    pick_list(options, Some(selected), on_select)
        .font(UI)
        .width(190.0)
        .text_size(11.5)
        .padding([7.0, 10.0])
        .style(style::select)
        .menu_style(style::options)
        .into()
}

fn toggle<'a>(shown: bool, pinned: bool) -> Element<'a, Message> {
    let position = if shown { 1.0 } else { 0.0 };
    switch(position, 36.0, 20.0, Message::ToggleSection(pinned))
}

fn interface(app: &Tessera) -> Element<'_, Message> {
    setting(
        tr!("Язык", "Language"),
        choice(&LANGUAGES, Tongue(app.library.prefs.language), |t| {
            Message::SetLanguage(t.0)
        }),
    )
}

fn diagnostics(app: &Tessera) -> Element<'_, Message> {
    column![
        setting(
            tr!("Уровень логирования", "Log level"),
            choice(&LEVELS, Detail(app.library.prefs.log_level), |d| {
                Message::SetLogLevel(d.0)
            }),
        ),
        row![
            action(
                tr!("Открыть папку логов", "Open logs folder"),
                Some(Message::OpenLogs)
            ),
            action(
                tr!("Экспортировать отчёт", "Export report"),
                Some(Message::ExportReport)
            ),
        ]
        .spacing(8.0),
        text(tr!(
            "Отчёт содержит логи, список сборок и сведения о системе. Токены и имена аккаунтов скрываются.",
            "The report holds logs, your builds and system details. Tokens and account names are hidden."
        ))
        .size(11.0)
        .color(TEXT_MUTED),
    ]
    .spacing(10.0)
    .into()
}

fn servers(app: &Tessera) -> Element<'_, Message> {
    let prefs = app.library.prefs;
    column![
        setting(
            tr!("Как часто проверять пинг", "Ping interval"),
            choice(&EVERY, Every(prefs.ping_every), |e| Message::PingEvery(e.0)),
        ),
        setting(
            tr!("Сколько ждать ответа", "Ping timeout"),
            choice(&TIMEOUTS, Timeout(prefs.ping_timeout), |t| {
                Message::PingTimeout(t.0)
            }),
        ),
        setting(
            tr!("Показывать закреплённые", "Show pinned"),
            toggle(prefs.show_pinned, true),
        ),
        setting(
            tr!("Показывать недавние", "Show recent"),
            toggle(prefs.show_recent, false),
        ),
    ]
    .spacing(12.0)
    .into()
}

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let content = column![
        text(tr!("Настройки", "Settings")).size(18.0).font(BOLD),
        section(
            tr!("Аккаунты Microsoft", "Microsoft accounts"),
            accounts(app)
        ),
        section(tr!("Интерфейс", "Interface"), interface(app)),
        section(tr!("Серверы", "Servers"), servers(app)),
        section(tr!("Папки", "Folders"), storage(app)),
        section(tr!("Диагностика", "Diagnostics"), diagnostics(app)),
    ]
    .spacing(12.0)
    .max_width(720.0);

    scroll(container(content).width(Fill).padding(PAD))
        .height(Fill)
        .into()
}

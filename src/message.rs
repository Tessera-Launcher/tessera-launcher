use iced::{Point, Size, window};

use crate::anim::Anim;

use crate::backend::account::AuthStep;
use crate::backend::game::GameEvent;
use crate::backend::modrinth::Hit;
use crate::backend::ping::Status;
use crate::model::{Gc, InstalledMod, Loader};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Build,
    Library,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Content,
    Runtime,
    Logs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Installed,
    Catalog,
}

#[derive(Debug, Clone)]
pub enum Field {
    Name(String),
    Loader(Loader),
    LoaderVersion(String),
    Minecraft(String),
    Group(String),
    Gc(Gc),
    Memory(u8),
}

#[derive(Debug, Clone)]
pub enum Message {
    // Окно
    WindowReady(Option<window::Id>),
    WindowChanged(window::Id),
    WindowMaximized(window::Id, bool),
    WindowMode(window::Id, window::Mode),
    WindowPosition(Option<Point>),
    MonitorSize(window::Id, Option<Size>),
    DragWindow,
    ResizeWindow(window::Direction),
    Minimize,
    ToggleMaximize,
    Close,
    Escape,
    Tick,

    // Навигация
    Open(Page),
    OpenTab(u64),
    ShowBuild(u64),
    Hover(Anim, bool),
    Frame,
    UpdateAll,
    CloseTab(u64),
    BuildTab(Tab),
    ToggleServers,
    ToggleNotifications,

    // Контент сборки
    Section(Section),
    Search(String),
    Source(&'static str),
    Category(&'static str),
    Sort(&'static str),
    RunSearch(u64),
    SearchDone(u64, Result<Vec<Hit>, String>),
    Install(String),
    Installed(u64, Vec<String>, Result<Vec<InstalledMod>, String>),
    UpdatesFound(u64, Vec<(String, String)>),
    ToggleMod(String),
    DeleteMod(String),

    // Все сборки
    Group(Option<String>),
    LibrarySearch(String),
    NewGroup,
    GroupName(String),
    SaveGroup,

    // Окно настроек сборки
    NewBuild,
    EditBuild(u64),
    Form(Field),
    SaveBuild,
    DeleteBuild,
    CloseModal,

    // Версии и файлы модов
    GameVersions(Result<Vec<String>, String>),
    LoaderVersions(Loader, String, Result<Vec<String>, String>),
    Identified(u64, Vec<(String, InstalledMod)>),

    // Серверы
    NewServer,
    ServerAddress(String),
    ServerBuild(String),
    SaveServer,
    Pinged(String, Option<Status>),
    RemoveServer(String),

    // Игра
    Play(u64),
    Join(String),
    Stop,
    Stopped(Result<(), String>),
    Game(u64, GameEvent),

    // Аккаунт и настройки лаунчера
    Account,
    SignIn,
    SignOut,
    Auth(u64, AuthStep),
    Copy(String),
    Browse(String),
    OpenFolder(u64),
    OpenDataFolder,
}

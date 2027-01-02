use std::path::PathBuf;

use iced::{Point, Size, window};

use crate::anim::Anim;
use crate::backend::export::Summary;

use crate::backend::account::AuthStep;
use crate::backend::game::GameEvent;
use crate::backend::icons::Picture;
use crate::backend::java::Installed;
use crate::backend::modrinth::Found;
use crate::backend::mrpack::ImportEvent;
use crate::backend::ping::Status;
use crate::model::{Gc, InstalledMod, Kind, Language, Loader, LogLevel};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Build,
    Library,
    Packs,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Build,
    Account,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    Data,
    Builds,
    Cache,
    Logs,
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
    WindowReady(Option<window::Id>),
    WindowChanged(window::Id),
    WindowState(window::Id, bool),
    WindowSize(Size),
    SetLogLevel(LogLevel),
    OpenLogs,
    ExportReport,
    ReportSaved(Result<PathBuf, String>),
    WindowPosition(Option<Point>),
    MonitorSize(window::Id, Option<Size>),
    DragWindow,
    ResizeWindow(window::Direction),
    Minimize,
    ToggleMaximize,
    Close,
    Escape,
    Tick,

    Open(Page),
    PressTab(u64),
    DragTab(f32),
    DropTab,
    TabWidth(u64, f32),
    ShowBuild(u64),
    Hover(Anim, bool),
    Frame,
    UpdateAll,
    CloseTab(u64),
    BuildTab(Tab),
    ToggleServers,
    ToggleNotifications,

    Section(Section),
    Search(String),
    Category(&'static str),
    IncludeCategory(&'static str),
    ExcludeCategory(&'static str),
    ToggleClient,
    ToggleServer,
    ResetFilters,
    NextPage,
    PreviousPage,
    Sort(&'static str),
    SortInstalled(&'static str),
    RunSearch(u64),
    SearchDone(u64, Result<Found, String>),
    Install(Kind, String),
    Installed(u64, Vec<(Kind, String)>, Result<Vec<InstalledMod>, String>),
    UpdatesFound(u64, Vec<(Kind, String, String)>),
    ToggleMod(Kind, String),
    DeleteMod(Kind, String),
    ContentKind(Kind),

    OpenImport,
    ImportPath(String),
    PickPack,
    PackPicked(Result<Option<PathBuf>, String>),
    ImportFile,
    FileDropped(PathBuf),
    FileHover(bool),
    ModAdded(u64, String, Result<String, String>),
    InstallPack(String),
    Import(ImportEvent),

    Group(Option<String>),
    LibrarySearch(String),
    NewGroup,
    GroupName(String),
    SaveGroup,

    NewBuild,
    EditBuild(u64),
    PickAvatar,
    AvatarPicked(Result<Option<PathBuf>, String>),
    AvatarLoaded(Result<Vec<u8>, String>),
    RemoveAvatar,
    Form(Field),
    SaveBuild,
    DeleteBuild,
    CloseModal,

    GameVersions(Result<Vec<String>, String>),
    LoaderVersions(Loader, String, Result<Vec<String>, String>),
    Identified(u64, Kind, Vec<(String, InstalledMod)>),
    IconUrls(u64, Vec<(String, String)>),
    RetryVersions,
    Supported(Loader, Result<Vec<String>, String>),
    JavaScanned(Installed),
    IconLoaded(String, Option<Picture>),

    NewServer,
    ServerAddress(String),
    ServerBuild(String),
    SaveServer,
    Pinged(String, Option<Status>, Option<Picture>),
    ToggleMenu(Menu),
    MenuAction(Box<Message>),
    RemoveServer(String),

    Play(u64),
    Join(String),
    Stop,
    ShowLogs(u64),
    OpenExport(u64),
    ExportPath(String),
    ExportSettings(bool),
    ExportWorlds(bool),
    PickExport,
    ExportPicked(Result<Option<PathBuf>, String>),
    Export,
    Exported(String, Result<Summary, String>),
    Stopped(Result<(), String>),
    Game(u64, GameEvent),

    Account,
    SignIn,
    SignOut(String),
    Auth(u64, AuthStep),
    Copy(String),
    Browse(String),
    OpenFolder(u64),
    OpenLocation(Folder),
    ChooseFolder(Folder),
    FolderPicked(Folder, Result<Option<PathBuf>, String>),
    ResetFolder(Folder),
    BuildsMoved(Option<PathBuf>, Result<Vec<PathBuf>, String>),
    SetLanguage(Language),
    PingEvery(u16),
    PingTimeout(u8),
    PingDue,
    ToggleSection(bool),
    TogglePin(String),
    AddAccount,
    SwitchAccount(String),
}

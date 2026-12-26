use crate::data::{Section, Source, SubTab};

/// Все события интерфейса.
#[derive(Debug, Clone)]
pub enum Message {
    // Вкладки сборок
    SelectProfile(usize),
    CloseProfile(usize),
    TogglePin(usize),
    NewProfile,
    ToggleAllProfiles,

    // Серверы
    TogglePinnedServers,
    ToggleRecentServers,
    JoinServer(&'static str),

    // Запуск
    PlayPressed,
    CancelLaunch,
    Tick,

    // Разделы и фильтры
    SubTab(SubTab),
    Section(Section),
    Search(String),
    Source(Option<Source>),
    Category(&'static str),
    Sort(&'static str),
    Refresh,

    // Моды
    Install(&'static str),
    Uninstall(&'static str),
    Update(&'static str),
    UpdateAll,
    ToggleMod(&'static str),
    ToggleDetails(&'static str),
    ToggleMore(&'static str),

    // Настройки сборки
    OpenSettings,
    CloseSettings,
    SaveSettings,
    DraftName(String),
    DraftVersion(String),
    DraftMemory(f32),
    DraftJava(&'static str),

    // Кнопки, для которых пока нет настоящей логики
    Notice(&'static str),
    CloseMenus,
}

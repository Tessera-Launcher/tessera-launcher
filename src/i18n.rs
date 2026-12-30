use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::model::Language;

static ENGLISH: AtomicBool = AtomicBool::new(false);

macro_rules! tr {
    ($ru:literal, $en:literal) => {
        if $crate::i18n::english() { $en } else { $ru }
    };
}

macro_rules! trf {
    ($ru:literal, $en:literal $(, $($argument:tt)*)?) => {
        if $crate::i18n::english() {
            format!($en $(, $($argument)*)?)
        } else {
            format!($ru $(, $($argument)*)?)
        }
    };
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

pub fn apply(language: Language) {
    let english = match language {
        Language::Russian => false,
        Language::English => true,
        Language::System => !system_is_russian(),
    };
    ENGLISH.store(english, Ordering::Relaxed);
}

fn russian_locale(locale: &str) -> bool {
    let code = locale.split(['_', '-', '.']).next().unwrap_or_default();
    matches!(code, "" | "C" | "POSIX" | "ru" | "uk" | "be")
}

#[cfg(windows)]
fn system_is_russian() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    let language = unsafe { GetUserDefaultUILanguage() } & 0x3ff;
    matches!(language, 0x19 | 0x22 | 0x23)
}

#[cfg(not(windows))]
fn system_is_russian() -> bool {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    russian_locale(&locale)
}

const STORED: &[(&str, &str)] = &[
    ("Добавлен в папку вручную.", "Added to the folder by hand."),
    ("Установлен", "Installed"),
    ("Доступно обновление", "Update available"),
    ("Удалён", "Deleted"),
    ("Экспорт сборки", "Build export"),
    ("Импортирована сборка", "Build imported"),
    ("Запуск сборки", "Build launched"),
    ("Игра вылетела", "The game crashed"),
    ("Не удалось запустить игру", "Couldn't start the game"),
    ("Все категории", "All categories"),
    ("Оптимизация", "Optimization"),
    ("Технологии", "Technology"),
    ("Утилиты", "Utility"),
    ("Библиотеки", "Libraries"),
    ("Приключения", "Adventure"),
    ("Декорации", "Decoration"),
    ("По популярности", "Most popular"),
    ("По дате обновления", "Recently updated"),
    ("По релевантности", "Relevance"),
    ("По названию", "By name"),
    ("Проклятое", "Cursed"),
    ("Экономика", "Economy"),
    ("Снаряжение", "Equipment"),
    ("Еда", "Food"),
    ("Механики", "Game mechanics"),
    ("Магия", "Magic"),
    ("Управление", "Management"),
    ("Мини-игры", "Minigames"),
    ("Мобы", "Mobs"),
    ("Общение", "Social"),
    ("Хранение", "Storage"),
    ("Транспорт", "Transportation"),
    ("Генерация мира", "World generation"),
    ("Бой", "Combat"),
    ("Для модов", "For mods"),
    ("Реализм", "Realistic"),
    ("Простые", "Simplistic"),
    ("Тематические", "Themed"),
    ("Правки", "Tweaks"),
    ("Как ванилла", "Vanilla-like"),
    ("Мультяшные", "Cartoon"),
    ("Фэнтези", "Fantasy"),
    ("Полуреализм", "Semi-realistic"),
    ("Сложные", "Challenging"),
    ("Всё и сразу", "Kitchen sink"),
    ("Лёгкие", "Lightweight"),
    ("Мультиплеер", "Multiplayer"),
    ("Квесты", "Quests"),
];

fn translated(russian: &str) -> &str {
    STORED
        .iter()
        .find(|pair| pair.0 == russian)
        .map_or(russian, |pair| pair.1)
}

pub fn word(russian: &str) -> &str {
    if english() {
        translated(russian)
    } else {
        russian
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown(pub &'static str);

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(word(self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{CATEGORIES, INSTALLED_SORTS, SORTS, tags};
    use crate::model::Kind;

    #[test]
    fn every_list_entry_has_a_translation() {
        let kinds = [Kind::Mod, Kind::ResourcePack, Kind::Shader, Kind::Modpack];
        let names = CATEGORIES
            .iter()
            .map(|c| c.0)
            .chain(SORTS.iter().map(|s| s.0))
            .chain(INSTALLED_SORTS)
            .chain(kinds.iter().flat_map(|k| tags(*k).iter().map(|t| t.1)));
        for name in names {
            assert_ne!(translated(name), name, "{name}");
        }
    }

    #[test]
    fn reads_system_locales() {
        assert!(russian_locale("ru_RU.UTF-8"));
        assert!(russian_locale("C.UTF-8"));
        assert!(!russian_locale("en_US.UTF-8"));
        assert!(!russian_locale("de-DE"));
    }
}

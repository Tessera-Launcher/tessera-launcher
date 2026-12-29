use std::collections::BTreeSet;

use crate::model::Kind;

pub const SOURCES: [&str; 2] = ["Modrinth", "CurseForge"];

pub const CATEGORIES: [(&str, Option<&str>); 7] = [
    ("Все категории", None),
    ("Оптимизация", Some("optimization")),
    ("Технологии", Some("technology")),
    ("Утилиты", Some("utility")),
    ("Библиотеки", Some("library")),
    ("Приключения", Some("adventure")),
    ("Декорации", Some("decoration")),
];

pub const SORTS: [(&str, &str); 3] = [
    ("По популярности", "downloads"),
    ("По дате обновления", "updated"),
    ("По релевантности", "relevance"),
];

pub const INSTALLED_SORTS: [&str; 2] = ["По популярности", "По названию"];

pub const TAGS: [(&str, &str); 19] = [
    ("adventure", "Приключения"),
    ("cursed", "Проклятое"),
    ("decoration", "Декорации"),
    ("economy", "Экономика"),
    ("equipment", "Снаряжение"),
    ("food", "Еда"),
    ("game-mechanics", "Механики"),
    ("library", "Библиотеки"),
    ("magic", "Магия"),
    ("management", "Управление"),
    ("minigame", "Мини-игры"),
    ("mobs", "Мобы"),
    ("optimization", "Оптимизация"),
    ("social", "Общение"),
    ("storage", "Хранение"),
    ("technology", "Технологии"),
    ("transportation", "Транспорт"),
    ("utility", "Утилиты"),
    ("worldgen", "Генерация мира"),
];

#[derive(Debug, Default)]
pub struct Filters {
    pub include: BTreeSet<&'static str>,
    pub exclude: BTreeSet<&'static str>,
    pub client: bool,
    pub server: bool,
}

impl Filters {
    pub fn is_empty(&self) -> bool {
        self.include.is_empty() && self.exclude.is_empty() && !self.client && !self.server
    }

    pub(super) fn include(&mut self, tag: &'static str) {
        self.exclude.remove(tag);
        if !self.include.remove(tag) {
            self.include.insert(tag);
        }
    }

    pub(super) fn exclude(&mut self, tag: &'static str) {
        self.include.remove(tag);
        if !self.exclude.remove(tag) {
            self.exclude.insert(tag);
        }
    }
}

const RESOURCE_TAGS: [(&str, &str); 10] = [
    ("combat", "Бой"),
    ("cursed", "Проклятое"),
    ("decoration", "Декорации"),
    ("modded", "Для модов"),
    ("realistic", "Реализм"),
    ("simplistic", "Простые"),
    ("themed", "Тематические"),
    ("tweaks", "Правки"),
    ("utility", "Утилиты"),
    ("vanilla-like", "Как ванилла"),
];

const SHADER_TAGS: [(&str, &str); 5] = [
    ("cartoon", "Мультяшные"),
    ("fantasy", "Фэнтези"),
    ("realistic", "Реализм"),
    ("semi-realistic", "Полуреализм"),
    ("vanilla-like", "Как ванилла"),
];

const PACK_TAGS: [(&str, &str); 10] = [
    ("adventure", "Приключения"),
    ("challenging", "Сложные"),
    ("combat", "Бой"),
    ("kitchen-sink", "Всё и сразу"),
    ("lightweight", "Лёгкие"),
    ("magic", "Магия"),
    ("multiplayer", "Мультиплеер"),
    ("optimization", "Оптимизация"),
    ("quests", "Квесты"),
    ("technology", "Технологии"),
];

pub fn tags(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Mod | Kind::DataPack => &TAGS,
        Kind::ResourcePack => &RESOURCE_TAGS,
        Kind::Shader => &SHADER_TAGS,
        Kind::Modpack => &PACK_TAGS,
    }
}

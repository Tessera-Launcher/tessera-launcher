use std::time::Duration;

use iced::Task;

use super::{CATEGORIES, Catalog, Filters, SORTS, Tessera};
use crate::backend::modrinth;
use crate::backend::modrinth::Found;
use crate::message::{Message, Page, Section};
use crate::model::{Kind, Loader};
use crate::ui;

impl Tessera {
    pub(super) fn refresh_catalog(&mut self, delay: bool) -> Task<Message> {
        self.pages = vec![0];
        self.load_catalog(delay)
    }

    pub(super) fn load_catalog(&mut self, delay: bool) -> Task<Message> {
        if self.section != Section::Catalog && self.page != Page::Packs {
            return Task::none();
        }
        self.search_generation += 1;
        self.catalog.loading = true;
        self.catalog.error = None;
        self.catalog.next = None;
        let generation = self.search_generation;
        let pause = Duration::from_millis(if delay { 400 } else { 0 });
        Task::perform(tokio::time::sleep(pause), move |()| {
            Message::RunSearch(generation)
        })
    }

    pub(super) fn reset_catalog(&mut self) {
        self.search.clear();
        self.filters = Filters::default();
        self.catalog = Catalog::default();
        self.section = Section::Installed;
        self.search_generation += 1;
    }

    pub fn catalog_kind(&self) -> Kind {
        if self.page == Page::Packs {
            Kind::Modpack
        } else {
            self.kind
        }
    }

    pub(super) fn on_content_kind(&mut self, kind: Kind) -> Task<Message> {
        self.kind = kind;
        self.category = CATEGORIES[0].0;
        self.filters = Filters::default();
        self.catalog = Catalog::default();
        self.refresh_catalog(false)
    }

    pub(super) fn on_next_page(&mut self) -> Task<Message> {
        if let Some(next) = self.catalog.next {
            self.pages.push(next);
            return Task::batch([self.load_catalog(false), ui::scroll_to_top()]);
        }
        Task::none()
    }

    pub(super) fn on_previous_page(&mut self) -> Task<Message> {
        if self.pages.len() > 1 {
            self.pages.pop();
            return Task::batch([self.load_catalog(false), ui::scroll_to_top()]);
        }
        Task::none()
    }

    pub(super) fn run_search(&mut self, generation: u64) -> Task<Message> {
        if generation != self.search_generation {
            return Task::none();
        }
        let build = self.active();
        if build.is_none() && self.page != Page::Packs {
            return Task::none();
        }
        let query = modrinth::Search {
            text: self.search.trim().to_string(),
            kind: self.catalog_kind(),
            loader: build.map_or(Loader::Vanilla, |b| b.loader),
            mc: build.map_or_else(String::new, |b| b.mc.clone()),
            include: self.filters.include.iter().copied().collect(),
            exclude: self.filters.exclude.iter().copied().collect(),
            client: self.filters.client,
            server: self.filters.server,
            offset: self.pages.last().copied().unwrap_or_default(),
            index: SORTS
                .iter()
                .find(|s| s.0 == self.sort)
                .map_or("downloads", |s| s.1),
        };
        Task::perform(modrinth::search(query), move |result| {
            Message::SearchDone(generation, result)
        })
    }

    pub(super) fn on_search_done(&mut self, generation: u64, result: Result<Found, String>) {
        if generation == self.search_generation {
            self.catalog.loading = false;
            match result {
                Ok(found) => {
                    self.catalog.hits = found.hits;
                    self.catalog.next = found.next;
                }
                Err(error) => self.catalog.error = Some(error),
            }
        }
    }
}

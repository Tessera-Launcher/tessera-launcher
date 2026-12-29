use iced::Task;

use super::{CATEGORIES, Catalog, Filters, Modal, Tessera};
use crate::anim::Anim;
use crate::message::{Message, Page, Section, Tab};
use crate::model::Kind;
use crate::tabs;
use crate::tabs::TabDrag;

impl Tessera {
    pub(super) fn open_tab(&mut self, id: u64) -> Task<Message> {
        let Some(build) = self.build_mut(id) else {
            return Task::none();
        };
        build.tab = true;
        self.page = Page::Build;
        if self.current == Some(id) {
            return Task::none();
        }
        self.current = Some(id);
        self.section = Section::Installed;
        self.kind = Kind::Mod;
        self.search.clear();
        self.category = CATEGORIES[0].0;
        self.catalog = Catalog::default();
        self.filters = Filters::default();
        self.save();
        let sync = self.sync_mods(id, true);
        Task::batch([sync, self.check_updates()])
    }

    pub(super) fn tab_order_widths(&self) -> Vec<(u64, f32)> {
        self.library
            .tabs()
            .iter()
            .map(|b| {
                (
                    b.id,
                    self.tab_widths.get(&b.id).copied().unwrap_or_default(),
                )
            })
            .collect()
    }

    pub(super) fn start_drag(&self, id: u64) -> Option<TabDrag> {
        let tabs = self.tab_order_widths();
        let left = tabs::left_of(&tabs, id)?;
        Some(TabDrag {
            id,
            start: left,
            left,
            origin: None,
            moved: false,
        })
    }

    pub(super) fn drag_tab(&mut self, x: f32) {
        let widths = self.tab_order_widths();
        let Some(drag) = &mut self.tab_drag else {
            return;
        };
        let origin = *drag.origin.get_or_insert(x);
        if !drag.moved && (x - origin).abs() < tabs::THRESHOLD {
            return;
        }
        drag.moved = true;
        let (left, index) = tabs::place(&widths, drag.id, drag.start + x - origin);
        drag.left = left;
        let id = drag.id;
        let order = &mut self.library.tab_order;
        if let Some(from) = order.iter().position(|v| *v == id) {
            order.remove(from);
            order.insert(index.min(order.len()), id);
        }
    }

    pub fn tab_offset(&self, id: u64) -> f32 {
        self.tab_drag
            .as_ref()
            .filter(|drag| drag.id == id && drag.moved)
            .and_then(|drag| {
                let slot = tabs::left_of(&self.tab_order_widths(), id)?;
                Some(drag.left - slot)
            })
            .unwrap_or_default()
    }

    pub(super) fn on_open(&mut self, page: Page) -> Task<Message> {
        if page == Page::Packs && self.page != Page::Packs {
            self.reset_catalog();
            self.page = page;
            self.notifications_open = false;
            return self.refresh_catalog(false);
        }
        if page == Page::Build && self.active().is_none() {
            self.page = Page::Library;
        } else {
            self.page = page;
        }
        self.notifications_open = false;
        if matches!(self.modal, Some(Modal::Login)) {
            self.modal = None;
            self.after_login = None;
        }
        Task::none()
    }

    pub(super) fn on_press_tab(&mut self, id: u64) -> Task<Message> {
        let task = self.open_tab(id);
        self.library.sync_tabs();
        self.tab_drag = self.start_drag(id);
        task
    }

    pub(super) fn drop_tab(&mut self) {
        if self.tab_drag.take().is_some_and(|drag| drag.moved) {
            for build in &self.library.builds {
                self.anims.set(Anim::Tab(build.id), false);
            }
            self.save();
        }
    }

    pub(super) fn on_close_tab(&mut self, id: u64) -> Task<Message> {
        let position = self.library.tabs().iter().position(|b| b.id == id);
        self.tab_drag = None;
        if let Some(build) = self.build_mut(id) {
            build.tab = false;
        }
        self.save();
        if self.current == Some(id) {
            self.current = None;
            let tabs = self.library.tabs();
            let next = position
                .and_then(|index| tabs.get(index))
                .or(tabs.last())
                .map(|b| b.id);
            match next {
                Some(next) => {
                    let page = self.page;
                    let task = self.open_tab(next);
                    self.page = page;
                    return task;
                }
                None => self.page = Page::Library,
            }
        }
        Task::none()
    }

    pub(super) fn on_build_tab(&mut self, tab: Tab) -> Task<Message> {
        self.tab = tab;
        if tab == Tab::Content
            && let Some(id) = self.current
        {
            return self.sync_mods(id, false);
        }
        Task::none()
    }

    pub(super) fn toggle_servers(&mut self) -> Task<Message> {
        self.servers_open = !self.servers_open;
        if self.servers_open {
            return self.ping_servers();
        }
        Task::none()
    }

    pub(super) fn toggle_notifications(&mut self) {
        self.notifications_open = !self.notifications_open;
        self.unread = 0;
        self.toast = None;
    }

    pub(super) fn show_logs(&mut self, id: u64) -> Task<Message> {
        self.modal = None;
        self.tab = Tab::Logs;
        self.open_tab(id)
    }
}

use iced::{Point, Size, Task, window};

use super::{Modal, Tessera};
use crate::message::Message;
use crate::model::WindowMemory;
use crate::{backend, ui};

impl Tessera {
    pub(super) fn sync_window(id: window::Id) -> Task<Message> {
        window::is_maximized(id).then(move |maximized| {
            window::mode(id).map(move |mode| {
                Message::WindowState(id, maximized || mode == window::Mode::Fullscreen)
            })
        })
    }

    pub fn radius(&self) -> f32 {
        if cfg!(windows) || self.window_full {
            0.0
        } else {
            ui::RADIUS
        }
    }

    pub(super) fn fit_window(id: window::Id) -> Task<Message> {
        window::position(id)
            .map(Message::WindowPosition)
            .chain(window::monitor_size(id).map(move |size| Message::MonitorSize(id, size)))
    }

    pub(super) fn remember_window(&mut self, id: window::Id, full: bool) -> Task<Message> {
        if !full {
            return window::size(id).map(Message::WindowSize);
        }
        if let Some(window) = &mut self.library.window {
            window.maximized = true;
        } else {
            self.library.window = Some(WindowMemory {
                width: crate::INITIAL_SIZE.width,
                height: crate::INITIAL_SIZE.height,
                maximized: true,
            });
        }
        Task::none()
    }

    pub(super) fn remember_size(&mut self, size: Size) {
        if size.width > 0.0 && size.height > 0.0 {
            self.library.window = Some(WindowMemory {
                width: size.width,
                height: size.height,
                maximized: false,
            });
        }
    }

    pub(super) fn open_target(&mut self, target: &str) {
        if let Err(error) = backend::open(target) {
            self.notify(trf!(
                "Не удалось открыть {target}: {error}",
                "Couldn't open {target}: {error}"
            ));
        }
    }

    pub(super) fn close_overlay(&mut self) {
        if self.menu.is_some() {
            self.menu = None;
        } else if self.modal.is_some() {
            if matches!(self.modal, Some(Modal::Login)) {
                self.after_login = None;
            }
            self.modal = None;
        } else {
            self.notifications_open = false;
        }
    }

    pub(super) fn on_monitor_size(&mut self, id: window::Id, monitor: Size) -> Task<Message> {
        if self
            .restored
            .is_some_and(|w| w.width <= monitor.width && w.height <= monitor.height)
        {
            return Task::none();
        }
        const MARGIN: f32 = 28.0;
        let scale = crate::UI_SCALE;
        let min = Size::new(
            crate::MIN_SIZE.width / scale,
            crate::MIN_SIZE.height / scale,
        );
        let size = Size::new(
            (monitor.width - 2.0 * MARGIN).max(min.width),
            (monitor.height - 2.0 * MARGIN).max(min.height),
        );
        let initial = crate::INITIAL_SIZE;
        let monitor_os = Size::new(monitor.width * scale, monitor.height * scale);
        let old_pos = self.window_position.unwrap_or(Point::new(
            (monitor_os.width - initial.width) / 2.0,
            (monitor_os.height - initial.height) / 2.0,
        ));
        let center = Point::new(
            old_pos.x + initial.width / 2.0,
            old_pos.y + initial.height / 2.0,
        );
        let pos = Point::new(
            center.x - size.width * scale / 2.0,
            center.y - size.height * scale / 2.0,
        );
        Task::batch([window::resize(id, size), window::move_to(id, pos)])
    }

    pub(super) fn on_tick(&mut self) {
        if let Some((_, ticks)) = &mut self.toast {
            *ticks = ticks.saturating_sub(1);
            if *ticks == 0 {
                self.toast = None;
            }
        }
    }
}

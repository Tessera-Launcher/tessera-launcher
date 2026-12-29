use iced::Task;

use super::{Modal, Run, Tessera, now};
use crate::backend::game::GameEvent;
use crate::backend::{crash, files, game, java};
use crate::message::Message;
use crate::model::Kind;

const LOG_LIMIT: usize = 500;

impl Tessera {
    pub fn is_running(&self, build: u64) -> bool {
        self.run.as_ref().is_some_and(|r| r.request.build == build)
    }

    pub(super) fn log(&mut self, build: u64, line: impl Into<String>) {
        let lines = self.logs.entry(build).or_default();
        lines.push_back(line.into().replace('\t', "    "));
        while lines.len() > LOG_LIMIT {
            lines.pop_front();
        }
    }

    pub(super) fn play(&mut self, build: u64, server: Option<String>) -> Task<Message> {
        if self.run.is_some() {
            self.notify("Игра уже запускается или запущена");
            return Task::none();
        }
        if self.account.is_none() {
            self.after_login = Some((build, server));
            self.modal = Some(Modal::Login);
            return Task::none();
        }
        if self.is_installing(build) {
            self.notify("Дождитесь окончания установки модов");
            return Task::none();
        }
        let sync = self.sync_mods(build, false);
        let Some(found) = self.build(build) else {
            return Task::none();
        };
        let mut request = game::Request::new(found, server, self.client_id());
        request.memory_gb = self.memory.clamp(request.memory_gb);
        let missing: Vec<(Kind, String)> = found
            .mods
            .iter()
            .filter(|m| {
                m.kind == Kind::Mod && m.file.is_none() && m.enabled && !files::is_local(&m.slug)
            })
            .map(|m| (m.kind, m.slug.clone()))
            .collect();
        self.run = Some(Run {
            request,
            cancel: None,
            download: None,
            watch: crash::Watch::default(),
            stopping: false,
            pid: None,
            stage: "Подготовка",
            progress: None,
        });
        let next = if missing.is_empty() {
            self.start_game()
        } else {
            let (task, handle) = self.install(build, missing).abortable();
            if let Some(run) = &mut self.run {
                run.stage = "Загрузка модов";
                run.download = Some(handle);
            }
            task
        };
        Task::batch([sync, next])
    }

    pub(super) fn start_game(&mut self) -> Task<Message> {
        let (Some(run), Some(profile)) = (&self.run, &self.account) else {
            self.run = None;
            return Task::none();
        };
        let id = run.request.build;
        let request = run.request.clone();
        let line = match &request.server {
            Some(address) => format!("[Tessera] Запуск с подключением к {address}"),
            None => "[Tessera] Запуск игры".to_string(),
        };
        let profile = (**profile).clone();
        self.log(id, line);
        let (events, cancel) = game::launch(request, profile);
        if let Some(run) = &mut self.run {
            run.cancel = Some(cancel);
            run.download = None;
        }
        Task::run(events, move |event| Message::Game(id, event))
    }

    pub(super) fn game_event(&mut self, build: u64, event: GameEvent) {
        match event {
            GameEvent::Stage(stage, progress) => {
                if let Some(run) = &mut self.run
                    && !run.stopping
                {
                    run.stage = stage;
                    run.progress = progress;
                }
            }
            GameEvent::Started(pid) => {
                if let Some(run) = &mut self.run {
                    run.pid = Some(pid);
                    run.stopping = false;
                    run.stage = "Игра запущена";
                    run.progress = None;
                }
                self.log(build, format!("[Tessera] Игра запущена, PID {pid}"));
                if let Some(target) = self.build_mut(build) {
                    target.last_launch = Some(now());
                }
                self.save();
                if let Some(name) = self.build(build).map(|b| b.name.clone()) {
                    self.record("Запуск сборки", name, false);
                }
            }
            GameEvent::Line(line) => {
                if let Some(run) = &mut self.run {
                    run.watch.feed(&line);
                }
                self.log(build, line);
            }
            GameEvent::Exited(code) => {
                let run = self.run.take();
                let shown = code.map_or("неизвестен".into(), |c| c.to_string());
                self.log(
                    build,
                    format!("[Tessera] Игра закрыта, код выхода: {shown}"),
                );
                if let Some(run) = run
                    && !run.stopping
                    && code != Some(0)
                {
                    let reason = run.watch.report(code);
                    self.report_crash(build, "Игра вылетела", reason);
                }
            }
            GameEvent::Failed(error) => {
                self.run = None;
                self.log(build, format!("[Tessera] Ошибка запуска: {error}"));
                self.report_crash(build, "Не удалось запустить игру", error);
            }
            GameEvent::Cancelled => self.cancelled(build),
        }
    }

    pub(super) fn cancelled(&mut self, build: u64) {
        self.run = None;
        self.log(build, "[Tessera] Запуск отменён");
    }

    pub(super) fn report_crash(&mut self, build: u64, title: &'static str, reason: String) {
        let Some(name) = self.build(build).map(|b| b.name.clone()) else {
            return;
        };
        self.record(title, name.clone(), false);
        self.notify(format!("{title}: {name}"));
        if self.modal.is_none() {
            self.toast = None;
            self.modal = Some(Modal::Crash {
                build,
                title,
                reason,
            });
        }
    }

    pub(super) fn stop_game(&mut self) -> Task<Message> {
        let Some(run) = &mut self.run else {
            return Task::none();
        };
        let build = run.request.build;
        if let Some(pid) = run.pid {
            run.stopping = true;
            return Task::perform(game::stop(run.request.clone(), pid), Message::Stopped);
        }
        if let Some(download) = run.download.take() {
            download.abort();
            self.installing.retain(|(id, _, _)| *id != build);
            self.cancelled(build);
        } else if let Some(cancel) = run.cancel.take() {
            run.stopping = true;
            run.stage = "Отмена…";
            run.progress = None;
            let _ = cancel.send(());
        }
        Task::none()
    }

    pub(super) fn on_game(&mut self, build: u64, event: GameEvent) -> Task<Message> {
        let started = matches!(event, GameEvent::Started(_));
        self.game_event(build, event);
        if started {
            return Task::perform(java::scan(), Message::JavaScanned);
        }
        Task::none()
    }
}

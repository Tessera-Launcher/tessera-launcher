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
            self.notify(tr!(
                "Игра уже запускается или запущена",
                "The game is already starting or running"
            ));
            return Task::none();
        }
        if self.account.is_none() {
            self.after_login = Some((build, server));
            self.modal = Some(Modal::Login);
            return Task::none();
        }
        if self.is_installing(build) {
            self.notify(tr!(
                "Дождитесь окончания установки модов",
                "Wait for mods to finish installing"
            ));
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
            stage: tr!("Подготовка", "Preparing"),
            progress: None,
        });
        let next = if missing.is_empty() {
            self.start_game()
        } else {
            let (task, handle) = self.install(build, missing).abortable();
            if let Some(run) = &mut self.run {
                run.stage = tr!("Загрузка модов", "Downloading mods");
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
            Some(address) => trf!(
                "[Tessera] Запуск с подключением к {address}",
                "[Tessera] Launching and connecting to {address}"
            ),
            None => tr!("[Tessera] Запуск игры", "[Tessera] Launching the game").to_string(),
        };
        let profile = (**profile).clone();
        tracing::info!(
            "Launching build {id}: {} {:?} {}",
            request.mc,
            request.loader,
            request.loader_version
        );
        tracing::debug!("Memory {} GB, GC {:?}", request.memory_gb, request.gc);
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
                    run.stage = tr!("Игра запущена", "Game running");
                    run.progress = None;
                }
                self.log(
                    build,
                    trf!(
                        "[Tessera] Игра запущена, PID {pid}",
                        "[Tessera] Game started, PID {pid}"
                    ),
                );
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
                tracing::info!("Game of build {build} closed with {code:?}");
                let shown = code.map_or(tr!("неизвестен", "unknown").into(), |c| {
                    c.to_string()
                });
                self.log(
                    build,
                    trf!(
                        "[Tessera] Игра закрыта, код выхода: {shown}",
                        "[Tessera] Game closed, exit code: {shown}"
                    ),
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
                self.log(
                    build,
                    trf!(
                        "[Tessera] Ошибка запуска: {error}",
                        "[Tessera] Launch error: {error}"
                    ),
                );
                self.report_crash(build, "Не удалось запустить игру", error);
            }
            GameEvent::Cancelled => self.cancelled(build),
        }
    }

    pub(super) fn cancelled(&mut self, build: u64) {
        self.run = None;
        self.log(
            build,
            tr!("[Tessera] Запуск отменён", "[Tessera] Launch cancelled"),
        );
    }

    pub(super) fn report_crash(&mut self, build: u64, title: &'static str, reason: String) {
        let Some(name) = self.build(build).map(|b| b.name.clone()) else {
            return;
        };
        tracing::error!("{title}, build {build}: {reason}");
        self.record(title, name.clone(), false);
        self.notify(format!("{}: {name}", crate::i18n::word(title)));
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
            run.stage = tr!("Отмена…", "Cancelling…");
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

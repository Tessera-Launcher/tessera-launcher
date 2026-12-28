//! Установка и запуск Minecraft через lighty-launcher.

use std::io::Write;

use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use lighty_launcher::auth::UserProfile;
use lighty_launcher::event::{Event, EventBus, JavaEvent, LaunchEvent};
use lighty_launcher::java::JavaDistribution;
use lighty_launcher::launch::{InstanceControl, Launch};
use lighty_launcher::loaders::Loader as GameLoader;
use lighty_launcher::version::VersionBuilder;

use crate::backend::{account, files, ping, worker};
use crate::model::{Build, Gc, Loader};

#[derive(Debug, Clone)]
pub enum GameEvent {
    /// Что сейчас происходит и доля выполненного (0..=1), если известна.
    Stage(&'static str, Option<f32>),
    Started(u32),
    Line(String),
    Exited(Option<i32>),
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct Request {
    pub build: u64,
    pub loader: Loader,
    pub loader_version: String,
    pub mc: String,
    pub memory_gb: u8,
    pub gc: Gc,
    /// Нужен, чтобы перед запуском обновить токен доступа.
    pub client_id: String,
    /// Сервер, к которому подключиться сразу после запуска.
    pub server: Option<String>,
}

impl Request {
    pub fn new(build: &Build, server: Option<String>, client_id: String) -> Self {
        Self {
            client_id,
            build: build.id,
            loader: build.loader,
            loader_version: build.loader_version.clone(),
            mc: build.mc.clone(),
            memory_gb: build.memory_gb,
            gc: build.gc,
            server,
        }
    }

    fn version(&self) -> VersionBuilder<GameLoader> {
        let loader = match self.loader {
            Loader::Fabric => GameLoader::Fabric,
            Loader::NeoForge => GameLoader::NeoForge,
            Loader::Vanilla => GameLoader::Vanilla,
        };
        VersionBuilder::new(
            &files::instance_name(self.build),
            loader,
            &self.loader_version,
            &self.mc,
        )
    }
}

/// `--quickPlayMultiplayer` появился в 1.20; раньше были `--server` и `--port`.
fn server_arguments(mc: &str, address: &str) -> Vec<(&'static str, String)> {
    let minor = mc.split('.').nth(1).and_then(|p| p.parse::<u32>().ok());
    if mc.starts_with("1.") && minor.is_some_and(|m| m < 20) {
        let (host, port) = ping::split_address(address);
        vec![("--server", host.into()), ("--port", port.to_string())]
    } else {
        vec![("--quickPlayMultiplayer", address.into())]
    }
}

/// Копия вывода игры в `logs/tessera-launch.log` папки сборки.
fn log_file(build: u64) -> Option<std::fs::File> {
    let dir = files::instance_dir(build).join("logs");
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::File::create(dir.join("tessera-launch.log")).ok()
}

#[derive(Default)]
struct Progress {
    total: u64,
    done: u64,
}

impl Progress {
    fn start(&mut self, total: u64) {
        *self = Self { total, done: 0 };
    }

    /// Доля; `None`, если проценты не изменились (чтобы не заваливать интерфейс).
    fn add(&mut self, bytes: u64) -> Option<f32> {
        let before = self.done * 100 / self.total.max(1);
        self.done += bytes;
        let after = self.done * 100 / self.total.max(1);
        (before != after).then(|| (after as f32 / 100.0).min(1.0))
    }
}

async fn forward(
    bus: EventBus,
    sender: UnboundedSender<GameEvent>,
    ready: tokio::sync::oneshot::Sender<()>,
    mut log: Option<std::fs::File>,
) {
    let mut events = bus.subscribe();
    let _ = ready.send(());
    let mut java = Progress::default();
    let mut game = Progress::default();

    loop {
        let event = match events.next().await {
            Ok(event) => event,
            // Отставание не страшно, а закрытая шина — конец работы.
            Err(error) if error.to_string().to_lowercase().contains("closed") => break,
            Err(_) => continue,
        };
        let message = match event {
            Event::Java(JavaEvent::JavaDownloadStarted { total_bytes, .. }) => {
                java.start(total_bytes);
                Some(GameEvent::Stage("Загрузка Java", Some(0.0)))
            }
            Event::Java(JavaEvent::JavaDownloadProgress { bytes }) => java
                .add(bytes)
                .map(|p| GameEvent::Stage("Загрузка Java", Some(p))),
            Event::Java(JavaEvent::JavaExtractionStarted { .. }) => {
                Some(GameEvent::Stage("Распаковка Java", None))
            }
            Event::Launch(LaunchEvent::InstallStarted { total_bytes, .. }) => {
                game.start(total_bytes);
                Some(GameEvent::Stage("Загрузка файлов игры", Some(0.0)))
            }
            Event::Launch(LaunchEvent::InstallProgress { bytes }) => game
                .add(bytes)
                .map(|p| GameEvent::Stage("Загрузка файлов игры", Some(p))),
            Event::Launch(LaunchEvent::InstallCompleted { .. }) => {
                Some(GameEvent::Stage("Запуск Java", None))
            }
            Event::InstanceLaunched(launched) => Some(GameEvent::Started(launched.pid)),
            Event::ConsoleOutput(output) => {
                if let Some(file) = &mut log {
                    // Лог не должен мешать игре, поэтому ошибки записи пропускаем.
                    let _ = writeln!(file, "{}", output.line);
                }
                Some(GameEvent::Line(output.line))
            }
            Event::InstanceExited(exit) => {
                let _ = sender.unbounded_send(GameEvent::Exited(exit.exit_code));
                break;
            }
            _ => None,
        };
        if let Some(message) = message
            && sender.unbounded_send(message).is_err()
        {
            break;
        }
    }
}

pub fn launch(request: Request, profile: UserProfile) -> UnboundedReceiver<GameEvent> {
    worker(move |sender| async move {
        let bus = EventBus::new(4096);
        let (ready, subscribed) = tokio::sync::oneshot::channel();
        let log = log_file(request.build);
        let forwarder = tokio::spawn(forward(bus.clone(), sender.clone(), ready, log));
        let _ = subscribed.await;
        let _ = sender.unbounded_send(GameEvent::Stage("Проверка аккаунта", None));
        // Токен доступа живёт сутки, поэтому по возможности берём свежий.
        let profile = account::refreshed(&request.client_id)
            .await
            .ok()
            .flatten()
            .unwrap_or(profile);
        let _ = sender.unbounded_send(GameEvent::Stage("Получение метаданных", None));

        let mut version = request.version();
        let memory = format!("{}G", request.memory_gb);
        let mut jvm = version
            .launch(&profile, JavaDistribution::Temurin)
            .with_event_bus(&bus)
            .with_jvm_options()
            .set("Xmx", memory)
            .set("Xms", "512M");
        for flag in request.gc.jvm_flags() {
            jvm = jvm.set(format!("XX:{flag}"), "");
        }
        let mut builder = jvm.done();
        if let Some(server) = &request.server {
            let mut arguments = builder.with_arguments();
            for (key, value) in server_arguments(&request.mc, server) {
                arguments = arguments.set(key, value);
            }
            builder = arguments.done();
        }

        match builder.run().await {
            // Игра запущена: ждём, пока пересыльщик увидит её закрытие.
            Ok(()) => {
                let _ = forwarder.await;
            }
            Err(error) => {
                forwarder.abort();
                let _ = sender.unbounded_send(GameEvent::Failed(error.to_string()));
            }
        }
    })
}

/// Просит игру закрыться.
pub async fn stop(request: Request, pid: u32) -> Result<(), String> {
    request
        .version()
        .close_instance(pid)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_server_on_old_and_new_versions() {
        assert_eq!(
            server_arguments("1.21.4", "a:1"),
            [("--quickPlayMultiplayer", "a:1".to_string())]
        );
        assert_eq!(server_arguments("26.2", "a")[0].0, "--quickPlayMultiplayer");
        assert_eq!(
            server_arguments("1.16.5", "a:1"),
            [("--server", "a".to_string()), ("--port", "1".to_string())]
        );
    }
}

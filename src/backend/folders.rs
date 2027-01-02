use std::path::PathBuf;
use std::sync::{PoisonError, RwLock};

use lighty_launcher::prelude::AppState;

use crate::model::Folders;

static CHOSEN: RwLock<Folders> = RwLock::new(Folders {
    builds: None,
    cache: None,
    logs: None,
});

fn chosen() -> Folders {
    CHOSEN
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

pub fn set(folders: Folders) {
    *CHOSEN.write().unwrap_or_else(PoisonError::into_inner) = folders;
}

pub fn default_builds() -> PathBuf {
    AppState::data_dir().to_path_buf()
}

pub fn builds() -> PathBuf {
    chosen().builds.unwrap_or_else(default_builds)
}

pub fn builds_available() -> bool {
    chosen().builds.is_none_or(|dir| dir.is_dir())
}

pub fn cache() -> PathBuf {
    chosen()
        .cache
        .unwrap_or_else(|| AppState::data_dir().join("cache"))
}

pub fn icons() -> PathBuf {
    cache().join("icons")
}

pub fn java() -> PathBuf {
    match chosen().cache {
        Some(cache) => cache.join("java"),
        None => AppState::config_dir().join("jre"),
    }
}

pub fn logs() -> PathBuf {
    chosen()
        .logs
        .unwrap_or_else(|| AppState::data_dir().join("logs"))
}

pub fn launch_log(build: u64) -> PathBuf {
    match chosen().logs {
        Some(logs) => logs.join(format!("build-{build}.log")),
        None => builds()
            .join(super::files::instance_name(build))
            .join("logs")
            .join("tessera-launch.log"),
    }
}

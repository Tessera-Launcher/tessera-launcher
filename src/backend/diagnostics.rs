use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError, RwLock};

use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Registry, reload};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::backend::{files, folders};
use crate::model::{Library, LogLevel};

const LOG_NAME: &str = "tessera.log";
const OLD_NAME: &str = "tessera.old.log";
const LOG_LIMIT: u64 = 2 * 1024 * 1024;
const REPORT_LIMIT: u64 = 1024 * 1024;
const HIDDEN: &str = "<hidden>";

static FILTER: OnceLock<reload::Handle<Targets, Registry>> = OnceLock::new();
static SECRETS: RwLock<Vec<String>> = RwLock::new(Vec::new());
static OUTPUT: Mutex<Option<(PathBuf, File)>> = Mutex::new(None);

fn targets(level: LogLevel) -> Targets {
    let (own, others) = match level {
        LogLevel::Errors => (LevelFilter::ERROR, LevelFilter::ERROR),
        LogLevel::Warnings => (LevelFilter::WARN, LevelFilter::WARN),
        LogLevel::Info => (LevelFilter::INFO, LevelFilter::WARN),
        LogLevel::Debug => (LevelFilter::DEBUG, LevelFilter::WARN),
    };
    Targets::new()
        .with_target("tessera", own)
        .with_target("lighty", own)
        .with_default(others)
}

pub fn init() {
    let (filter, handle) = reload::Layer::new(targets(LogLevel::Info));
    let output = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_writer(Output);
    if tracing_subscriber::registry()
        .with(filter)
        .with(output)
        .try_init()
        .is_ok()
    {
        let _ = FILTER.set(handle);
    }
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        tracing::error!("{panic}");
        default(panic);
    }));
}

pub fn set_level(level: LogLevel) {
    if let Some(filter) = FILTER.get() {
        let _ = filter.reload(targets(level));
    }
}

pub fn hide(values: Vec<String>) {
    *SECRETS.write().unwrap_or_else(PoisonError::into_inner) = values;
}

pub fn directory() -> PathBuf {
    folders::logs()
}

struct Output;

struct Line;

impl<'a> MakeWriter<'a> for Output {
    type Writer = Line;

    fn make_writer(&'a self) -> Line {
        Line
    }
}

impl Write for Line {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        append(&clean(&String::from_utf8_lossy(data)))?;
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn append(text: &str) -> io::Result<()> {
    let dir = directory();
    let path = dir.join(LOG_NAME);
    let mut output = OUTPUT.lock().unwrap_or_else(PoisonError::into_inner);
    let full = output
        .as_ref()
        .is_some_and(|(_, file)| file.metadata().is_ok_and(|data| data.len() > LOG_LIMIT));
    if full {
        *output = None;
        fs::rename(&path, dir.join(OLD_NAME))?;
    }
    if output.as_ref().is_none_or(|(opened, _)| *opened != path) {
        fs::create_dir_all(&dir)?;
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        *output = Some((path, file));
    }
    match output.as_mut() {
        Some((_, file)) => file.write_all(text.as_bytes()),
        None => Ok(()),
    }
}

fn clean(text: &str) -> String {
    let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).ok();
    let secrets = SECRETS.read().unwrap_or_else(PoisonError::into_inner);
    redact(text, home.as_deref(), &secrets)
}

fn redact(text: &str, home: Option<&str>, secrets: &[String]) -> String {
    const FLAGS: [&str; 6] = [
        "--accessToken",
        "--uuid",
        "--xuid",
        "--clientId",
        "--session",
        "Bearer",
    ];
    const MARKS: [&str; 6] = [
        "eyJ",
        "token:",
        "access_token",
        "accessToken=",
        "refresh_token",
        "Token(",
    ];
    let mut out = String::with_capacity(text.len());
    let mut hide_next = false;
    for piece in text.split_inclusive([' ', '\n', ',']) {
        let word = piece.trim_end_matches([' ', '\n', ',']);
        let tail = &piece[word.len()..];
        if !word.is_empty() && (hide_next || MARKS.iter().any(|mark| word.contains(mark))) {
            out.push_str(HIDDEN);
            out.push_str(tail);
        } else {
            out.push_str(piece);
        }
        hide_next = FLAGS.contains(&word);
    }
    for secret in secrets.iter().filter(|s| s.len() >= 3) {
        out = out.replace(secret, HIDDEN);
    }
    match home.filter(|h| h.len() > 1) {
        Some(home) => out.replace(home, "~"),
        None => out,
    }
}

fn tail(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(REPORT_LIMIT)))
        .ok()?;
    let mut data = Vec::new();
    file.take(REPORT_LIMIT).read_to_end(&mut data).ok()?;
    Some(String::from_utf8_lossy(&data).into_owned())
}

fn latest_crash(build: u64) -> Option<PathBuf> {
    fs::read_dir(files::instance_dir(build).join("crash-reports"))
        .ok()?
        .flatten()
        .filter(|entry| entry.path().is_file())
        .max_by_key(|entry| entry.metadata().and_then(|data| data.modified()).ok())
        .map(|entry| entry.path())
}

fn system() -> String {
    let release = fs::read_to_string("/etc/os-release").ok().and_then(|text| {
        text.lines()
            .find_map(|line| line.strip_prefix("PRETTY_NAME="))
            .map(|name| name.trim_matches('"').to_string())
    });
    let session = std::env::var("XDG_SESSION_TYPE").ok();
    [
        Some(std::env::consts::OS.to_string()),
        Some(std::env::consts::ARCH.to_string()),
        release,
        session,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
}

pub fn summary(library: &Library, java: &[u8], memory: Option<u32>) -> String {
    let memory = memory.map_or("unknown".to_string(), |gb| format!("{gb} GB"));
    let mut out = format!(
        "Tessera {}\nSystem: {}\nMemory: {memory}\nJava: {java:?}\nBuilds folder: {}\n",
        env!("CARGO_PKG_VERSION"),
        system(),
        folders::builds().display(),
    );
    for build in &library.builds {
        out.push_str(&format!(
            "\nBuild {}: {} ({}), {} GB, {:?}\n",
            build.id,
            build.name,
            build.version_line(),
            build.memory_gb,
            build.gc
        ));
        for item in &build.mods {
            let state = if item.enabled { "on" } else { "off" };
            out.push_str(&format!(
                "  [{state}] {:?} {} {}\n",
                item.kind, item.name, item.version
            ));
        }
    }
    out
}

fn pack(path: &Path, entries: &[(String, String)]) -> io::Result<()> {
    let mut zip = ZipWriter::new(File::create(path)?);
    for (name, content) in entries {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(clean(content).as_bytes())?;
    }
    zip.finish()?;
    Ok(())
}

pub async fn export(summary: String, builds: Vec<u64>, stamp: u64) -> Result<PathBuf, String> {
    let task = tokio::task::spawn_blocking(move || {
        let dir = directory();
        fs::create_dir_all(&dir)?;
        let mut entries = vec![("info.txt".to_string(), summary)];
        for name in [LOG_NAME, OLD_NAME] {
            if let Some(content) = tail(&dir.join(name)) {
                entries.push((name.to_string(), content));
            }
        }
        for build in builds {
            if let Some(content) = tail(&folders::launch_log(build)) {
                entries.push((format!("build-{build}/launch.log"), content));
            }
            if let Some(content) = latest_crash(build).and_then(|path| tail(&path)) {
                entries.push((format!("build-{build}/crash.txt"), content));
            }
        }
        let path = dir.join(format!("tessera-report-{stamp}.zip"));
        pack(&path, &entries)?;
        Ok::<_, io::Error>(path)
    });
    task.await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_tokens_names_and_home() {
        let text = "--accessToken abc123 --uuid 42 user Steve at /home/me/x\n\
                    (Session ID is token:aaa:bbb) jwt=eyJhbGci.xyz done";
        let clean = redact(text, Some("/home/me"), &["Steve".to_string()]);
        for secret in ["abc123", "42", "Steve", "/home/me", "aaa", "eyJ"] {
            assert!(!clean.contains(secret), "{secret} left in {clean}");
        }
        assert!(clean.contains("~/x"));
        assert!(clean.ends_with("done"));
    }
}

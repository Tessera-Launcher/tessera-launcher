pub mod account;
pub mod avatar;
pub mod crash;
pub mod diagnostics;
pub mod dialog;
pub mod export;
pub mod files;
pub mod folders;
pub mod game;
pub mod icons;
pub mod java;
pub mod modrinth;
pub mod mrpack;
pub mod net;
pub mod ping;
pub mod relocate;
pub mod srv;
pub mod storage;
pub mod system;
pub mod versions;

pub fn safe_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim_matches([' ', '.']);
    if clean.is_empty() {
        "build".into()
    } else {
        clean.into()
    }
}

pub fn downloads_dir() -> std::path::PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    let downloads = home.join("Downloads");
    if downloads.is_dir() { downloads } else { home }
}

pub fn open(target: &str) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    let mut command = std::process::Command::new("explorer");
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");

    let mut child = command.arg(target).spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

pub fn worker<T, F, Fut>(job: F) -> iced::futures::channel::mpsc::UnboundedReceiver<T>
where
    T: Send + 'static,
    F: FnOnce(iced::futures::channel::mpsc::UnboundedSender<T>) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()>,
{
    let (sender, receiver) = iced::futures::channel::mpsc::unbounded();
    std::thread::spawn(move || {
        match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime.block_on(job(sender)),
            Err(error) => eprintln!(
                "{}",
                trf!(
                    "Не удалось запустить фоновую задачу: {error}",
                    "Couldn't start a background task: {error}"
                )
            ),
        }
    });
    receiver
}

pub mod account;
pub mod avatar;
pub mod crash;
pub mod dialog;
pub mod files;
pub mod game;
pub mod icons;
pub mod java;
pub mod modrinth;
pub mod mrpack;
pub mod net;
pub mod ping;
pub mod storage;
pub mod system;
pub mod versions;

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
            Err(error) => eprintln!("Не удалось запустить фоновую задачу: {error}"),
        }
    });
    receiver
}

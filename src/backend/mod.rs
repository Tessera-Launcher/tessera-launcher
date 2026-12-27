//! Всё, что работает с диском и сетью. Интерфейс сюда только обращается.

pub mod account;
pub mod files;
pub mod game;
pub mod modrinth;
pub mod storage;

/// Открывает ссылку или папку системной программой.
pub fn open(target: &str) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    let mut command = std::process::Command::new("explorer");
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");

    let mut child = command.arg(target).spawn()?;
    // Дожидаемся в фоне, чтобы не оставлять зомби-процесс.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Запускает async-задачу в отдельном потоке и отдаёт её сообщения потоком.
/// Так будущим из lighty не нужно быть `Send`.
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

/// Время подключения к порту сервера в миллисекундах; `None`, если не отвечает.
/// SRV-записи не учитываются.
pub async fn reachable(address: String) -> Option<u32> {
    let target = if address.contains(':') {
        address
    } else {
        format!("{address}:25565")
    };
    let started = std::time::Instant::now();
    let connect = tokio::net::TcpStream::connect(target);
    match tokio::time::timeout(std::time::Duration::from_secs(3), connect).await {
        Ok(Ok(_)) => u32::try_from(started.elapsed().as_millis()).ok(),
        _ => None,
    }
}

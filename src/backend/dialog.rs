use std::io;
use std::path::PathBuf;
use std::process::{Command, Output};

fn run(mut command: Command) -> io::Result<Output> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command.output()
}

fn command(program: &str, arguments: &[&str]) -> Command {
    let mut command = Command::new(program);
    command.args(arguments);
    command
}

fn ask() -> Result<Option<PathBuf>, String> {
    let output = if cfg!(windows) {
        run(command(
            "powershell",
            &[
                "-NoProfile",
                "-STA",
                "-Command",
                "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
                 Add-Type -AssemblyName System.Windows.Forms; \
                 $d = New-Object System.Windows.Forms.OpenFileDialog; \
                 $d.Filter = 'Modrinth (*.mrpack)|*.mrpack'; \
                 if ($d.ShowDialog() -eq 'OK') { $d.FileName }",
            ],
        ))
    } else if cfg!(target_os = "macos") {
        run(command(
            "osascript",
            &["-e", "POSIX path of (choose file of type {\"mrpack\"})"],
        ))
    } else {
        match run(command(
            "zenity",
            &["--file-selection", "--file-filter=*.mrpack"],
        )) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                run(command("kdialog", &["--getopenfilename", ".", "*.mrpack"]))
            }
            other => other,
        }
    };
    let output = output.map_err(|_| {
        "Не удалось открыть окно выбора. Вставьте путь или перетащите файл в окно.".to_string()
    })?;
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok((output.status.success() && !path.is_empty()).then(|| PathBuf::from(path)))
}

pub async fn pick_mrpack() -> Result<Option<PathBuf>, String> {
    tokio::task::spawn_blocking(ask)
        .await
        .map_err(|e| e.to_string())?
}

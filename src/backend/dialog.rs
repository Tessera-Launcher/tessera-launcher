use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use super::avatar;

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

struct Filter {
    name: &'static str,
    extensions: &'static [&'static str],
}

fn ask(filter: &Filter) -> Result<Option<PathBuf>, String> {
    let patterns: Vec<String> = filter
        .extensions
        .iter()
        .flat_map(|e| [format!("*.{e}"), format!("*.{}", e.to_uppercase())])
        .collect();
    let output = if cfg!(windows) {
        let script = format!(
            "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
             Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.OpenFileDialog; \
             $d.Filter = '{}|{}'; \
             if ($d.ShowDialog() -eq 'OK') {{ $d.FileName }}",
            filter.name,
            patterns.join(";")
        );
        run(command(
            "powershell",
            &["-NoProfile", "-STA", "-Command", &script],
        ))
    } else if cfg!(target_os = "macos") {
        let types: Vec<String> = filter
            .extensions
            .iter()
            .map(|e| format!("\"{e}\""))
            .collect();
        let script = format!(
            "POSIX path of (choose file of type {{{}}})",
            types.join(", ")
        );
        run(command("osascript", &["-e", &script]))
    } else {
        let zenity = format!("--file-filter={}", patterns.join(" "));
        match run(command("zenity", &["--file-selection", &zenity])) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => run(command(
                "kdialog",
                &["--getopenfilename", ".", &patterns.join(" ")],
            )),
            other => other,
        }
    };
    let output = output.map_err(|_| {
        tr!(
            "Не удалось открыть окно выбора. Перетащите файл в окно лаунчера.",
            "Couldn't open the file dialog. Drag the file into the launcher window."
        )
        .to_string()
    })?;
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok((output.status.success() && !path.is_empty()).then(|| PathBuf::from(path)))
}

async fn pick(filter: Filter) -> Result<Option<PathBuf>, String> {
    tokio::task::spawn_blocking(move || ask(&filter))
        .await
        .map_err(|e| e.to_string())?
}

fn ask_save(suggested: &Path) -> Result<Option<PathBuf>, String> {
    let output = if cfg!(windows) {
        let mut shell = command(
            "powershell",
            &[
                "-NoProfile",
                "-STA",
                "-Command",
                "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
                 Add-Type -AssemblyName System.Windows.Forms; \
                 $d = New-Object System.Windows.Forms.SaveFileDialog; \
                 $d.Filter = 'Modrinth|*.mrpack'; \
                 $d.InitialDirectory = Split-Path $env:TESSERA_SAVE; \
                 $d.FileName = Split-Path -Leaf $env:TESSERA_SAVE; \
                 if ($d.ShowDialog() -eq 'OK') { $d.FileName }",
            ],
        );
        shell.env("TESSERA_SAVE", suggested);
        run(shell)
    } else if cfg!(target_os = "macos") {
        let mut script = command(
            "osascript",
            &[
                "-e",
                "on run argv",
                "-e",
                "POSIX path of (choose file name default name (item 1 of argv))",
                "-e",
                "end run",
            ],
        );
        script.arg(suggested.file_name().unwrap_or_default());
        run(script)
    } else {
        let mut zenity = command(
            "zenity",
            &["--file-selection", "--save", "--confirm-overwrite"],
        );
        let mut argument = std::ffi::OsString::from("--filename=");
        argument.push(suggested);
        zenity.arg(argument);
        match run(zenity) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let mut kdialog = command("kdialog", &["--getsavefilename"]);
                kdialog.arg(suggested);
                run(kdialog)
            }
            other => other,
        }
    };
    let output = output.map_err(|_| {
        tr!(
            "Не удалось открыть окно выбора. Впишите путь вручную.",
            "Couldn't open the file dialog. Type the path instead."
        )
        .to_string()
    })?;
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok((output.status.success() && !path.is_empty()).then(|| PathBuf::from(path)))
}

fn ask_folder() -> Result<Option<PathBuf>, String> {
    let output = if cfg!(windows) {
        run(command(
            "powershell",
            &[
                "-NoProfile",
                "-STA",
                "-Command",
                "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
                 Add-Type -AssemblyName System.Windows.Forms; \
                 $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
                 if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath }",
            ],
        ))
    } else if cfg!(target_os = "macos") {
        run(command(
            "osascript",
            &["-e", "POSIX path of (choose folder)"],
        ))
    } else {
        match run(command("zenity", &["--file-selection", "--directory"])) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                run(command("kdialog", &["--getexistingdirectory", "."]))
            }
            other => other,
        }
    };
    let output = output.map_err(|_| {
        tr!(
            "Не удалось открыть окно выбора папки.",
            "Couldn't open the folder dialog."
        )
        .to_string()
    })?;
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok((output.status.success() && !path.is_empty()).then(|| PathBuf::from(path)))
}

pub async fn pick_folder() -> Result<Option<PathBuf>, String> {
    tokio::task::spawn_blocking(ask_folder)
        .await
        .map_err(|e| e.to_string())?
}

pub async fn save_mrpack(suggested: PathBuf) -> Result<Option<PathBuf>, String> {
    tokio::task::spawn_blocking(move || ask_save(&suggested))
        .await
        .map_err(|e| e.to_string())?
}

pub async fn pick_mrpack() -> Result<Option<PathBuf>, String> {
    pick(Filter {
        name: "Modrinth",
        extensions: &["mrpack"],
    })
    .await
}

pub async fn pick_picture() -> Result<Option<PathBuf>, String> {
    pick(Filter {
        name: "Images",
        extensions: &avatar::EXTENSIONS,
    })
    .await
}

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use lighty_launcher::java::JavaDistribution;
use lighty_launcher::prelude::AppState;

const BINARY: &str = if cfg!(windows) { "java.exe" } else { "java" };

#[derive(Debug, Clone, Default)]
pub struct Installed {
    pub system: BTreeMap<u8, PathBuf>,
    pub managed: BTreeSet<u8>,
}

pub fn required(mc: &str) -> u8 {
    if mc == "1.17" || mc.starts_with("1.17.") {
        16
    } else {
        crate::model::java_major(mc)
    }
}

fn parse_release(text: &str) -> Option<(u8, Option<String>)> {
    let value = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches('"').to_string())
    };
    let version = value("JAVA_VERSION")?;
    let mut parts = version.split(['.', '_', '-', '+']);
    let mut major: u8 = parts.next()?.parse().ok()?;
    if major == 1 {
        major = parts.next()?.parse().ok()?;
    }
    Some((major, value("OS_ARCH")))
}

fn native(arch: Option<&str>) -> bool {
    let Some(arch) = arch else {
        return true;
    };
    match std::env::consts::ARCH {
        "x86_64" => matches!(arch, "x86_64" | "amd64"),
        "aarch64" => matches!(arch, "aarch64" | "arm64"),
        "x86" => matches!(arch, "x86" | "i386" | "i586" | "i686"),
        _ => true,
    }
}

fn inspect(home: &Path) -> Option<u8> {
    if !home.join("bin").join(BINARY).is_file() {
        return None;
    }
    let (major, arch) = parse_release(&std::fs::read_to_string(home.join("release")).ok()?)?;
    native(arch.as_deref()).then_some(major)
}

fn roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(windows) {
        for variable in ["ProgramFiles", "LOCALAPPDATA"] {
            let Some(base) = std::env::var_os(variable).map(PathBuf::from) else {
                continue;
            };
            for vendor in [
                "Java",
                "Eclipse Adoptium",
                "Microsoft",
                "Zulu",
                "BellSoft",
                "Amazon Corretto",
                "Programs\\Eclipse Adoptium",
            ] {
                roots.push(base.join(vendor));
            }
        }
    } else if cfg!(target_os = "macos") {
        roots.push("/Library/Java/JavaVirtualMachines".into());
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            roots.push(home.join("Library/Java/JavaVirtualMachines"));
        }
    } else {
        roots.extend(["/usr/lib/jvm", "/usr/java", "/opt/java"].map(PathBuf::from));
    }
    roots
}

fn candidates() -> Vec<PathBuf> {
    let mut homes = Vec::new();
    if let Some(home) = std::env::var_os("JAVA_HOME") {
        homes.push(PathBuf::from(home));
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            if let Ok(binary) = std::fs::canonicalize(dir.join(BINARY))
                && let Some(home) = binary.parent().and_then(Path::parent)
            {
                homes.push(home.to_path_buf());
            }
        }
    }
    for root in roots() {
        for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
            let path = entry.path();
            let bundle = path.join("Contents").join("Home");
            homes.push(if bundle.is_dir() { bundle } else { path });
        }
    }
    homes
}

fn system() -> BTreeMap<u8, PathBuf> {
    let mut found = BTreeMap::new();
    for home in candidates() {
        if let Some(major) = inspect(&home) {
            found.entry(major).or_insert(home);
        }
    }
    found
}

fn runtime_dir(java_dirs: &Path, major: u8) -> PathBuf {
    let distribution = JavaDistribution::Temurin
        .get_fallback(major)
        .unwrap_or(JavaDistribution::Temurin);
    java_dirs.join(format!("{}_{major}", distribution.get_name()))
}

fn ready(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let root = entry.path();
            root.join("bin").join(BINARY).is_file()
                || root.join("Contents/Home/bin").join(BINARY).is_file()
        })
}

fn link(target: &Path, link: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
        status
            .success()
            .then_some(())
            .ok_or_else(|| std::io::Error::other("mklink"))
    }
}

fn adopt_into(java_dirs: &Path, major: u8, home: &Path) -> std::io::Result<()> {
    let dir = runtime_dir(java_dirs, major);
    if ready(&dir) {
        return Ok(());
    }
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::create_dir_all(&dir)?;
    link(home, &dir.join("system"))
}

pub fn discard(java_dirs: &Path, major: u8) {
    let _ = std::fs::remove_dir_all(runtime_dir(java_dirs, major));
}

pub fn adopt(java_dirs: &Path, major: u8) {
    let found = system();
    let fallback = (major == 16).then(|| found.get(&17)).flatten();
    if let Some(home) = found.get(&major).or(fallback) {
        let _ = adopt_into(java_dirs, major, home);
    }
}

pub async fn scan() -> Installed {
    tokio::task::spawn_blocking(|| {
        let dirs = AppState::data_dir().join("java");
        Installed {
            system: system(),
            managed: [8, 16, 17, 21, 25]
                .into_iter()
                .filter(|major| ready(&runtime_dir(&dirs, *major)))
                .collect(),
        }
    })
    .await
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_release_files() {
        assert_eq!(
            parse_release("IMPLEMENTOR=\"x\"\nJAVA_VERSION=\"21.0.2\"\nOS_ARCH=\"x86_64\"\n"),
            Some((21, Some("x86_64".into())))
        );
        assert_eq!(parse_release("JAVA_VERSION=\"1.8.0_392\""), Some((8, None)));
        assert_eq!(parse_release("JAVA_VERSION=\"25\""), Some((25, None)));
        assert_eq!(parse_release("OS_ARCH=\"amd64\""), None);
    }

    #[cfg(unix)]
    #[test]
    fn links_system_java_once() {
        let base = std::env::temp_dir().join(format!("tessera-java-{}", std::process::id()));
        let home = base.join("home");
        std::fs::create_dir_all(home.join("bin")).unwrap();
        std::fs::write(home.join("bin/java"), "").unwrap();
        std::fs::write(home.join("release"), "JAVA_VERSION=\"21\"").unwrap();
        let dirs = base.join("java");
        assert_eq!(inspect(&home), Some(21));
        adopt_into(&dirs, 21, &home).unwrap();
        adopt_into(&dirs, 21, &home).unwrap();
        assert!(ready(&runtime_dir(&dirs, 21)));
        std::fs::remove_dir_all(runtime_dir(&dirs, 21)).unwrap();
        assert!(home.join("bin/java").exists());
        std::fs::remove_dir_all(base).unwrap();
    }
}

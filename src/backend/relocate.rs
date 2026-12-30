use std::fs;
use std::io;
use std::path::{Path, PathBuf};

enum Step {
    Renamed(PathBuf, PathBuf),
    Copied(PathBuf, PathBuf),
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&source, &target)?;
        } else if kind.is_symlink() {
            link(&source, &target)?;
        } else {
            fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn link(source: &Path, target: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(fs::read_link(source)?, target)
}

#[cfg(not(unix))]
fn link(source: &Path, target: &Path) -> io::Result<()> {
    fs::copy(source, target).map(|_| ())
}

fn check(from: &Path, to: &Path, names: &[String]) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| {
        trf!(
            "Не удалось создать папку: {e}",
            "Couldn't create the folder: {e}"
        )
    })?;
    let target = to.canonicalize().map_err(|e| {
        trf!(
            "Не удалось открыть папку: {e}",
            "Couldn't open the folder: {e}"
        )
    })?;
    for name in names {
        if let Ok(source) = from.join(name).canonicalize()
            && target.starts_with(&source)
        {
            return Err(tr!(
                "Нельзя переносить сборки внутрь самой сборки",
                "Builds can't be moved inside a build"
            )
            .into());
        }
        if from.join(name).exists() && to.join(name).exists() {
            return Err(trf!(
                "В выбранной папке уже есть {name}",
                "The chosen folder already has {name}"
            ));
        }
    }
    Ok(())
}

fn undo(steps: Vec<Step>) {
    for step in steps.into_iter().rev() {
        match step {
            Step::Renamed(from, to) => {
                let _ = fs::rename(to, from);
            }
            Step::Copied(_, to) => {
                let _ = fs::remove_dir_all(to);
            }
        }
    }
}

pub fn relocate(from: &Path, to: &Path, names: &[String]) -> Result<Vec<PathBuf>, String> {
    check(from, to, names)?;
    let mut steps = Vec::new();
    for name in names {
        let (source, target) = (from.join(name), to.join(name));
        if !source.is_dir() {
            continue;
        }
        if fs::rename(&source, &target).is_ok() {
            steps.push(Step::Renamed(source, target));
            continue;
        }
        steps.push(Step::Copied(source.clone(), target.clone()));
        if let Err(error) = copy_tree(&source, &target) {
            undo(steps);
            return Err(trf!(
                "Не удалось перенести {name}: {error}",
                "Couldn't move {name}: {error}"
            ));
        }
    }
    Ok(steps
        .into_iter()
        .filter_map(|step| match step {
            Step::Copied(source, _) => Some(source),
            Step::Renamed(..) => None,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn build(root: &Path, name: &str) {
        fs::create_dir_all(root.join(name).join("mods")).unwrap();
        fs::write(root.join(name).join("mods/a.jar"), "a").unwrap();
    }

    #[test]
    fn moves_builds_and_leaves_other_files() {
        let root = scratch("move");
        let (from, to) = (root.join("from"), root.join("to"));
        build(&from, "build-1");
        fs::write(from.join("launcher.json"), "{}").unwrap();
        let names = ["build-1".to_string(), "build-2".to_string()];
        assert!(relocate(&from, &to, &names).unwrap().is_empty());
        assert!(to.join("build-1/mods/a.jar").is_file());
        assert!(!from.join("build-1").exists());
        assert!(from.join("launcher.json").is_file());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refuses_to_overwrite_or_nest() {
        let root = scratch("refuse");
        let (from, to) = (root.join("from"), root.join("to"));
        build(&from, "build-1");
        build(&to, "build-1");
        let names = ["build-1".to_string()];
        assert!(relocate(&from, &to, &names).is_err());
        assert!(relocate(&from, &from.join("build-1/inner"), &names).is_err());
        assert!(from.join("build-1/mods/a.jar").is_file());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn copies_trees_between_places() {
        let root = scratch("copy");
        build(&root, "build-1");
        copy_tree(&root.join("build-1"), &root.join("copy")).unwrap();
        assert!(root.join("copy/mods/a.jar").is_file());
        fs::remove_dir_all(root).unwrap();
    }
}

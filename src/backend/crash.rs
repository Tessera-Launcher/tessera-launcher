#[derive(Debug, Default)]
pub struct Watch {
    cause: Option<[&'static str; 2]>,
    detail: Option<String>,
    description: Option<String>,
}

const CAUSES: [(&[&str], [&str; 2]); 7] = [
    (
        &["java.lang.OutOfMemoryError"],
        [
            "Игре не хватило памяти. Увеличьте Xmx в настройках сборки.",
            "The game ran out of memory. Raise Xmx in the build settings.",
        ],
    ),
    (
        &[
            "Could not reserve enough space",
            "insufficient memory for the Java Runtime",
            "Invalid maximum heap size",
        ],
        [
            "Java не смогла получить столько памяти. Уменьшите Xmx в настройках сборки.",
            "Java couldn't get that much memory. Lower Xmx in the build settings.",
        ],
    ),
    (
        &["UnsupportedClassVersionError"],
        [
            "Мод или игра требуют более новую версию Java.",
            "The mod or game needs a newer Java version.",
        ],
    ),
    (
        &["DuplicateModsFoundException", "Duplicate mods found"],
        [
            "Один и тот же мод установлен дважды. Удалите лишний файл.",
            "The same mod is installed twice. Remove the extra file.",
        ],
    ),
    (
        &[
            "Incompatible mods found",
            "incompatible with the game or each other",
            "Missing or unsupported mandatory dependencies",
        ],
        [
            "Моды несовместимы или не хватает зависимости.",
            "Mods are incompatible or a dependency is missing.",
        ],
    ),
    (
        &[
            "MixinApplyError",
            "Mixin apply failed",
            "InvalidInjectionException",
        ],
        [
            "Один из модов не подходит к этой версии игры или конфликтует с другим.",
            "One of the mods doesn't fit this game version or conflicts with another.",
        ],
    ),
    (
        &[
            "GLFW error 65542",
            "GLFW error 65543",
            "Pixel format not accelerated",
            "does not appear to support OpenGL",
        ],
        [
            "Видеокарта или драйвер не поддерживают нужную версию OpenGL. Обновите драйвер.",
            "Your GPU or driver doesn't support the required OpenGL version. Update the driver.",
        ],
    ),
];

fn short(text: &str) -> String {
    let mut out: String = text.chars().take(220).collect();
    if out.len() < text.len() {
        out.push('…');
    }
    out
}

impl Watch {
    pub fn feed(&mut self, line: &str) {
        if self.cause.is_none() {
            self.cause = CAUSES
                .iter()
                .find(|(needles, _)| needles.iter().any(|n| line.contains(n)))
                .map(|(_, text)| *text);
        }
        let trimmed = line.trim();
        if self.detail.is_none() {
            if trimmed.starts_with("- ")
                && (trimmed.contains(" requires ") || trimmed.contains("Replace mod"))
            {
                self.detail = Some(short(trimmed.trim_start_matches("- ")));
            } else if let Some(at) = line.find("from mod ") {
                let name: String = line[at + 9..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || "-_".contains(*c))
                    .collect();
                if !name.is_empty() && self.cause.is_some() {
                    self.detail = Some(trf!("Мод: {name}", "Mod: {name}"));
                }
            }
        }
        if self.description.is_none()
            && let Some(text) = trimmed.strip_prefix("Description: ")
        {
            self.description = Some(short(text));
        }
    }

    pub fn report(&self, code: Option<i32>) -> String {
        let cause = self
            .cause
            .map(|[ru, en]| if crate::i18n::english() { en } else { ru });
        match (cause, &self.detail, &self.description) {
            (Some(cause), Some(detail), _) => format!("{cause}\n{detail}"),
            (Some(cause), None, _) => cause.to_string(),
            (None, _, Some(description)) => {
                trf!("Ошибка игры: {description}", "Game error: {description}")
            }
            (None, _, None) if code.is_none() => tr!(
                "Процесс игры завершила система. Возможно, не хватило памяти.",
                "The system killed the game process. It may have run out of memory."
            )
            .to_string(),
            _ => tr!(
                "Причину определить не удалось, подробности есть в логе.",
                "The cause is unclear, see the log for details."
            )
            .to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(lines: &[&str]) -> String {
        let mut watch = Watch::default();
        for line in lines {
            watch.feed(line);
        }
        watch.report(Some(1))
    }

    #[test]
    fn names_known_causes() {
        assert!(report(&["java.lang.OutOfMemoryError: Java heap space"]).contains("Увеличьте Xmx"));
        let fabric = report(&[
            "Incompatible mods found!",
            "\t - Mod 'Sodium' (sodium) 0.6 requires version 1.0 of fabric-api, which is missing!",
        ]);
        assert!(fabric.contains("зависимости") && fabric.contains("fabric-api"));
        let mixin = report(&[
            "org.spongepowered.asm.mixin.transformer.throwables.MixinApplyError: from mod iris in",
        ]);
        assert!(mixin.ends_with("Мод: iris"));
    }

    #[test]
    fn falls_back_to_crash_description() {
        assert_eq!(
            report(&["Description: Rendering screen"]),
            "Ошибка игры: Rendering screen"
        );
        assert!(report(&["all good"]).contains("в логе"));
        assert!(Watch::default().report(None).contains("система"));
    }
}

//! Сколько памяти в компьютере и сколько из неё можно отдать игре.

/// Столько оставляем системе и самой Java сверх кучи.
const RESERVED_GB: u32 = 2;
/// Предел ползунка, если объём памяти узнать не удалось.
const FALLBACK_MAX: u8 = 16;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    /// Объём оперативной памяти в гигабайтах; `None`, если неизвестен.
    pub total: Option<u32>,
}

impl Memory {
    pub fn detect() -> Self {
        Self {
            total: total_bytes().map(gigabytes),
        }
    }

    /// Больше этого выделить нельзя.
    pub fn max(self) -> u8 {
        self.total.map_or(FALLBACK_MAX, |total| {
            u8::try_from(total.saturating_sub(RESERVED_GB).max(1)).unwrap_or(u8::MAX)
        })
    }

    /// Половина памяти, но не больше 8 ГБ: дальше растут только паузы сборщика.
    pub fn recommended(self) -> u8 {
        let half = self.total.map_or(4, |total| (total / 2).clamp(1, 8) as u8);
        half.min(self.max())
    }

    pub fn clamp(self, gb: u8) -> u8 {
        gb.clamp(1, self.max())
    }
}

/// Система видит чуть меньше установленного (часть забирает железо),
/// поэтому округляем до ближайшего гигабайта.
fn gigabytes(bytes: u64) -> u32 {
    const GB: u64 = 1 << 30;
    u32::try_from((bytes + GB / 2) / GB).unwrap_or(u32::MAX)
}

#[cfg(target_os = "linux")]
fn total_bytes() -> Option<u64> {
    parse_meminfo(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(any(target_os = "linux", test))]
fn parse_meminfo(text: &str) -> Option<u64> {
    let line = text.lines().find_map(|l| l.strip_prefix("MemTotal:"))?;
    let kb: u64 = line.split_whitespace().next()?.parse().ok()?;
    Some(kb * 1024)
}

#[cfg(target_os = "macos")]
fn total_bytes() -> Option<u64> {
    let output = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .ok()?;
    String::from_utf8(output.stdout).ok()?.trim().parse().ok()
}

#[cfg(target_os = "windows")]
fn total_bytes() -> Option<u64> {
    /// `MEMORYSTATUSEX` из WinAPI.
    #[repr(C)]
    struct Status {
        length: u32,
        load: u32,
        total_physical: u64,
        available_physical: u64,
        total_page_file: u64,
        available_page_file: u64,
        total_virtual: u64,
        available_virtual: u64,
        available_extended: u64,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(status: *mut Status) -> i32;
    }
    // SAFETY: все поля — целые числа, нули для них допустимы.
    let mut status: Status = unsafe { std::mem::zeroed() };
    status.length = size_of::<Status>() as u32;
    // SAFETY: структура нужного размера, и `length` заполнен, как требует API.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0).then_some(status.total_physical)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn total_bytes() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_follow_installed_memory() {
        let bytes = parse_meminfo("MemTotal:        8048576 kB\nMemFree: 1 kB\n").unwrap();
        assert_eq!(gigabytes(bytes), 8);
        for (total, max, recommended) in [(2, 1, 1), (4, 2, 2), (8, 6, 4), (64, 62, 8)] {
            let memory = Memory { total: Some(total) };
            assert_eq!((memory.max(), memory.recommended()), (max, recommended));
        }
        assert_eq!(Memory { total: Some(8) }.clamp(16), 6);
        assert_eq!(Memory { total: None }.max(), 16);
    }
}

use std::time::{SystemTime, UNIX_EPOCH};

static OFFSET: std::sync::OnceLock<time::UtcOffset> = std::sync::OnceLock::new();

pub fn set_offset(offset: time::UtcOffset) {
    let _ = OFFSET.set(offset);
}

pub fn clock(time: u64) -> String {
    let offset = OFFSET.get().copied().unwrap_or(time::UtcOffset::UTC);
    time::OffsetDateTime::from_unix_timestamp(time as i64).map_or_else(
        |_| String::new(),
        |moment| {
            let local = moment.to_offset(offset);
            format!("{:02}:{:02}", local.hour(), local.minute())
        },
    )
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

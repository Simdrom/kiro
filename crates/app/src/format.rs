//! Human-readable formatting for durations, timestamps and numbers.

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// Format seconds into a compact readable string: `12h 34m`, `45m`, or `2m 10s`.
pub fn duration(secs: i64) -> String {
    let s = secs.max(0);
    let hours = s / 3600;
    let mins = (s % 3600) / 60;
    let rem = s % 60;
    if hours >= 100 {
        format!("{hours}h")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else if mins > 0 {
        format!("{mins}m")
    } else {
        format!("{rem}s")
    }
}

/// Format seconds with exact precision for live timers: `01:23:45`.
pub fn timer(secs: i64) -> String {
    let s = secs.max(0);
    format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
}

/// Format a Unix timestamp as local date and time.
pub fn datetime(unix_secs: i64, clock_24h: bool) -> String {
    let Ok(ts) = Timestamp::from_second(unix_secs) else {
        return "—".to_owned();
    };
    let z = ts.to_zoned_datetime(TimeZone::system());
    let time = if clock_24h {
        format!("{:02}:{:02}", z.hour(), z.minute())
    } else {
        let h = z.hour();
        let (h12, ap) = if h == 0 {
            (12, "AM")
        } else if h < 12 {
            (h, "AM")
        } else if h == 12 {
            (12, "PM")
        } else {
            (h - 12, "PM")
        };
        format!("{h12}:{:02} {ap}", z.minute())
    };
    format!("{:02}/{:02}/{} {time}", z.day(), z.month(), z.year())
}

/// Format relative time from `now`.
pub fn relative(unix_secs: Option<i64>, now: i64) -> String {
    let Some(t) = unix_secs else {
        return "Never".to_owned();
    };
    let diff = (now - t).max(0);
    if diff < 60 {
        "Just now".to_owned()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else if diff < 86_400 * 30 {
        format!("{}d ago", diff / 86_400)
    } else {
        datetime(t, true)
    }
}

/// Format bytes cleanly (`42 KB`, `1.4 MB`).
pub fn bytes(b: u64) -> String {
    if b < 1024 {
        format!("{b} B")
    } else if b < 1024 * 1024 {
        format!("{} KB", b / 1024)
    } else {
        format!("{:.1} MB", b as f64 / (1024.0 * 1024.0))
    }
}

pub fn now_unix() -> i64 {
    Timestamp::now().as_second()
}

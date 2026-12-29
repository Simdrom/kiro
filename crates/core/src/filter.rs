//! Filtering and sorting helpers for the game library and session log.

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use crate::model::{Game, GameStatus, Launcher, Session};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SortBy {
    #[default]
    Playtime,
    LastPlayed,
    Title,
    Sessions,
    AvgSession,
    Score,
}

impl SortBy {
    pub const ALL: [Self; 6] =
        [Self::Playtime, Self::LastPlayed, Self::Title, Self::Sessions, Self::AvgSession, Self::Score];

    pub fn label(self) -> &'static str {
        match self {
            Self::Playtime => "Playtime",
            Self::LastPlayed => "Last played",
            Self::Title => "Title",
            Self::Sessions => "Sessions",
            Self::AvgSession => "Avg session",
            Self::Score => "Score",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Period {
    #[default]
    AllTime,
    Today,
    Last7Days,
    Last30Days,
    Last90Days,
    ThisYear,
}

impl Period {
    pub const ALL: [Self; 6] =
        [Self::AllTime, Self::Today, Self::Last7Days, Self::Last30Days, Self::Last90Days, Self::ThisYear];

    pub fn label(self) -> &'static str {
        match self {
            Self::AllTime => "All time",
            Self::Today => "Today",
            Self::Last7Days => "7 days",
            Self::Last30Days => "30 days",
            Self::Last90Days => "90 days",
            Self::ThisYear => "This year",
        }
    }

    pub fn cutoff_unix(self, now: i64) -> Option<i64> {
        self.cutoff_unix_in(now, &TimeZone::system())
    }

    fn cutoff_unix_in(self, now: i64, tz: &TimeZone) -> Option<i64> {
        const DAY: i64 = 86_400;
        let today = Timestamp::from_second(now).ok().map(|ts| ts.to_zoned_datetime(tz.clone()).date());

        match self {
            Self::AllTime => None,
            Self::Today => today.and_then(|d| start_of_local_day(d, tz)).or(Some(now - DAY)),
            Self::Last7Days => today
                .and_then(|d| start_of_local_day(days_ago_date(d, 6), tz))
                .or(Some(now - 7 * DAY)),
            Self::Last30Days => today
                .and_then(|d| start_of_local_day(days_ago_date(d, 29), tz))
                .or(Some(now - 30 * DAY)),
            Self::Last90Days => today
                .and_then(|d| start_of_local_day(days_ago_date(d, 89), tz))
                .or(Some(now - 90 * DAY)),
            Self::ThisYear => today
                .and_then(|d| Date::new(d.year(), 1, 1).ok())
                .and_then(|jan1| start_of_local_day(jan1, tz))
                .or(Some(now - 365 * DAY)),
        }
    }
}

fn start_of_local_day(date: Date, tz: &TimeZone) -> Option<i64> {
    date.at(0, 0, 0, 0).to_zoned_datetime(tz.clone()).ok().map(|z| z.timestamp().as_second())
}

fn days_ago_date(today: Date, n: usize) -> Date {
    let mut d = today;
    for _ in 0..n {
        if let Ok(prev) = d.yesterday() {
            d = prev;
        }
    }
    d
}

#[derive(Debug, Clone, Default)]
pub struct GameFilter {
    pub query: String,
    pub status: Option<GameStatus>,
    pub launcher: Option<Launcher>,
    pub category: Option<String>,
    pub period: Period,
    pub include_hidden: bool,
    pub min_minutes: i64,
    pub sort_by: SortBy,
    pub descending: bool,
}

impl GameFilter {
    pub fn new() -> Self {
        Self { descending: true, ..Self::default() }
    }

    pub fn apply<'a>(&self, games: &'a [Game], now: i64) -> Vec<&'a Game> {
        let q = self.query.trim().to_ascii_lowercase();
        let cutoff = self.period.cutoff_unix(now);
        let min_secs = self.min_minutes.max(0) * 60;

        let mut out: Vec<&Game> = games
            .iter()
            .filter(|g| {
                if !self.include_hidden && g.hidden {
                    return false;
                }
                if let Some(st) = self.status
                    && g.status != st
                {
                    return false;
                }
                if let Some(l) = self.launcher
                    && g.launcher != l
                {
                    return false;
                }
                if let Some(ref cat) = self.category
                    && !g.category.eq_ignore_ascii_case(cat)
                {
                    return false;
                }
                if g.total_secs < min_secs {
                    return false;
                }
                if let Some(c) = cutoff
                    && g.last_played_at.unwrap_or(0) < c
                {
                    return false;
                }
                if !q.is_empty() {
                    let hit = g.title.to_ascii_lowercase().contains(&q)
                        || g.exe_name.to_ascii_lowercase().contains(&q)
                        || g.category.to_ascii_lowercase().contains(&q)
                        || g.launcher.label().to_ascii_lowercase().contains(&q);
                    if !hit {
                        return false;
                    }
                }
                true
            })
            .collect();

        out.sort_by(|a, b| {
            // Pinned games always appear first.
            match b.pinned.cmp(&a.pinned) {
                std::cmp::Ordering::Equal => {
                    let ord = match self.sort_by {
                        SortBy::Playtime => a.total_secs.cmp(&b.total_secs),
                        SortBy::LastPlayed => {
                            a.last_played_at.unwrap_or(0).cmp(&b.last_played_at.unwrap_or(0))
                        }
                        SortBy::Title => a.title.to_ascii_lowercase().cmp(&b.title.to_ascii_lowercase()),
                        SortBy::Sessions => a.session_count.cmp(&b.session_count),
                        SortBy::AvgSession => a.avg_session_secs().cmp(&b.avg_session_secs()),
                        SortBy::Score => a.score.unwrap_or(0).cmp(&b.score.unwrap_or(0)),
                    };
                    if self.descending { ord.reverse() } else { ord }
                        .then_with(|| a.title.to_ascii_lowercase().cmp(&b.title.to_ascii_lowercase()))
                }
                other => other,
            }
        });
        out
    }
}

#[derive(Debug, Clone, Default)]
pub struct SessionFilter {
    pub query: String,
    pub game_id: Option<i64>,
    pub launcher: Option<Launcher>,
    pub period: Period,
    pub min_minutes: i64,
}

impl SessionFilter {
    pub fn apply<'a>(&self, sessions: &'a [Session], now: i64) -> Vec<&'a Session> {
        let q = self.query.trim().to_ascii_lowercase();
        let cutoff = self.period.cutoff_unix(now);
        let min_secs = self.min_minutes.max(0) * 60;

        sessions
            .iter()
            .filter(|s| {
                if let Some(id) = self.game_id
                    && s.game_id != id
                {
                    return false;
                }
                if let Some(l) = self.launcher
                    && s.launcher != l
                {
                    return false;
                }
                if s.duration_secs < min_secs {
                    return false;
                }
                if let Some(c) = cutoff
                    && s.started_at < c
                {
                    return false;
                }
                q.is_empty()
                    || s.game_title.to_ascii_lowercase().contains(&q)
                    || s.launcher.label().to_ascii_lowercase().contains(&q)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use jiff::tz::Offset;

    use super::*;

    fn mk_session(id: i64, started_at: i64) -> Session {
        Session {
            id,
            game_id: 1,
            game_title: "Hades".to_owned(),
            launcher: Launcher::Steam,
            started_at,
            ended_at: started_at + 1800,
            duration_secs: 1800,
        }
    }

    #[test]
    fn today_cutoff_starts_at_local_midnight() {
        let tz = TimeZone::fixed(Offset::from_seconds(3600).unwrap());
        // 2026-12-29 19:20:00+01:00 -> 2026-12-29 18:20:00Z
        let now = "2026-12-29T18:20:00Z".parse::<Timestamp>().unwrap().as_second();
        // 2026-12-29 00:00:00+01:00 -> 2026-12-28 23:00:00Z
        let expected = "2026-12-28T23:00:00Z".parse::<Timestamp>().unwrap().as_second();

        assert_eq!(Period::Today.cutoff_unix_in(now, &tz), Some(expected));

        // 2026-12-28 23:30:00+01:00 is still yesterday locally, even though < 24h ago.
        let dec28_late = "2026-12-28T22:30:00Z".parse::<Timestamp>().unwrap().as_second();
        // 2026-12-29 00:05:00+01:00 is today locally.
        let dec29_early = "2026-12-28T23:05:00Z".parse::<Timestamp>().unwrap().as_second();

        let cutoff = Period::Today.cutoff_unix_in(now, &tz).unwrap();
        assert!(dec28_late < cutoff);
        assert!(dec29_early >= cutoff);
    }

    #[test]
    fn all_period_cutoffs_align_to_local_calendar_days() {
        let tz = TimeZone::fixed(Offset::from_seconds(3600).unwrap());
        // 2026-12-29 19:20:00+01:00 -> 2026-12-29 18:20:00Z
        let now = "2026-12-29T18:20:00Z".parse::<Timestamp>().unwrap().as_second();

        // 7 calendar days including today: 2026-12-23..=2026-12-29
        let expected_7d = "2026-12-22T23:00:00Z".parse::<Timestamp>().unwrap().as_second();
        assert_eq!(Period::Last7Days.cutoff_unix_in(now, &tz), Some(expected_7d));

        // 30 calendar days including today: 2026-11-30..=2026-12-29
        let expected_30d = "2026-11-29T23:00:00Z".parse::<Timestamp>().unwrap().as_second();
        assert_eq!(Period::Last30Days.cutoff_unix_in(now, &tz), Some(expected_30d));

        // 90 calendar days including today: 2026-10-01..=2026-12-29
        let expected_90d = "2026-09-30T23:00:00Z".parse::<Timestamp>().unwrap().as_second();
        assert_eq!(Period::Last90Days.cutoff_unix_in(now, &tz), Some(expected_90d));

        // This year: 2026-01-01 00:00:00+01:00 -> 2025-12-31 23:00:00Z
        let expected_year = "2025-12-31T23:00:00Z".parse::<Timestamp>().unwrap().as_second();
        assert_eq!(Period::ThisYear.cutoff_unix_in(now, &tz), Some(expected_year));

        assert_eq!(Period::AllTime.cutoff_unix_in(now, &tz), None);
    }

    #[test]
    fn session_filter_respects_today_cutoff() {
        let now = Timestamp::now().as_second();
        let cutoff = Period::Today.cutoff_unix(now).unwrap();
        let sessions = vec![mk_session(1, cutoff - 1), mk_session(2, cutoff)];
        let filter = SessionFilter { period: Period::Today, ..SessionFilter::default() };

        let matched = filter.apply(&sessions, now);
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].id, 2);
    }
}

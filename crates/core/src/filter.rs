//! Filtering and sorting helpers for the game library and session log.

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
        const DAY: i64 = 86_400;
        match self {
            Self::AllTime => None,
            Self::Today => Some(now - DAY),
            Self::Last7Days => Some(now - 7 * DAY),
            Self::Last30Days => Some(now - 30 * DAY),
            Self::Last90Days => Some(now - 90 * DAY),
            Self::ThisYear => Some(now - 365 * DAY),
        }
    }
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

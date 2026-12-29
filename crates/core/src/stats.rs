//! Analytics, aggregations, heatmaps and streaks computed from games and sessions.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::filter::Period;
use crate::model::{Game, GameStatus, Launcher, Session};

#[derive(Debug, Clone, Default)]
pub struct Overview {
    pub total_games: usize,
    pub active_games: usize,
    pub completed_games: usize,
    pub total_secs: i64,
    pub today_secs: i64,
    pub week_secs: i64,
    pub month_secs: i64,
    pub total_sessions: usize,
    pub avg_session_secs: i64,
    pub longest_session_secs: i64,
    pub longest_session_game: String,
    pub current_streak_days: usize,
    pub best_streak_days: usize,
    pub avg_score: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct DailyPoint {
    pub date: Date,
    pub label: String,
    pub secs: i64,
}

#[derive(Debug, Clone)]
pub struct Share {
    pub name: String,
    pub secs: i64,
    pub count: usize,
}

#[derive(Debug, Clone)]
pub struct SessionBuckets {
    /// `<15m`, `15–30m`, `30–60m`, `1–2h`, `2–4h`, `4h+`.
    pub labels: [&'static str; 6],
    pub counts: [usize; 6],
}

fn local_date(unix_secs: i64) -> Option<Date> {
    let ts = Timestamp::from_second(unix_secs).ok()?;
    Some(ts.to_zoned_datetime(TimeZone::system()).date())
}

fn local_weekday_and_hour(unix_secs: i64) -> Option<(usize, usize)> {
    let ts = Timestamp::from_second(unix_secs).ok()?;
    let dt = ts.to_zoned_datetime(TimeZone::system());
    let wd = dt.weekday().to_monday_zero_offset() as usize;
    let hr = dt.hour() as usize;
    Some((wd.min(6), hr.min(23)))
}

pub fn compute_overview(games: &[Game], sessions: &[Session], now: i64) -> Overview {
    let visible: Vec<&Game> = games.iter().filter(|g| !g.hidden).collect();
    let total_games = visible.len();
    let active_games = visible.iter().filter(|g| g.status == GameStatus::Playing).count();
    let completed_games = visible.iter().filter(|g| g.status == GameStatus::Completed).count();
    let total_secs: i64 = visible.iter().map(|g| g.total_secs).sum();

    let today = local_date(now);
    let week_cut = Period::Last7Days.cutoff_unix(now);
    let month_cut = Period::Last30Days.cutoff_unix(now);

    let mut today_secs = 0;
    let mut week_secs = 0;
    let mut month_secs = 0;
    let mut longest_session_secs = 0;
    let mut longest_session_game = String::new();

    let mut play_days = BTreeSet::new();

    for s in sessions {
        if let Some(d) = local_date(s.started_at) {
            play_days.insert(d);
            if Some(d) == today {
                today_secs += s.duration_secs;
            }
        }
        if week_cut.is_some_and(|c| s.started_at >= c) {
            week_secs += s.duration_secs;
        }
        if month_cut.is_some_and(|c| s.started_at >= c) {
            month_secs += s.duration_secs;
        }
        if s.duration_secs > longest_session_secs {
            longest_session_secs = s.duration_secs;
            longest_session_game.clone_from(&s.game_title);
        }
    }

    let total_sessions = sessions.len();
    let avg_session_secs = if total_sessions == 0 {
        0
    } else {
        sessions.iter().map(|s| s.duration_secs).sum::<i64>() / total_sessions as i64
    };

    let (current_streak_days, best_streak_days) = streaks_from_days(&play_days, today);

    let scores: Vec<f64> = visible.iter().filter_map(|g| g.score.map(f64::from)).collect();
    let avg_score =
        if scores.is_empty() { None } else { Some(scores.iter().sum::<f64>() / scores.len() as f64) };

    Overview {
        total_games,
        active_games,
        completed_games,
        total_secs,
        today_secs,
        week_secs,
        month_secs,
        total_sessions,
        avg_session_secs,
        longest_session_secs,
        longest_session_game,
        current_streak_days,
        best_streak_days,
        avg_score,
    }
}

fn streaks_from_days(days: &BTreeSet<Date>, today: Option<Date>) -> (usize, usize) {
    if days.is_empty() {
        return (0, 0);
    }
    let mut best = 0usize;
    let mut run = 0usize;
    let mut prev: Option<Date> = None;
    for &d in days {
        if let Some(p) = prev
            && p.tomorrow().ok() == Some(d)
        {
            run += 1;
        } else {
            run = 1;
        }
        best = best.max(run);
        prev = Some(d);
    }

    let mut current = 0usize;
    if let Some(t) = today {
        let mut cursor =
            if days.contains(&t) { Some(t) } else { t.yesterday().ok().filter(|y| days.contains(y)) };
        while let Some(c) = cursor {
            if days.contains(&c) {
                current += 1;
                cursor = c.yesterday().ok();
            } else {
                break;
            }
        }
    }
    (current, best)
}

/// Daily playtime series ending today, covering `num_days` days.
pub fn daily_series(
    sessions: &[Session],
    num_days: usize,
    now: i64,
    game_id: Option<i64>,
) -> Vec<DailyPoint> {
    let Some(today) = local_date(now) else {
        return Vec::new();
    };
    let mut map: BTreeMap<Date, i64> = BTreeMap::new();
    for i in 0..num_days {
        let mut d = today;
        for _ in 0..i {
            if let Ok(prev) = d.yesterday() {
                d = prev;
            }
        }
        map.insert(d, 0);
    }
    for s in sessions {
        if let Some(id) = game_id
            && s.game_id != id
        {
            continue;
        }
        if let Some(d) = local_date(s.started_at)
            && let Some(slot) = map.get_mut(&d)
        {
            *slot += s.duration_secs;
        }
    }
    map.into_iter()
        .map(|(date, secs)| DailyPoint { date, label: format!("{}/{}", date.day(), date.month()), secs })
        .collect()
}

/// Playtime aggregated by weekday (Monday = 0 .. Sunday = 6).
pub fn weekday_totals(sessions: &[Session]) -> [i64; 7] {
    let mut out = [0i64; 7];
    for s in sessions {
        if let Some((wd, _)) = local_weekday_and_hour(s.started_at) {
            out[wd] += s.duration_secs;
        }
    }
    out
}

/// Playtime aggregated by hour of day (0..23).
pub fn hourly_totals(sessions: &[Session]) -> [i64; 24] {
    let mut out = [0i64; 24];
    for s in sessions {
        if let Some((_, hr)) = local_weekday_and_hour(s.started_at) {
            out[hr] += s.duration_secs;
        }
    }
    out
}

/// Heatmap of playtime by `[weekday (0=Mon..6=Sun)][hour (0..23)]`.
pub fn weekday_hour_heatmap(sessions: &[Session]) -> [[i64; 24]; 7] {
    let mut grid = [[0i64; 24]; 7];
    for s in sessions {
        if let Some((wd, hr)) = local_weekday_and_hour(s.started_at) {
            grid[wd][hr] += s.duration_secs;
        }
    }
    grid
}

/// Distribution of session lengths across 6 readable buckets.
pub fn session_histogram(sessions: &[Session]) -> SessionBuckets {
    let mut counts = [0usize; 6];
    for s in sessions {
        let mins = s.duration_secs / 60;
        let idx = match mins {
            ..15 => 0,
            15..30 => 1,
            30..60 => 2,
            60..120 => 3,
            120..240 => 4,
            _ => 5,
        };
        counts[idx] += 1;
    }
    SessionBuckets { labels: ["<15m", "15-30m", "30-60m", "1-2h", "2-4h", "4h+"], counts }
}

pub fn shares_by_launcher(games: &[Game]) -> Vec<Share> {
    let mut map: BTreeMap<Launcher, (i64, usize)> = BTreeMap::new();
    for g in games.iter().filter(|g| !g.hidden) {
        let entry = map.entry(g.launcher).or_insert((0, 0));
        entry.0 += g.total_secs;
        entry.1 += 1;
    }
    let mut out: Vec<Share> =
        map.into_iter().map(|(l, (secs, count))| Share { name: l.label().to_owned(), secs, count }).collect();
    out.sort_by(|a, b| b.secs.cmp(&a.secs).then_with(|| b.count.cmp(&a.count)));
    out
}

pub fn shares_by_category(games: &[Game]) -> Vec<Share> {
    let mut map: BTreeMap<String, (i64, usize)> = BTreeMap::new();
    for g in games.iter().filter(|g| !g.hidden) {
        let name = if g.category.trim().is_empty() { "Uncategorized".to_owned() } else { g.category.clone() };
        let entry = map.entry(name).or_insert((0, 0));
        entry.0 += g.total_secs;
        entry.1 += 1;
    }
    let mut out: Vec<Share> =
        map.into_iter().map(|(name, (secs, count))| Share { name, secs, count }).collect();
    out.sort_by(|a, b| b.secs.cmp(&a.secs).then_with(|| b.count.cmp(&a.count)));
    out
}

pub fn shares_by_status(games: &[Game]) -> Vec<Share> {
    let mut map: BTreeMap<GameStatus, (i64, usize)> = BTreeMap::new();
    for g in games.iter().filter(|g| !g.hidden) {
        let entry = map.entry(g.status).or_insert((0, 0));
        entry.0 += g.total_secs;
        entry.1 += 1;
    }
    let mut out: Vec<Share> =
        map.into_iter().map(|(s, (secs, count))| Share { name: s.label().to_owned(), secs, count }).collect();
    out.sort_by(|a, b| b.secs.cmp(&a.secs).then_with(|| b.count.cmp(&a.count)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_session(id: i64, game_id: i64, title: &str, started_at: i64, duration_secs: i64) -> Session {
        Session {
            id,
            game_id,
            game_title: title.to_owned(),
            launcher: Launcher::Steam,
            started_at,
            ended_at: started_at + duration_secs,
            duration_secs,
        }
    }

    #[test]
    fn computes_streaks_and_daily_series() {
        let now = 1_760_000_000_i64;
        let day = 86_400_i64;
        let sessions = vec![
            mk_session(1, 1, "Hades", now - 2 * day, 3600),
            mk_session(2, 1, "Hades", now - day, 1800),
            mk_session(3, 1, "Hades", now, 5400),
        ];
        let games = vec![Game {
            id: 1,
            title: "Hades".into(),
            exe_name: "hades.exe".into(),
            exe_path: String::new(),
            launcher: Launcher::Steam,
            status: GameStatus::Playing,
            category: "Roguelike".into(),
            score: Some(9),
            notes: String::new(),
            pinned: false,
            hidden: false,
            total_secs: 10_800,
            session_count: 3,
            first_played_at: Some(now - 2 * day),
            last_played_at: Some(now),
            created_at: now - 2 * day,
        }];

        let ov = compute_overview(&games, &sessions, now);
        assert_eq!(ov.total_games, 1);
        assert_eq!(ov.total_secs, 10_800);
        assert_eq!(ov.longest_session_secs, 5400);
        assert_eq!(ov.current_streak_days, 3);
        assert_eq!(ov.best_streak_days, 3);
        assert_eq!(ov.avg_score, Some(9.0));

        let series = daily_series(&sessions, 7, now, None);
        assert_eq!(series.len(), 7);
        assert_eq!(series.iter().map(|p| p.secs).sum::<i64>(), 10_800);
    }

    #[test]
    fn buckets_session_lengths() {
        let s = vec![
            mk_session(1, 1, "A", 1_760_000_000, 600),
            mk_session(2, 1, "A", 1_760_000_000, 1200),
            mk_session(3, 1, "A", 1_760_000_000, 2400),
            mk_session(4, 1, "A", 1_760_000_000, 5000),
            mk_session(5, 1, "A", 1_760_000_000, 9000),
            mk_session(6, 1, "A", 1_760_000_000, 20000),
        ];
        let b = session_histogram(&s);
        assert_eq!(b.counts, [1, 1, 1, 1, 1, 1]);
    }
}

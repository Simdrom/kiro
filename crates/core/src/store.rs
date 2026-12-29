//! SQLite persistence layer for Kiro.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use thiserror::Error;

use crate::model::{CustomRule, ExportBundle, Game, GameStatus, Launcher, Session};
use crate::settings::Settings;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub const SCHEMA_VERSION: i64 = 1;

pub struct Store {
    conn: Connection,
    path: Option<PathBuf>,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS games (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    title           TEXT NOT NULL,
    exe_name        TEXT NOT NULL UNIQUE,
    exe_path        TEXT NOT NULL DEFAULT '',
    launcher        TEXT NOT NULL DEFAULT 'standalone',
    status          TEXT NOT NULL DEFAULT 'playing',
    category        TEXT NOT NULL DEFAULT '',
    score           INTEGER,
    notes           TEXT NOT NULL DEFAULT '',
    pinned          INTEGER NOT NULL DEFAULT 0,
    hidden          INTEGER NOT NULL DEFAULT 0,
    created_at      INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id         INTEGER NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    started_at      INTEGER NOT NULL,
    ended_at        INTEGER NOT NULL,
    duration_secs   INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sessions_game_id ON sessions(game_id);
CREATE INDEX IF NOT EXISTS idx_sessions_started_at ON sessions(started_at DESC);

CREATE TABLE IF NOT EXISTS custom_rules (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    exe_name        TEXT NOT NULL UNIQUE,
    title           TEXT NOT NULL,
    launcher        TEXT NOT NULL DEFAULT 'standalone',
    category        TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS kv (
    key             TEXT PRIMARY KEY,
    value           TEXT NOT NULL
);
";

impl Store {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.execute_batch(SCHEMA)?;
        conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        Ok(Self { conn, path: Some(path.to_owned()) })
    }

    pub fn open_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.execute_batch(SCHEMA)?;
        conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        Ok(Self { conn, path: None })
    }

    /// Reads the database schema version without creating or modifying the file.
    pub fn schema_of(path: &Path) -> Result<Option<i64>, StoreError> {
        if !path.is_file() {
            return Ok(None);
        }
        let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        Ok(Some(version))
    }

    pub fn db_size_bytes(&self) -> u64 {
        self.path.as_ref().and_then(|p| std::fs::metadata(p).ok()).map_or(0, |m| m.len())
    }

    pub fn settings(&self) -> Result<Settings, StoreError> {
        let raw: Option<String> = self
            .conn
            .query_row("SELECT value FROM kv WHERE key = 'settings'", [], |r| r.get(0))
            .optional()?;
        match raw {
            Some(s) => Ok(serde_json::from_str(&s)?),
            None => Ok(Settings::default()),
        }
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), StoreError> {
        let json = serde_json::to_string(settings)?;
        self.conn.execute(
            "INSERT INTO kv (key, value) VALUES ('settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json],
        )?;
        Ok(())
    }

    pub fn list_games(&self) -> Result<Vec<Game>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT
                g.id, g.title, g.exe_name, g.exe_path, g.launcher, g.status,
                g.category, g.score, g.notes, g.pinned, g.hidden, g.created_at,
                COALESCE(SUM(s.duration_secs), 0) AS total_secs,
                COUNT(s.id) AS session_count,
                MIN(s.started_at) AS first_played_at,
                MAX(s.ended_at) AS last_played_at
             FROM games g
             LEFT JOIN sessions s ON s.game_id = g.id
             GROUP BY g.id
             ORDER BY total_secs DESC, g.title ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let launcher_str: String = r.get(4)?;
            let status_str: String = r.get(5)?;
            let score_i: Option<i64> = r.get(7)?;
            Ok(Game {
                id: r.get(0)?,
                title: r.get(1)?,
                exe_name: r.get(2)?,
                exe_path: r.get(3)?,
                launcher: Launcher::parse(&launcher_str),
                status: GameStatus::parse(&status_str),
                category: r.get(6)?,
                score: score_i.map(|v| v.clamp(1, 10) as u8),
                notes: r.get(8)?,
                pinned: r.get::<_, i64>(9)? != 0,
                hidden: r.get::<_, i64>(10)? != 0,
                created_at: r.get(11)?,
                total_secs: r.get(12)?,
                session_count: r.get(13)?,
                first_played_at: r.get(14)?,
                last_played_at: r.get(15)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_game(
        &self,
        exe_name: &str,
        exe_path: &str,
        title: &str,
        launcher: Launcher,
        category: &str,
        now: i64,
    ) -> Result<i64, StoreError> {
        let exe_lower = exe_name.trim().to_ascii_lowercase();
        let existing: Option<i64> = self
            .conn
            .query_row("SELECT id FROM games WHERE exe_name = ?1", params![exe_lower], |r| r.get(0))
            .optional()?;
        if let Some(id) = existing {
            if !exe_path.is_empty() {
                self.conn.execute(
                    "UPDATE games SET exe_path = ?1 WHERE id = ?2 AND exe_path = ''",
                    params![exe_path, id],
                )?;
            }
            return Ok(id);
        }
        self.conn.execute(
            "INSERT INTO games (title, exe_name, exe_path, launcher, status, category, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                title,
                exe_lower,
                exe_path,
                launcher.as_str(),
                GameStatus::Playing.as_str(),
                category,
                now
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_game(&self, g: &Game) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE games
             SET title = ?1, exe_name = ?2, exe_path = ?3, launcher = ?4, status = ?5,
                 category = ?6, score = ?7, notes = ?8, pinned = ?9, hidden = ?10
             WHERE id = ?11",
            params![
                g.title.trim(),
                g.exe_name.trim().to_ascii_lowercase(),
                g.exe_path.trim(),
                g.launcher.as_str(),
                g.status.as_str(),
                g.category.trim(),
                g.score.map(i64::from),
                g.notes,
                i64::from(g.pinned),
                i64::from(g.hidden),
                g.id
            ],
        )?;
        Ok(())
    }

    pub fn delete_game(&self, id: i64) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM games WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn record_session(&self, game_id: i64, started_at: i64, ended_at: i64) -> Result<i64, StoreError> {
        let duration = (ended_at - started_at).max(0);
        self.conn.execute(
            "INSERT INTO sessions (game_id, started_at, ended_at, duration_secs)
             VALUES (?1, ?2, ?3, ?4)",
            params![game_id, started_at, ended_at, duration],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_sessions(&self, limit: usize) -> Result<Vec<Session>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT s.id, s.game_id, g.title, g.launcher, s.started_at, s.ended_at, s.duration_secs
             FROM sessions s
             JOIN games g ON g.id = s.game_id
             ORDER BY s.started_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |r| {
            let launcher_str: String = r.get(3)?;
            Ok(Session {
                id: r.get(0)?,
                game_id: r.get(1)?,
                game_title: r.get(2)?,
                launcher: Launcher::parse(&launcher_str),
                started_at: r.get(4)?,
                ended_at: r.get(5)?,
                duration_secs: r.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn delete_session(&self, id: i64) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM sessions WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_custom_rules(&self) -> Result<Vec<CustomRule>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, exe_name, title, launcher, category FROM custom_rules ORDER BY title ASC")?;
        let rows = stmt.query_map([], |r| {
            let l: String = r.get(3)?;
            Ok(CustomRule {
                id: r.get(0)?,
                exe_name: r.get(1)?,
                title: r.get(2)?,
                launcher: Launcher::parse(&l),
                category: r.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn save_custom_rule(
        &self,
        exe_name: &str,
        title: &str,
        launcher: Launcher,
        category: &str,
    ) -> Result<(), StoreError> {
        let exe_lower = exe_name.trim().to_ascii_lowercase();
        self.conn.execute(
            "INSERT INTO custom_rules (exe_name, title, launcher, category)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(exe_name) DO UPDATE SET
                title = excluded.title,
                launcher = excluded.launcher,
                category = excluded.category",
            params![exe_lower, title.trim(), launcher.as_str(), category.trim()],
        )?;
        Ok(())
    }

    pub fn delete_custom_rule(&self, id: i64) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM custom_rules WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn export_json(&self, path: &Path, now: i64) -> Result<(), StoreError> {
        let bundle = ExportBundle {
            version: 1,
            exported_at: now,
            games: self.list_games()?,
            sessions: self.list_sessions(100_000)?,
            custom_rules: self.list_custom_rules()?,
        };
        let content = serde_json::to_string_pretty(&bundle)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    pub fn import_json(&self, path: &Path) -> Result<(usize, usize), StoreError> {
        let content = std::fs::read_to_string(path)?;
        let bundle: ExportBundle = serde_json::from_str(&content)?;
        let mut added_games = 0usize;
        let mut added_sessions = 0usize;
        let mut id_map = std::collections::HashMap::new();

        for g in &bundle.games {
            let new_id =
                self.upsert_game(&g.exe_name, &g.exe_path, &g.title, g.launcher, &g.category, g.created_at)?;
            let mut updated = g.clone();
            updated.id = new_id;
            self.update_game(&updated)?;
            id_map.insert(g.id, new_id);
            added_games += 1;
        }
        for s in &bundle.sessions {
            if let Some(&new_game_id) = id_map.get(&s.game_id) {
                let exists: bool = self.conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM sessions WHERE game_id = ?1 AND started_at = ?2 AND ended_at = ?3)",
                    params![new_game_id, s.started_at, s.ended_at],
                    |r| r.get(0),
                )?;
                if !exists {
                    self.record_session(new_game_id, s.started_at, s.ended_at)?;
                    added_sessions += 1;
                }
            }
        }
        for r in &bundle.custom_rules {
            self.save_custom_rule(&r.exe_name, &r.title, r.launcher, &r.category)?;
        }
        Ok((added_games, added_sessions))
    }

    pub fn export_sessions_csv(&self, path: &Path) -> Result<(), StoreError> {
        let sessions = self.list_sessions(100_000)?;
        let mut out = String::from("id,game_id,game_title,launcher,started_at,ended_at,duration_secs\n");
        for s in sessions {
            let escaped = s.game_title.replace('"', "\"\"");
            out.push_str(&format!(
                "{},{},\"{}\",{},{},{},{}\n",
                s.id,
                s.game_id,
                escaped,
                s.launcher.label(),
                s.started_at,
                s.ended_at,
                s.duration_secs
            ));
        }
        std::fs::write(path, out)?;
        Ok(())
    }

    pub fn export_games_csv(&self, path: &Path) -> Result<(), StoreError> {
        let games = self.list_games()?;
        let mut out =
            String::from("id,title,exe_name,launcher,status,category,score,total_secs,session_count\n");
        for g in games {
            let escaped_title = g.title.replace('"', "\"\"");
            let escaped_cat = g.category.replace('"', "\"\"");
            let score = g.score.map(|v| v.to_string()).unwrap_or_default();
            out.push_str(&format!(
                "{},\"{}\",\"{}\",{},{},\"{}\",{},{},{}\n",
                g.id,
                escaped_title,
                g.exe_name,
                g.launcher.label(),
                g.status.label(),
                escaped_cat,
                score,
                g.total_secs,
                g.session_count
            ));
        }
        std::fs::write(path, out)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_games_sessions_and_settings() {
        let store = Store::open_memory().expect("open memory store");
        let now = 1_760_000_000_i64;

        let gid = store
            .upsert_game(
                "hades.exe",
                r"D:\Steam\steamapps\common\Hades\hades.exe",
                "Hades",
                Launcher::Steam,
                "Roguelike",
                now,
            )
            .expect("insert game");

        store.record_session(gid, now - 3600, now).expect("insert session");
        let games = store.list_games().expect("list games");
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].total_secs, 3600);
        assert_eq!(games[0].session_count, 1);

        let mut g = games[0].clone();
        g.score = Some(10);
        g.pinned = true;
        g.status = GameStatus::Completed;
        store.update_game(&g).expect("update game");

        let games2 = store.list_games().expect("list games again");
        assert_eq!(games2[0].score, Some(10));
        assert!(games2[0].pinned);
        assert_eq!(games2[0].status, GameStatus::Completed);

        let s = Settings { poll_interval_secs: 10, ..Settings::default() };
        store.save_settings(&s).expect("save settings");
        assert_eq!(store.settings().expect("read settings").poll_interval_secs, 10);
    }

    #[test]
    fn exports_and_imports_json_bundle() {
        let dir = tempfile::tempdir().expect("tempdir");
        let json_path = dir.path().join("backup.json");
        let csv_path = dir.path().join("sessions.csv");

        let src = Store::open_memory().expect("src");
        let gid = src.upsert_game("balatro.exe", "", "Balatro", Launcher::Steam, "Card", 1000).expect("g");
        src.record_session(gid, 1000, 4600).expect("s");
        src.save_custom_rule("foo.exe", "Foo", Launcher::Gog, "Indie").expect("r");
        src.export_json(&json_path, 5000).expect("export json");
        src.export_sessions_csv(&csv_path).expect("export csv");

        let dst = Store::open_memory().expect("dst");
        let (games, sessions) = dst.import_json(&json_path).expect("import json");
        assert_eq!(games, 1);
        assert_eq!(sessions, 1);
        assert_eq!(dst.list_custom_rules().expect("rules").len(), 1);

        let csv = std::fs::read_to_string(&csv_path).expect("read csv");
        assert!(csv.contains("Balatro"));
    }
}

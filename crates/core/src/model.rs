//! Core domain types for games and play sessions.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub enum GameStatus {
    #[default]
    Playing,
    Completed,
    Paused,
    Backlog,
    Dropped,
}

impl GameStatus {
    pub const ALL: [Self; 5] = [Self::Playing, Self::Completed, Self::Paused, Self::Backlog, Self::Dropped];

    pub fn label(self) -> &'static str {
        match self {
            Self::Playing => "Playing",
            Self::Completed => "Completed",
            Self::Paused => "Paused",
            Self::Backlog => "Backlog",
            Self::Dropped => "Dropped",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Playing => "playing",
            Self::Completed => "completed",
            Self::Paused => "paused",
            Self::Backlog => "backlog",
            Self::Dropped => "dropped",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "completed" => Self::Completed,
            "paused" => Self::Paused,
            "backlog" => Self::Backlog,
            "dropped" => Self::Dropped,
            _ => Self::Playing,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub enum Launcher {
    Steam,
    Epic,
    Gog,
    Xbox,
    BattleNet,
    Riot,
    Ubisoft,
    Ea,
    Itch,
    #[default]
    Standalone,
}

impl Launcher {
    pub const ALL: [Self; 10] = [
        Self::Steam,
        Self::Epic,
        Self::Gog,
        Self::Xbox,
        Self::BattleNet,
        Self::Riot,
        Self::Ubisoft,
        Self::Ea,
        Self::Itch,
        Self::Standalone,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Steam => "Steam",
            Self::Epic => "Epic",
            Self::Gog => "GOG",
            Self::Xbox => "Xbox",
            Self::BattleNet => "Battle.net",
            Self::Riot => "Riot",
            Self::Ubisoft => "Ubisoft",
            Self::Ea => "EA",
            Self::Itch => "itch.io",
            Self::Standalone => "Standalone",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Steam => "steam",
            Self::Epic => "epic",
            Self::Gog => "gog",
            Self::Xbox => "xbox",
            Self::BattleNet => "battlenet",
            Self::Riot => "riot",
            Self::Ubisoft => "ubisoft",
            Self::Ea => "ea",
            Self::Itch => "itch",
            Self::Standalone => "standalone",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "steam" => Self::Steam,
            "epic" => Self::Epic,
            "gog" => Self::Gog,
            "xbox" => Self::Xbox,
            "battlenet" => Self::BattleNet,
            "riot" => Self::Riot,
            "ubisoft" => Self::Ubisoft,
            "ea" => Self::Ea,
            "itch" => Self::Itch,
            _ => Self::Standalone,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub id: i64,
    pub title: String,
    /// Lowercase executable filename (e.g. `eldenring.exe`).
    pub exe_name: String,
    /// Optional full executable path used for disambiguation.
    pub exe_path: String,
    pub launcher: Launcher,
    pub status: GameStatus,
    pub category: String,
    pub score: Option<u8>,
    pub notes: String,
    pub pinned: bool,
    pub hidden: bool,
    pub total_secs: i64,
    pub session_count: i64,
    pub first_played_at: Option<i64>,
    pub last_played_at: Option<i64>,
    pub created_at: i64,
}

impl Game {
    /// Average session duration in seconds, if any sessions exist.
    pub fn avg_session_secs(&self) -> i64 {
        if self.session_count <= 0 { 0 } else { self.total_secs / self.session_count }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub id: i64,
    pub game_id: i64,
    pub game_title: String,
    pub launcher: Launcher,
    pub started_at: i64,
    pub ended_at: i64,
    pub duration_secs: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomRule {
    pub id: i64,
    pub exe_name: String,
    pub title: String,
    pub launcher: Launcher,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportBundle {
    pub version: u32,
    pub exported_at: i64,
    pub games: Vec<Game>,
    pub sessions: Vec<Session>,
    pub custom_rules: Vec<CustomRule>,
}

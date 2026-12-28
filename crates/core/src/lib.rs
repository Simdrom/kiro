//! Domain model, game detection rules, statistics, filtering and SQLite store for Kiro.

pub mod detect;
pub mod filter;
pub mod model;
pub mod settings;
pub mod stats;
pub mod store;

pub use detect::DetectedGame;
pub use filter::{GameFilter, Period, SessionFilter, SortBy};
pub use model::{CustomRule, ExportBundle, Game, GameStatus, Launcher, Session};
pub use settings::{AppIcon, Corners, Density, Settings, Theme, Tint};
pub use stats::{DailyPoint, Overview, SessionBuckets, Share};
pub use store::{Store, StoreError};

//! User settings for Kiro.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
    Black,
}

impl Theme {
    pub const ALL: [Self; 4] = [Self::System, Self::Light, Self::Dark, Self::Black];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::Black => "Black",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Tint {
    System,
    #[default]
    Blue,
    Amber,
    Green,
    Teal,
    Indigo,
    Purple,
    Pink,
    Red,
}

impl Tint {
    pub const ALL: [Self; 9] = [
        Self::System,
        Self::Blue,
        Self::Amber,
        Self::Green,
        Self::Teal,
        Self::Indigo,
        Self::Purple,
        Self::Pink,
        Self::Red,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Blue => "Blue",
            Self::Amber => "Amber",
            Self::Green => "Green",
            Self::Teal => "Teal",
            Self::Indigo => "Indigo",
            Self::Purple => "Purple",
            Self::Pink => "Pink",
            Self::Red => "Red",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Density {
    Compact,
    #[default]
    Normal,
    Spacious,
}

impl Density {
    pub const ALL: [Self; 3] = [Self::Compact, Self::Normal, Self::Spacious];

    pub fn scale(self) -> f32 {
        match self {
            Self::Compact => 0.82,
            Self::Normal => 1.0,
            Self::Spacious => 1.2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Normal => "Normal",
            Self::Spacious => "Spacious",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Corners {
    #[default]
    Rounded,
    Square,
}

impl Corners {
    pub const ALL: [Self; 2] = [Self::Rounded, Self::Square];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rounded => "Rounded",
            Self::Square => "Square",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppIcon {
    #[default]
    Ink,
    Night,
    Leaf,
    Candy,
    Mono,
}

impl AppIcon {
    pub const ALL: [Self; 5] = [Self::Ink, Self::Night, Self::Leaf, Self::Candy, Self::Mono];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ink => "Ink",
            Self::Night => "Night",
            Self::Leaf => "Leaf",
            Self::Candy => "Candy",
            Self::Mono => "Mono",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub tint: Tint,
    pub density: Density,
    pub corners: Corners,
    pub icon: AppIcon,
    pub language: String,
    pub high_contrast: bool,
    pub animations: bool,
    pub clock_24h: bool,
    pub poll_interval_secs: u64,
    pub min_session_secs: i64,
    pub close_to_tray: bool,
    pub start_hidden: bool,
    pub tracking_paused: bool,
    pub auto_detect_launchers: bool,
    pub ignored_exes: Vec<String>,
    pub check_updates: bool,
    pub skipped_version: String,
    pub last_update_check: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            tint: Tint::Blue,
            density: Density::Normal,
            corners: Corners::Rounded,
            icon: AppIcon::Ink,
            language: String::new(),
            high_contrast: false,
            animations: true,
            clock_24h: true,
            poll_interval_secs: 5,
            min_session_secs: 30,
            close_to_tray: true,
            start_hidden: false,
            tracking_paused: false,
            auto_detect_launchers: true,
            ignored_exes: Vec::new(),
            check_updates: true,
            skipped_version: String::new(),
            last_update_check: 0,
        }
    }
}

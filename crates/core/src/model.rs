use chrono::{DateTime, Local};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Allies,
    Enemies,
}

impl Side {
    pub fn label(self) -> &'static str {
        match self {
            Side::Allies => "Allies",
            Side::Enemies => "Enemies",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Tank,
    Damage,
    Support,
}

impl Role {
    pub fn label(self) -> &'static str {
        match self {
            Role::Tank => "Tank",
            Role::Damage => "Damage",
            Role::Support => "Support",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankRange {
    pub low: String,
    pub high: String,
}

/// `None` means the cell could not be read; it renders as `?`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerRow {
    pub name: Option<String>,
    pub role: Option<Role>,
    pub hero: Option<String>,
    /// The highlighted row: the player who took the screenshot.
    pub is_self: bool,
    pub eliminations: Option<u32>,
    pub assists: Option<u32>,
    pub deaths: Option<u32>,
    pub damage: Option<u32>,
    pub healing: Option<u32>,
    pub mitigation: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub side: Side,
    pub players: Vec<PlayerRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scoreboard {
    pub captured_at: DateTime<Local>,
    pub source: PathBuf,
    pub teams: [Team; 2],
    pub rank_range: Option<RankRange>,
    /// Self player's hero panel `(label, value)` pairs; empty when there is no panel.
    pub hero_stats: Vec<(String, String)>,
}

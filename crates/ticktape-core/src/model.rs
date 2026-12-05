use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProjectId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryId(pub i64);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub client: Option<String>,
    /// Hourly rate in cents of the configured currency unit.
    pub hourly_rate_cents: Option<i64>,
    pub color_tag: String,
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewProject {
    pub name: String,
    pub client: Option<String>,
    pub hourly_rate_cents: Option<i64>,
    pub color_tag: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryOrigin {
    Timer,
    Manual,
    Imported,
}

impl EntryOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Timer => "timer",
            Self::Manual => "manual",
            Self::Imported => "imported",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "timer" => Some(Self::Timer),
            "manual" => Some(Self::Manual),
            "imported" => Some(Self::Imported),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: EntryId,
    pub project_id: ProjectId,
    pub note: String,
    pub start_utc: DateTime<Utc>,
    pub end_utc: Option<DateTime<Utc>>,
    pub origin: EntryOrigin,
    /// Idle seconds discarded from this entry by an idle-resolution action.
    pub idle_discarded_secs: i64,
    /// True when this entry represents an idle period split out by the user.
    pub idle_marked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewEntry {
    pub project_id: ProjectId,
    pub note: String,
    pub start_utc: DateTime<Utc>,
    pub end_utc: Option<DateTime<Utc>>,
    pub origin: EntryOrigin,
    pub idle_discarded_secs: i64,
    pub idle_marked: bool,
}

impl Entry {
    pub fn is_open(&self) -> bool {
        self.end_utc.is_none()
    }

    /// Raw duration in seconds. Open entries use `now` as the end.
    pub fn duration_secs(&self, now: DateTime<Utc>) -> i64 {
        let end = self.end_utc.unwrap_or(now);
        (end - self.start_utc).num_seconds().max(0)
    }

    /// Effective duration in seconds. Idle discard is represented by trimming the
    /// entry end (and recording idle_discarded_secs for transparency), so duration
    /// already reflects the discarded idle time.
    pub fn effective_secs(&self, now: DateTime<Utc>) -> i64 {
        self.duration_secs(now)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeekStart {
    Sunday,
    Monday,
}

impl WeekStart {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sunday => "sunday",
            Self::Monday => "monday",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "sunday" => Some(Self::Sunday),
            "monday" => Some(Self::Monday),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundingMode {
    None,
    Up,
    Nearest,
}

impl RoundingMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Up => "up",
            Self::Nearest => "nearest",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "none" => Some(Self::None),
            "up" => Some(Self::Up),
            "nearest" => Some(Self::Nearest),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundingRule {
    pub minutes: u32, // 0,1,5,6,15
    pub mode: RoundingMode,
}

impl RoundingRule {
    pub const NONE: Self = Self {
        minutes: 0,
        mode: RoundingMode::None,
    };

    pub fn is_none(&self) -> bool {
        self.minutes == 0 || self.mode == RoundingMode::None
    }

    /// Rounds seconds for reporting/export only. Never mutates stored data.
    pub fn round_secs(&self, secs: i64) -> i64 {
        if self.is_none() || secs <= 0 {
            return secs.max(0);
        }
        let block = i64::from(self.minutes) * 60;
        if block <= 0 {
            return secs;
        }
        match self.mode {
            RoundingMode::None => secs,
            RoundingMode::Up => ((secs + block - 1) / block) * block,
            RoundingMode::Nearest => ((secs + block / 2) / block) * block,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub language: String,
    pub theme: String,
    pub timezone: String,
    pub week_start: WeekStart,
    pub idle_limit_minutes: u32,
    pub rounding: RoundingRule,
    pub font_scale_percent: u32,
    pub git_repo_path: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            theme: "dark".to_string(),
            timezone: "UTC".to_string(),
            week_start: WeekStart::Monday,
            idle_limit_minutes: 5,
            rounding: RoundingRule::NONE,
            font_scale_percent: 100,
            git_repo_path: None,
        }
    }
}

use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::model::{Entry, Project, RoundingRule, WeekStart};
use crate::time::{previous_week_range, seconds_in_local_day, week_range};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectTotal {
    pub project_id: i64,
    pub project_name: String,
    pub client: Option<String>,
    pub color_tag: String,
    pub seconds: i64,
    pub rounded_seconds: i64,
    pub billable_cents: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayTotal {
    pub date: NaiveDate,
    pub seconds: i64,
    pub rounded_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayReport {
    pub date: NaiveDate,
    pub timezone: String,
    pub total_seconds: i64,
    pub total_rounded_seconds: i64,
    pub billable_cents: Option<i64>,
    pub by_project: Vec<ProjectTotal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeekReport {
    pub week_start: NaiveDate,
    pub week_end: NaiveDate,
    pub timezone: String,
    pub total_seconds: i64,
    pub total_rounded_seconds: i64,
    pub billable_cents: Option<i64>,
    pub by_day: Vec<DayTotal>,
    pub by_project: Vec<ProjectTotal>,
    pub previous_total_seconds: i64,
    pub previous_total_rounded_seconds: i64,
}

pub fn day_report(
    date: NaiveDate,
    tz: Tz,
    projects: &[Project],
    entries: &[Entry],
    rounding: RoundingRule,
    now: DateTime<Utc>,
) -> Result<DayReport> {
    let mut by_project: Vec<ProjectTotal> = Vec::new();
    let mut total_seconds = 0i64;
    let mut total_rounded = 0i64;
    let mut total_billable: Option<i64> = None;

    for project in projects {
        let mut secs = 0i64;
        for entry in entries.iter().filter(|e| e.project_id == project.id) {
            let end = entry.end_utc.unwrap_or(now);
            let day_secs = seconds_in_local_day(entry.start_utc, end, date, tz)?;
            // idle_discarded_secs is informational; discard actions trim end_utc.
            secs += day_secs;
        }
        if secs == 0 {
            continue;
        }
        let rounded = rounding.round_secs(secs);
        let billable = project
            .hourly_rate_cents
            .map(|rate| billable_cents(rate, rounded));
        if let Some(b) = billable {
            total_billable = Some(total_billable.unwrap_or(0) + b);
        }
        total_seconds += secs;
        total_rounded += rounded;
        by_project.push(ProjectTotal {
            project_id: project.id.0,
            project_name: project.name.clone(),
            client: project.client.clone(),
            color_tag: project.color_tag.clone(),
            seconds: secs,
            rounded_seconds: rounded,
            billable_cents: billable,
        });
    }

    by_project.sort_by(|a, b| {
        b.seconds
            .cmp(&a.seconds)
            .then(a.project_name.cmp(&b.project_name))
    });
    Ok(DayReport {
        date,
        timezone: tz.name().to_string(),
        total_seconds,
        total_rounded_seconds: total_rounded,
        billable_cents: total_billable,
        by_project,
    })
}

pub fn billable_cents(hourly_rate_cents: i64, seconds: i64) -> i64 {
    // round half up to nearest cent
    let numer = hourly_rate_cents as i128 * seconds as i128;
    let denom = 3600i128;
    ((numer + denom / 2) / denom) as i64
}

pub fn week_report(
    any_day_in_week: NaiveDate,
    week_start: WeekStart,
    tz: Tz,
    projects: &[Project],
    entries: &[Entry],
    rounding: RoundingRule,
    now: DateTime<Utc>,
) -> Result<WeekReport> {
    let (start, end) = week_range(any_day_in_week, week_start);
    let (prev_start, prev_end) = previous_week_range(any_day_in_week, week_start);

    let mut by_day = Vec::new();
    let mut total_seconds = 0i64;
    let mut total_rounded = 0i64;

    let mut cursor = start;
    while cursor <= end {
        let day = day_report(cursor, tz, projects, entries, rounding, now)?;
        total_seconds += day.total_seconds;
        total_rounded += day.total_rounded_seconds;
        by_day.push(DayTotal {
            date: cursor,
            seconds: day.total_seconds,
            rounded_seconds: day.total_rounded_seconds,
        });
        cursor = cursor.succ_opt().unwrap_or(cursor);
        if cursor == start {
            break;
        }
    }

    // project totals across whole week
    let mut by_project: Vec<ProjectTotal> = Vec::new();
    let mut total_billable: Option<i64> = None;
    for project in projects {
        let mut secs = 0i64;
        let mut day_cursor = start;
        while day_cursor <= end {
            for entry in entries.iter().filter(|e| e.project_id == project.id) {
                let end_utc = entry.end_utc.unwrap_or(now);
                let day_secs = seconds_in_local_day(entry.start_utc, end_utc, day_cursor, tz)?;
                secs += day_secs;
            }
            day_cursor = day_cursor.succ_opt().unwrap_or(day_cursor);
            if day_cursor == start {
                break;
            }
        }
        if secs == 0 {
            continue;
        }
        let rounded = rounding.round_secs(secs);
        let billable = project
            .hourly_rate_cents
            .map(|rate| billable_cents(rate, rounded));
        if let Some(b) = billable {
            total_billable = Some(total_billable.unwrap_or(0) + b);
        }
        by_project.push(ProjectTotal {
            project_id: project.id.0,
            project_name: project.name.clone(),
            client: project.client.clone(),
            color_tag: project.color_tag.clone(),
            seconds: secs,
            rounded_seconds: rounded,
            billable_cents: billable,
        });
    }
    by_project.sort_by(|a, b| {
        b.seconds
            .cmp(&a.seconds)
            .then(a.project_name.cmp(&b.project_name))
    });

    // previous week totals
    let mut prev_seconds = 0i64;
    let mut prev_rounded = 0i64;
    let mut day_cursor = prev_start;
    while day_cursor <= prev_end {
        let day = day_report(day_cursor, tz, projects, entries, rounding, now)?;
        prev_seconds += day.total_seconds;
        prev_rounded += day.total_rounded_seconds;
        day_cursor = day_cursor.succ_opt().unwrap_or(day_cursor);
        if day_cursor == prev_start {
            break;
        }
    }

    Ok(WeekReport {
        week_start: start,
        week_end: end,
        timezone: tz.name().to_string(),
        total_seconds,
        total_rounded_seconds: total_rounded,
        billable_cents: total_billable,
        by_day,
        by_project,
        previous_total_seconds: prev_seconds,
        previous_total_rounded_seconds: prev_rounded,
    })
}

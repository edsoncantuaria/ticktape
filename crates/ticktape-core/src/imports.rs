use std::collections::BTreeMap;
use std::path::Path;

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use chrono_tz::Tz;
use serde::Serialize;

use crate::db::Database;
use crate::error::{CoreError, Result};
use crate::model::{EntryOrigin, NewEntry, NewProject};
use crate::time::local_naive_to_utc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportSource {
    Toggl,
    Clockify,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportCandidate {
    pub source: ImportSource,
    pub project_name: String,
    pub client: Option<String>,
    pub note: String,
    pub start_utc: DateTime<Utc>,
    pub end_utc: Option<DateTime<Utc>>,
    pub duplicate: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportPreview {
    pub source: ImportSource,
    pub candidates: Vec<ImportCandidate>,
    pub new_projects: Vec<String>,
    pub duplicate_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportResult {
    pub imported_entries: usize,
    pub created_projects: usize,
    pub skipped_duplicates: usize,
}

pub fn preview_file(path: &Path, db: &Database, tz: Tz) -> Result<ImportPreview> {
    let text = std::fs::read_to_string(path)?;
    preview_csv(&text, db, tz)
}

pub fn preview_csv(text: &str, db: &Database, tz: Tz) -> Result<ImportPreview> {
    let text = text.trim_start_matches('\u{feff}');
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(true)
        .from_reader(text.as_bytes());
    let headers: Vec<String> = rdr
        .headers()
        .map_err(CoreError::from)?
        .iter()
        .map(|h| h.trim().to_lowercase())
        .collect();
    let source = detect_source(&headers)?;
    let existing = db.list_entries()?;
    let projects = db.list_projects(true)?;

    let mut candidates = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(CoreError::from)?;
        let row = row_map(&headers, &rec);
        if let Some(cand) = parse_row(source, &row, tz)? {
            let project = projects
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(&cand.project_name));
            let duplicate = if let Some(p) = project {
                existing.iter().any(|e| {
                    e.project_id == p.id
                        && e.start_utc == cand.start_utc
                        && e.end_utc == cand.end_utc
                        && e.note.trim() == cand.note.trim()
                })
            } else {
                existing.iter().any(|e| {
                    e.start_utc == cand.start_utc
                        && e.end_utc == cand.end_utc
                        && e.note.trim() == cand.note.trim()
                })
            };
            candidates.push(ImportCandidate { duplicate, ..cand });
        }
    }

    let mut new_projects: Vec<String> = Vec::new();
    for c in &candidates {
        if c.duplicate {
            continue;
        }
        let exists = projects
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(&c.project_name));
        if !exists
            && !new_projects
                .iter()
                .any(|n| n.eq_ignore_ascii_case(&c.project_name))
        {
            new_projects.push(c.project_name.clone());
        }
    }
    let duplicate_count = candidates.iter().filter(|c| c.duplicate).count();
    Ok(ImportPreview {
        source,
        candidates,
        new_projects,
        duplicate_count,
    })
}

pub fn apply_preview(db: &Database, preview: &ImportPreview) -> Result<ImportResult> {
    let mut created_projects = 0usize;
    let mut imported_entries = 0usize;
    let mut skipped_duplicates = 0usize;

    // map name (lowercased) -> project id
    let mut project_ids: BTreeMap<String, i64> = BTreeMap::new();
    for p in db.list_projects(true)? {
        project_ids.insert(p.name.to_lowercase(), p.id.0);
    }

    for name in &preview.new_projects {
        let key = name.to_lowercase();
        if project_ids.contains_key(&key) {
            continue;
        }
        let project = db.create_project(&NewProject {
            name: name.clone(),
            client: None,
            hourly_rate_cents: None,
            color_tag: default_color_for_name(name),
        })?;
        project_ids.insert(key, project.id.0);
        created_projects += 1;
    }

    for cand in &preview.candidates {
        if cand.duplicate {
            skipped_duplicates += 1;
            continue;
        }
        let key = cand.project_name.to_lowercase();
        let project_id = if let Some(id) = project_ids.get(&key) {
            *id
        } else {
            let project = db.create_project(&NewProject {
                name: cand.project_name.clone(),
                client: cand.client.clone(),
                hourly_rate_cents: None,
                color_tag: default_color_for_name(&cand.project_name),
            })?;
            let id = project.id.0;
            project_ids.insert(key, id);
            created_projects += 1;
            id
        };

        // Recheck duplicate at apply time.
        let exists = db.list_entries()?.into_iter().any(|e| {
            e.project_id.0 == project_id
                && e.start_utc == cand.start_utc
                && e.end_utc == cand.end_utc
                && e.note.trim() == cand.note.trim()
        });
        if exists {
            skipped_duplicates += 1;
            continue;
        }

        db.insert_entry(&NewEntry {
            project_id: crate::model::ProjectId(project_id),
            note: cand.note.clone(),
            start_utc: cand.start_utc,
            end_utc: cand.end_utc,
            origin: EntryOrigin::Imported,
            idle_discarded_secs: 0,
            idle_marked: false,
        })?;
        imported_entries += 1;
    }

    Ok(ImportResult {
        imported_entries,
        created_projects,
        skipped_duplicates,
    })
}

fn detect_source(headers: &[String]) -> Result<ImportSource> {
    let has = |name: &str| headers.iter().any(|h| h == name);
    let has_any = |names: &[&str]| names.iter().any(|n| has(n));
    // Clockify detailed: "Start Date", "End Date", "Duration (h)" / "Duration (decimal)"
    let clockify =
        has_any(&["start date", "start time"]) && has_any(&["duration (h)", "duration (decimal)"]);
    // Toggl detailed: "Start date", "Start time", "End date", "End time", "Duration"
    let toggl = has_any(&["start date", "start time"]) && has("duration") && !has("duration (h)");
    if clockify {
        Ok(ImportSource::Clockify)
    } else if toggl {
        Ok(ImportSource::Toggl)
    } else if has("start date") && has("end date") {
        // ambiguous but try toggl-style
        Ok(ImportSource::Toggl)
    } else {
        Err(CoreError::Invalid(
            "unrecognized CSV format: expected Toggl or Clockify time entry export headers".into(),
        ))
    }
}

fn row_map<'a>(headers: &'a [String], rec: &'a csv::StringRecord) -> BTreeMap<&'a str, &'a str> {
    let mut map = BTreeMap::new();
    for (i, h) in headers.iter().enumerate() {
        if let Some(v) = rec.get(i) {
            map.insert(h.as_str(), v.trim());
        }
    }
    map
}

fn get<'a>(row: &'a BTreeMap<&'a str, &'a str>, names: &[&str]) -> Option<&'a str> {
    for n in names {
        if let Some(v) = row.get(*n)
            && !v.is_empty()
        {
            return Some(*v);
        }
    }
    None
}

fn parse_row(
    source: ImportSource,
    row: &BTreeMap<&str, &str>,
    tz: Tz,
) -> Result<Option<ImportCandidate>> {
    let project_name = get(row, &["project", "project name"]).unwrap_or("").trim();
    if project_name.is_empty() {
        return Ok(None);
    }
    let client = get(row, &["client", "client name"])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let note = get(row, &["description", "task", "note", "notes"])
        .unwrap_or("")
        .trim()
        .to_string();

    let (start_utc, end_utc) = match source {
        ImportSource::Toggl => parse_toggl_times(row, tz)?,
        ImportSource::Clockify => parse_clockify_times(row, tz)?,
    };

    Ok(Some(ImportCandidate {
        source,
        project_name: project_name.to_string(),
        client,
        note,
        start_utc,
        end_utc,
        duplicate: false,
    }))
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    // Try common formats
    for fmt in ["%Y-%m-%d", "%d/%m/%Y", "%m/%d/%Y", "%Y/%m/%d", "%d-%m-%Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(s.trim(), fmt) {
            return Some(d);
        }
    }
    None
}

fn parse_time(s: &str) -> Option<NaiveTime> {
    for fmt in ["%H:%M:%S", "%H:%M", "%I:%M:%S %p", "%I:%M %p"] {
        if let Ok(t) = NaiveTime::parse_from_str(s.trim(), fmt) {
            return Some(t);
        }
    }
    None
}

fn parse_datetime_flexible(date: &str, time: &str, tz: Tz) -> Result<Option<DateTime<Utc>>> {
    let date = date.trim();
    let time = time.trim();
    if date.is_empty() || time.is_empty() {
        return Ok(None);
    }
    let d = parse_date(date).ok_or_else(|| CoreError::Invalid(format!("invalid date: {date}")))?;
    let t = parse_time(time).ok_or_else(|| CoreError::Invalid(format!("invalid time: {time}")))?;
    let local = NaiveDateTime::new(d, t);
    Ok(Some(local_naive_to_utc(local, tz)?))
}

fn parse_toggl_times(
    row: &BTreeMap<&str, &str>,
    tz: Tz,
) -> Result<(DateTime<Utc>, Option<DateTime<Utc>>)> {
    let sd = get(row, &["start date"]).unwrap_or("");
    let st = get(row, &["start time"]).unwrap_or("");
    let ed = get(row, &["end date"]).unwrap_or("");
    let et = get(row, &["end time"]).unwrap_or("");
    let start = parse_datetime_flexible(sd, st, tz)?
        .ok_or_else(|| CoreError::Invalid("Toggl row missing start date/time".into()))?;
    let end = parse_datetime_flexible(ed, et, tz)?;
    Ok((start, end))
}

fn parse_clockify_times(
    row: &BTreeMap<&str, &str>,
    tz: Tz,
) -> Result<(DateTime<Utc>, Option<DateTime<Utc>>)> {
    let sd = get(row, &["start date"]).unwrap_or("");
    let st = get(row, &["start time"]).unwrap_or("");
    let ed = get(row, &["end date"]).unwrap_or("");
    let et = get(row, &["end time"]).unwrap_or("");
    let start = parse_datetime_flexible(sd, st, tz)?
        .ok_or_else(|| CoreError::Invalid("Clockify row missing start date/time".into()))?;
    let end = parse_datetime_flexible(ed, et, tz)?;
    Ok((start, end))
}

fn default_color_for_name(name: &str) -> String {
    // Deterministic pleasant-ish tag from name.
    let palette = [
        "#4FB383", "#E0961F", "#E8452A", "#5B8DEF", "#B07CC6", "#4FB3B3", "#D4A24C",
    ];
    let mut h: u32 = 2166136261;
    for b in name.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    palette[(h as usize) % palette.len()].to_string()
}

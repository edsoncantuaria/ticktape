use chrono::{DateTime, SecondsFormat, Utc};
use chrono_tz::Tz;
use serde::Serialize;

use crate::error::Result;
use crate::model::{Entry, Project, RoundingRule};
use crate::report::billable_cents;
use crate::time::to_local;

#[derive(Debug, Clone, Serialize)]
pub struct ExportRow {
    pub project: String,
    pub client: String,
    pub note: String,
    pub start_local: String,
    pub end_local: String,
    pub duration_seconds: i64,
    pub duration_rounded_seconds: i64,
    pub duration_hms: String,
    pub hourly_rate_cents: Option<i64>,
    pub billable_cents: Option<i64>,
    pub origin: String,
    pub idle_discarded_seconds: i64,
    pub idle_marked: bool,
}

pub fn build_rows(
    entries: &[Entry],
    projects: &[Project],
    tz: Tz,
    rounding: RoundingRule,
    now: DateTime<Utc>,
) -> Vec<ExportRow> {
    let mut rows = Vec::new();
    for entry in entries {
        let project = projects.iter().find(|p| p.id == entry.project_id);
        let project_name = project
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("project-{}", entry.project_id.0));
        let client = project.and_then(|p| p.client.clone()).unwrap_or_default();
        let rate = project.and_then(|p| p.hourly_rate_cents);
        let end = entry.end_utc.unwrap_or(now);
        let raw = (end - entry.start_utc).num_seconds().max(0) - entry.idle_discarded_secs.max(0);
        let raw = raw.max(0);
        let rounded = rounding.round_secs(raw);
        let billable = rate.map(|r| billable_cents(r, rounded));
        rows.push(ExportRow {
            project: project_name,
            client,
            note: entry.note.clone(),
            start_local: to_local(entry.start_utc, tz).to_rfc3339_opts(SecondsFormat::Secs, true),
            end_local: entry
                .end_utc
                .map(|e| to_local(e, tz).to_rfc3339_opts(SecondsFormat::Secs, true))
                .unwrap_or_default(),
            duration_seconds: raw,
            duration_rounded_seconds: rounded,
            duration_hms: crate::time::format_hms(raw),
            hourly_rate_cents: rate,
            billable_cents: billable,
            origin: entry.origin.as_str().to_string(),
            idle_discarded_seconds: entry.idle_discarded_secs,
            idle_marked: entry.idle_marked,
        });
    }
    rows
}

pub fn csv_delimiter_for_language(lang: &str) -> u8 {
    match lang {
        "pt-BR" | "pt" | "es" => b';',
        _ => b',',
    }
}

pub fn export_csv(rows: &[ExportRow], delimiter: u8) -> Result<Vec<u8>> {
    let mut out: Vec<u8> = Vec::new();
    // UTF-8 BOM
    out.extend_from_slice(b"\xEF\xBB\xBF");
    let mut wtr = csv::WriterBuilder::new()
        .delimiter(delimiter)
        .from_writer(out);
    wtr.write_record([
        "project",
        "client",
        "note",
        "start_local",
        "end_local",
        "duration_seconds",
        "duration_rounded_seconds",
        "duration_hms",
        "hourly_rate_cents",
        "billable_cents",
        "origin",
        "idle_discarded_seconds",
        "idle_marked",
    ])?;
    for r in rows {
        wtr.write_record([
            r.project.as_str(),
            r.client.as_str(),
            r.note.as_str(),
            r.start_local.as_str(),
            r.end_local.as_str(),
            &r.duration_seconds.to_string(),
            &r.duration_rounded_seconds.to_string(),
            r.duration_hms.as_str(),
            &r.hourly_rate_cents
                .map(|v| v.to_string())
                .unwrap_or_default(),
            &r.billable_cents.map(|v| v.to_string()).unwrap_or_default(),
            r.origin.as_str(),
            &r.idle_discarded_seconds.to_string(),
            if r.idle_marked { "true" } else { "false" },
        ])?;
    }
    let out = wtr
        .into_inner()
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(out)
}

pub fn export_json(rows: &[ExportRow]) -> Result<String> {
    Ok(serde_json::to_string_pretty(rows)?)
}

#[derive(Debug, Clone, Serialize)]
pub struct InvoiceLine {
    pub project: String,
    pub client: String,
    pub total_seconds: i64,
    pub total_rounded_seconds: i64,
    pub total_hours: f64,
    pub hourly_rate_cents: Option<i64>,
    pub billable_cents: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InvoicePayload {
    pub schema: String,
    pub schema_version: u32,
    pub timezone: String,
    pub generated_at_utc: String,
    pub rounding_minutes: u32,
    pub rounding_mode: String,
    pub lines: Vec<InvoiceLine>,
    pub total_seconds: i64,
    pub total_rounded_seconds: i64,
    pub total_billable_cents: Option<i64>,
}

pub fn export_invoice_payload(
    rows: &[ExportRow],
    tz_name: &str,
    rounding: RoundingRule,
    now: DateTime<Utc>,
) -> InvoicePayload {
    use std::collections::BTreeMap;
    let mut map: BTreeMap<(String, String, Option<i64>), InvoiceLine> = BTreeMap::new();
    for r in rows {
        let key = (r.project.clone(), r.client.clone(), r.hourly_rate_cents);
        let line = map.entry(key.clone()).or_insert_with(|| InvoiceLine {
            project: key.0.clone(),
            client: key.1.clone(),
            total_seconds: 0,
            total_rounded_seconds: 0,
            total_hours: 0.0,
            hourly_rate_cents: key.2,
            billable_cents: None,
        });
        line.total_seconds += r.duration_seconds;
        line.total_rounded_seconds += r.duration_rounded_seconds;
    }
    let mut lines: Vec<InvoiceLine> = map.into_values().collect();
    let mut total_seconds = 0i64;
    let mut total_rounded = 0i64;
    let mut total_billable: Option<i64> = None;
    for line in &mut lines {
        line.total_hours = (line.total_rounded_seconds as f64) / 3600.0;
        line.billable_cents = line
            .hourly_rate_cents
            .map(|rate| billable_cents(rate, line.total_rounded_seconds));
        total_seconds += line.total_seconds;
        total_rounded += line.total_rounded_seconds;
        if let Some(b) = line.billable_cents {
            total_billable = Some(total_billable.unwrap_or(0) + b);
        }
    }
    InvoicePayload {
        schema: "ticktape.invoice".to_string(),
        schema_version: 1,
        timezone: tz_name.to_string(),
        generated_at_utc: now.to_rfc3339_opts(SecondsFormat::Secs, true),
        rounding_minutes: rounding.minutes,
        rounding_mode: rounding.mode.as_str().to_string(),
        lines,
        total_seconds,
        total_rounded_seconds: total_rounded,
        total_billable_cents: total_billable,
    }
}

fn ics_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
        .replace('\r', "")
}

fn ics_dt(dt: DateTime<Utc>) -> String {
    dt.format("%Y%m%dT%H%M%SZ").to_string()
}

pub fn export_ics(entries: &[Entry], projects: &[Project], now: DateTime<Utc>) -> String {
    let mut out = String::new();
    out.push_str("BEGIN:VCALENDAR\r\n");
    out.push_str("VERSION:2.0\r\n");
    out.push_str("PRODID:-//Ticktape//EN\r\n");
    out.push_str("CALSCALE:GREGORIAN\r\n");
    out.push_str("METHOD:PUBLISH\r\n");
    for entry in entries {
        let project = projects.iter().find(|p| p.id == entry.project_id);
        let project_name = project.map(|p| p.name.as_str()).unwrap_or("Project");
        let summary = if entry.note.trim().is_empty() {
            project_name.to_string()
        } else {
            format!("{} - {}", project_name, entry.note.trim())
        };
        let end = entry.end_utc.unwrap_or(now);
        out.push_str("BEGIN:VEVENT\r\n");
        out.push_str(&format!("UID:ticktape-{}@local\r\n", entry.id.0));
        out.push_str(&format!("DTSTAMP:{}\r\n", ics_dt(now)));
        out.push_str(&format!("DTSTART:{}\r\n", ics_dt(entry.start_utc)));
        out.push_str(&format!("DTEND:{}\r\n", ics_dt(end)));
        out.push_str(&format!("SUMMARY:{}\r\n", ics_escape(&summary)));
        if let Some(client) = project.and_then(|p| p.client.as_ref())
            && !client.trim().is_empty()
        {
            out.push_str(&format!(
                "DESCRIPTION:{}\r\n",
                ics_escape(&format!("Client: {}", client.trim()))
            ));
        }
        out.push_str("END:VEVENT\r\n");
    }
    out.push_str("END:VCALENDAR\r\n");
    out
}

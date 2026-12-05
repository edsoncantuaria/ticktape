use std::path::Path;
use std::time::Duration as StdDuration;

use chrono::{DateTime, Utc};
use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::error::{CoreError, Result};
use crate::model::{
    Entry, EntryId, EntryOrigin, NewEntry, NewProject, Project, ProjectId, RoundingMode, Settings,
    WeekStart,
};

mod entries;
mod idle;
mod projects;
mod settings;

const SCHEMA_VERSION: i32 = 1;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let mut db = Self { conn };
        db.configure()?;
        db.migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let mut db = Self { conn };
        db.configure()?;
        db.migrate()?;
        Ok(db)
    }

    fn configure(&mut self) -> Result<()> {
        self.conn.busy_timeout(StdDuration::from_secs(5))?;
        self.conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA foreign_keys=ON;
             PRAGMA temp_store=MEMORY;",
        )?;
        Ok(())
    }

    fn migrate(&mut self) -> Result<()> {
        let version: i32 = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(CoreError::Invalid(format!(
                "database schema version {version} is newer than supported {SCHEMA_VERSION}"
            )));
        }
        if version < 1 {
            self.conn.execute_batch(
                "BEGIN;
                 CREATE TABLE IF NOT EXISTS projects (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    client TEXT,
                    hourly_rate_cents INTEGER,
                    color_tag TEXT NOT NULL,
                    archived INTEGER NOT NULL DEFAULT 0,
                    created_at_utc TEXT NOT NULL
                 );
                 CREATE TABLE IF NOT EXISTS entries (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    project_id INTEGER NOT NULL REFERENCES projects(id),
                    note TEXT NOT NULL DEFAULT '',
                    start_utc TEXT NOT NULL,
                    end_utc TEXT,
                    origin TEXT NOT NULL,
                    idle_discarded_secs INTEGER NOT NULL DEFAULT 0,
                    idle_marked INTEGER NOT NULL DEFAULT 0,
                    created_at_utc TEXT NOT NULL
                 );
                 CREATE INDEX IF NOT EXISTS idx_entries_start ON entries(start_utc);
                 CREATE INDEX IF NOT EXISTS idx_entries_end ON entries(end_utc);
                 CREATE INDEX IF NOT EXISTS idx_entries_project ON entries(project_id);
                 CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                 );
                 PRAGMA user_version = 1;
                 COMMIT;",
            )?;
        }
        Ok(())
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }
}

pub(super) fn row_to_project(row: &Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: ProjectId(row.get(0)?),
        name: row.get(1)?,
        client: row.get(2)?,
        hourly_rate_cents: row.get(3)?,
        color_tag: row.get(4)?,
        archived: row.get::<_, i32>(5)? != 0,
    })
}

pub(super) fn parse_dt(s: String) -> rusqlite::Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(&s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(e)))
}

pub(super) fn row_to_entry(row: &Row<'_>) -> rusqlite::Result<Entry> {
    let start_s: String = row.get(3)?;
    let end_s: Option<String> = row.get(4)?;
    let origin_s: String = row.get(5)?;
    let origin = EntryOrigin::parse(&origin_s).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            5,
            Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("bad origin: {origin_s}"),
            )),
        )
    })?;
    Ok(Entry {
        id: EntryId(row.get(0)?),
        project_id: ProjectId(row.get(1)?),
        note: row.get(2)?,
        start_utc: parse_dt(start_s)?,
        end_utc: match end_s {
            Some(s) => Some(parse_dt(s)?),
            None => None,
        },
        origin,
        idle_discarded_secs: row.get(6)?,
        idle_marked: row.get::<_, i32>(7)? != 0,
    })
}

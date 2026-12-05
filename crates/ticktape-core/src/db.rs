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

    // --- projects ---

    pub fn create_project(&self, new: &NewProject) -> Result<Project> {
        let name = new.name.trim();
        if name.is_empty() {
            return Err(CoreError::Invalid("project name cannot be empty".into()));
        }
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO projects (name, client, hourly_rate_cents, color_tag, archived, created_at_utc)
             VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            params![
                name,
                new.client.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                new.hourly_rate_cents,
                new.color_tag.trim(),
                now
            ],
        )?;
        let id = self.conn.last_insert_rowid();
        self.get_project(ProjectId(id))?
            .ok_or_else(|| CoreError::NotFound("project after insert".into()))
    }

    pub fn update_project(&self, project: &Project) -> Result<()> {
        let name = project.name.trim();
        if name.is_empty() {
            return Err(CoreError::Invalid("project name cannot be empty".into()));
        }
        let changed = self.conn.execute(
            "UPDATE projects SET name=?1, client=?2, hourly_rate_cents=?3, color_tag=?4, archived=?5 WHERE id=?6",
            params![
                name,
                project.client.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                project.hourly_rate_cents,
                project.color_tag.trim(),
                project.archived as i32,
                project.id.0,
            ],
        )?;
        if changed == 0 {
            return Err(CoreError::NotFound(format!("project {}", project.id.0)));
        }
        Ok(())
    }

    pub fn get_project(&self, id: ProjectId) -> Result<Option<Project>> {
        self.conn
            .query_row(
                "SELECT id, name, client, hourly_rate_cents, color_tag, archived FROM projects WHERE id=?1",
                params![id.0],
                row_to_project,
            )
            .optional()
            .map_err(CoreError::from)
    }

    pub fn list_projects(&self, include_archived: bool) -> Result<Vec<Project>> {
        let sql = if include_archived {
            "SELECT id, name, client, hourly_rate_cents, color_tag, archived FROM projects ORDER BY archived ASC, name COLLATE NOCASE ASC"
        } else {
            "SELECT id, name, client, hourly_rate_cents, color_tag, archived FROM projects WHERE archived=0 ORDER BY name COLLATE NOCASE ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], row_to_project)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn archive_project(&self, id: ProjectId, archived: bool) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE projects SET archived=?1 WHERE id=?2",
            params![archived as i32, id.0],
        )?;
        if changed == 0 {
            return Err(CoreError::NotFound(format!("project {}", id.0)));
        }
        Ok(())
    }

    pub fn delete_project(&self, id: ProjectId) -> Result<()> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM entries WHERE project_id=?1",
            params![id.0],
            |r| r.get(0),
        )?;
        if count > 0 {
            return Err(CoreError::Conflict(
                "cannot delete a project that has time entries; archive it instead".into(),
            ));
        }
        let changed = self
            .conn
            .execute("DELETE FROM projects WHERE id=?1", params![id.0])?;
        if changed == 0 {
            return Err(CoreError::NotFound(format!("project {}", id.0)));
        }
        Ok(())
    }

    // --- entries ---

    pub fn get_entry(&self, id: EntryId) -> Result<Option<Entry>> {
        self.conn
            .query_row(
                "SELECT id, project_id, note, start_utc, end_utc, origin, idle_discarded_secs, idle_marked
                 FROM entries WHERE id=?1",
                params![id.0],
                row_to_entry,
            )
            .optional()
            .map_err(CoreError::from)
    }

    pub fn list_entries(&self) -> Result<Vec<Entry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, note, start_utc, end_utc, origin, idle_discarded_secs, idle_marked
             FROM entries ORDER BY start_utc ASC, id ASC",
        )?;
        let mut out = Vec::new();
        for r in stmt.query_map([], row_to_entry)? {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn list_entries_in_range(
        &self,
        start_utc: DateTime<Utc>,
        end_utc: DateTime<Utc>,
    ) -> Result<Vec<Entry>> {
        // entries that overlap [start_utc, end_utc)
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, note, start_utc, end_utc, origin, idle_discarded_secs, idle_marked
             FROM entries
             WHERE start_utc < ?2 AND COALESCE(end_utc, '9999-12-31T23:59:59Z') > ?1
             ORDER BY start_utc ASC, id ASC",
        )?;
        let mut out = Vec::new();
        for r in stmt.query_map(
            params![start_utc.to_rfc3339(), end_utc.to_rfc3339()],
            row_to_entry,
        )? {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn list_entries_for_project(&self, project_id: ProjectId) -> Result<Vec<Entry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, note, start_utc, end_utc, origin, idle_discarded_secs, idle_marked
             FROM entries WHERE project_id=?1 ORDER BY start_utc DESC, id DESC",
        )?;
        let mut out = Vec::new();
        for r in stmt.query_map(params![project_id.0], row_to_entry)? {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn open_entry(&self) -> Result<Option<Entry>> {
        self.conn
            .query_row(
                "SELECT id, project_id, note, start_utc, end_utc, origin, idle_discarded_secs, idle_marked
                 FROM entries WHERE end_utc IS NULL ORDER BY start_utc DESC LIMIT 1",
                [],
                row_to_entry,
            )
            .optional()
            .map_err(CoreError::from)
    }

    pub fn recent_notes(&self, limit: usize) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT note FROM entries WHERE note != '' GROUP BY note ORDER BY MAX(start_utc) DESC LIMIT ?1",
        )?;
        let mut out = Vec::new();
        for r in stmt.query_map(params![limit as i64], |row| row.get::<_, String>(0))? {
            out.push(r?);
        }
        Ok(out)
    }

    fn ensure_project_exists(&self, project_id: ProjectId) -> Result<()> {
        let exists: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM projects WHERE id=?1",
            params![project_id.0],
            |r| r.get(0),
        )?;
        if exists == 0 {
            return Err(CoreError::NotFound(format!("project {}", project_id.0)));
        }
        Ok(())
    }

    fn ensure_no_overlap(
        &self,
        start_utc: DateTime<Utc>,
        end_utc: Option<DateTime<Utc>>,
        exclude: Option<EntryId>,
    ) -> Result<()> {
        // overlap of [start, end) with [s2, e2) where null end means open/infinity
        let end_text = end_utc
            .map(|d| d.to_rfc3339())
            .unwrap_or_else(|| "9999-12-31T23:59:59Z".to_string());
        let start_text = start_utc.to_rfc3339();
        let exclude_id = exclude.map(|e| e.0).unwrap_or(-1);
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM entries
             WHERE id != ?3
               AND start_utc < ?2
               AND COALESCE(end_utc, '9999-12-31T23:59:59Z') > ?1",
            params![start_text, end_text, exclude_id],
            |r| r.get(0),
        )?;
        if count > 0 {
            return Err(CoreError::Conflict(
                "time entry overlaps an existing entry; adjust start/end to avoid overlap".into(),
            ));
        }
        Ok(())
    }

    pub fn insert_entry(&self, new: &NewEntry) -> Result<Entry> {
        self.ensure_project_exists(new.project_id)?;
        if let Some(end) = new.end_utc
            && end < new.start_utc
        {
            return Err(CoreError::Invalid(
                "entry end cannot be before start".into(),
            ));
        }
        if new.end_utc.is_none()
            && let Some(open) = self.open_entry()?
        {
            return Err(CoreError::Conflict(format!(
                "another entry is already running (entry {})",
                open.id.0
            )));
        }
        self.ensure_no_overlap(new.start_utc, new.end_utc, None)?;
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO entries (project_id, note, start_utc, end_utc, origin, idle_discarded_secs, idle_marked, created_at_utc)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                new.project_id.0,
                new.note.trim(),
                new.start_utc.to_rfc3339(),
                new.end_utc.map(|d| d.to_rfc3339()),
                new.origin.as_str(),
                new.idle_discarded_secs.max(0),
                new.idle_marked as i32,
                now,
            ],
        )?;
        let id = self.conn.last_insert_rowid();
        self.get_entry(EntryId(id))?
            .ok_or_else(|| CoreError::NotFound("entry after insert".into()))
    }

    pub fn update_entry(&self, entry: &Entry) -> Result<()> {
        self.ensure_project_exists(entry.project_id)?;
        if let Some(end) = entry.end_utc
            && end < entry.start_utc
        {
            return Err(CoreError::Invalid(
                "entry end cannot be before start".into(),
            ));
        }
        if entry.end_utc.is_none() {
            let current_open = self.open_entry()?;
            if let Some(open) = current_open
                && open.id != entry.id
            {
                return Err(CoreError::Conflict(
                    "another entry is already running".into(),
                ));
            }
        }
        self.ensure_no_overlap(entry.start_utc, entry.end_utc, Some(entry.id))?;
        let changed = self.conn.execute(
            "UPDATE entries SET project_id=?1, note=?2, start_utc=?3, end_utc=?4, origin=?5, idle_discarded_secs=?6, idle_marked=?7
             WHERE id=?8",
            params![
                entry.project_id.0,
                entry.note.trim(),
                entry.start_utc.to_rfc3339(),
                entry.end_utc.map(|d| d.to_rfc3339()),
                entry.origin.as_str(),
                entry.idle_discarded_secs.max(0),
                entry.idle_marked as i32,
                entry.id.0,
            ],
        )?;
        if changed == 0 {
            return Err(CoreError::NotFound(format!("entry {}", entry.id.0)));
        }
        Ok(())
    }

    pub fn delete_entry(&self, id: EntryId) -> Result<()> {
        let changed = self
            .conn
            .execute("DELETE FROM entries WHERE id=?1", params![id.0])?;
        if changed == 0 {
            return Err(CoreError::NotFound(format!("entry {}", id.0)));
        }
        Ok(())
    }

    pub fn stop_open_entry(&self, end_utc: DateTime<Utc>) -> Result<Entry> {
        let open = self
            .open_entry()?
            .ok_or_else(|| CoreError::Conflict("no entry is currently running".into()))?;
        if end_utc < open.start_utc {
            return Err(CoreError::Invalid(
                "stop time cannot be before the entry start".into(),
            ));
        }
        // Check overlap against others (excluding this entry) with the new end.
        self.ensure_no_overlap(open.start_utc, Some(end_utc), Some(open.id))?;
        self.conn.execute(
            "UPDATE entries SET end_utc=?1 WHERE id=?2",
            params![end_utc.to_rfc3339(), open.id.0],
        )?;
        self.get_entry(open.id)?
            .ok_or_else(|| CoreError::NotFound("entry after stop".into()))
    }

    pub fn stop_entry_at(&self, id: EntryId, end_utc: DateTime<Utc>) -> Result<Entry> {
        let entry = self
            .get_entry(id)?
            .ok_or_else(|| CoreError::NotFound(format!("entry {}", id.0)))?;
        if end_utc < entry.start_utc {
            return Err(CoreError::Invalid(
                "stop time cannot be before the entry start".into(),
            ));
        }
        self.ensure_no_overlap(entry.start_utc, Some(end_utc), Some(id))?;
        self.conn.execute(
            "UPDATE entries SET end_utc=?1 WHERE id=?2",
            params![end_utc.to_rfc3339(), id.0],
        )?;
        self.get_entry(id)?
            .ok_or_else(|| CoreError::NotFound("entry after stop".into()))
    }

    pub fn discard_idle(
        &self,
        id: EntryId,
        idle_start_utc: DateTime<Utc>,
        now_utc: DateTime<Utc>,
    ) -> Result<Entry> {
        let entry = self
            .get_entry(id)?
            .ok_or_else(|| CoreError::NotFound(format!("entry {}", id.0)))?;
        if idle_start_utc < entry.start_utc {
            return Err(CoreError::Invalid(
                "idle start cannot be before entry start".into(),
            ));
        }
        if now_utc < idle_start_utc {
            return Err(CoreError::Invalid("now cannot be before idle start".into()));
        }
        let discarded = (now_utc - idle_start_utc).num_seconds().max(0);
        // End the entry at idle start; record discarded idle seconds.
        self.ensure_no_overlap(entry.start_utc, Some(idle_start_utc), Some(id))?;
        self.conn.execute(
            "UPDATE entries SET end_utc=?1, idle_discarded_secs = idle_discarded_secs + ?2 WHERE id=?3",
            params![idle_start_utc.to_rfc3339(), discarded, id.0],
        )?;
        self.get_entry(id)?
            .ok_or_else(|| CoreError::NotFound("entry after discard".into()))
    }

    pub fn split_idle(
        &self,
        id: EntryId,
        idle_start_utc: DateTime<Utc>,
        now_utc: DateTime<Utc>,
    ) -> Result<(Entry, Entry, Entry)> {
        let entry = self
            .get_entry(id)?
            .ok_or_else(|| CoreError::NotFound(format!("entry {}", id.0)))?;
        if entry.end_utc.is_some() {
            return Err(CoreError::Invalid(
                "idle split is only supported for a running entry".into(),
            ));
        }
        if idle_start_utc < entry.start_utc {
            return Err(CoreError::Invalid(
                "idle start cannot be before entry start".into(),
            ));
        }
        if now_utc < idle_start_utc {
            return Err(CoreError::Invalid("now cannot be before idle start".into()));
        }
        // End work entry at idle start.
        self.ensure_no_overlap(entry.start_utc, Some(idle_start_utc), Some(id))?;
        self.conn.execute(
            "UPDATE entries SET end_utc=?1 WHERE id=?2",
            params![idle_start_utc.to_rfc3339(), id.0],
        )?;
        // Create idle-marked entry.
        let idle_entry = self.insert_entry(&NewEntry {
            project_id: entry.project_id,
            note: if entry.note.trim().is_empty() {
                "idle".to_string()
            } else {
                entry.note.clone()
            },
            start_utc: idle_start_utc,
            end_utc: Some(now_utc),
            origin: EntryOrigin::Timer,
            idle_discarded_secs: 0,
            idle_marked: true,
        })?;
        // Create new running entry continuing the work.
        let resumed = self.insert_entry(&NewEntry {
            project_id: entry.project_id,
            note: entry.note.clone(),
            start_utc: now_utc,
            end_utc: None,
            origin: EntryOrigin::Timer,
            idle_discarded_secs: 0,
            idle_marked: false,
        })?;
        let work = self
            .get_entry(id)?
            .ok_or_else(|| CoreError::NotFound("work entry".into()))?;
        Ok((work, idle_entry, resumed))
    }

    // --- settings ---

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM settings WHERE key=?1",
                params![key],
                |r| r.get(0),
            )
            .optional()
            .map_err(CoreError::from)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES(?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn load_settings(&self) -> Result<Settings> {
        let mut s = Settings::default();
        if let Some(v) = self.get_setting("language")? {
            s.language = v;
        }
        if let Some(v) = self.get_setting("theme")? {
            s.theme = v;
        }
        if let Some(v) = self.get_setting("timezone")? {
            s.timezone = v;
        }
        if let Some(v) = self.get_setting("week_start")?
            && let Some(ws) = WeekStart::parse(&v)
        {
            s.week_start = ws;
        }
        if let Some(v) = self.get_setting("idle_limit_minutes")?
            && let Ok(n) = v.parse::<u32>()
        {
            s.idle_limit_minutes = n;
        }
        if let Some(v) = self.get_setting("rounding_minutes")?
            && let Ok(n) = v.parse::<u32>()
        {
            s.rounding.minutes = n;
        }
        if let Some(v) = self.get_setting("rounding_mode")?
            && let Some(m) = RoundingMode::parse(&v)
        {
            s.rounding.mode = m;
        }
        if let Some(v) = self.get_setting("font_scale_percent")?
            && let Ok(n) = v.parse::<u32>()
        {
            s.font_scale_percent = n;
        }
        if let Some(v) = self.get_setting("git_repo_path")?
            && !v.is_empty()
        {
            s.git_repo_path = Some(v);
        }
        Ok(s)
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        self.set_setting("language", &s.language)?;
        self.set_setting("theme", &s.theme)?;
        self.set_setting("timezone", &s.timezone)?;
        self.set_setting("week_start", s.week_start.as_str())?;
        self.set_setting("idle_limit_minutes", &s.idle_limit_minutes.to_string())?;
        self.set_setting("rounding_minutes", &s.rounding.minutes.to_string())?;
        self.set_setting("rounding_mode", s.rounding.mode.as_str())?;
        self.set_setting("font_scale_percent", &s.font_scale_percent.to_string())?;
        self.set_setting("git_repo_path", s.git_repo_path.as_deref().unwrap_or(""))?;
        Ok(())
    }
}

fn row_to_project(row: &Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: ProjectId(row.get(0)?),
        name: row.get(1)?,
        client: row.get(2)?,
        hourly_rate_cents: row.get(3)?,
        color_tag: row.get(4)?,
        archived: row.get::<_, i32>(5)? != 0,
    })
}

fn parse_dt(s: String) -> rusqlite::Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(&s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(e)))
}

fn row_to_entry(row: &Row<'_>) -> rusqlite::Result<Entry> {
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

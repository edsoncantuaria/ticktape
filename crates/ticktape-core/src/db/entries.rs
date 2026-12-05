use super::*;

impl Database {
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

    pub(super) fn ensure_no_overlap(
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
}

use super::*;

impl Database {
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
}

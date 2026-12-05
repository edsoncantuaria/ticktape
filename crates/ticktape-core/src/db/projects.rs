use super::*;

impl Database {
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
}

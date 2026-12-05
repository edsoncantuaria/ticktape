use super::*;

impl App {
    pub(crate) fn do_project_save(&mut self) {
        let Some(edit) = self.project_edit.clone() else {
            return;
        };
        if edit.name.trim().is_empty() {
            self.show_error(self.tr(Key::NameRequired));
            return;
        }
        let rate = if edit.rate.trim().is_empty() {
            None
        } else {
            match edit.rate.trim().parse::<i64>() {
                Ok(v) => Some(v),
                Err(_) => {
                    self.show_error(self.tr(Key::InvalidRate));
                    return;
                }
            }
        };
        let result = if let Some(id) = edit.id {
            let mut p = self.projects.iter().find(|p| p.id.0 == id).cloned();
            if let Some(ref mut p) = p {
                p.name = edit.name.trim().to_string();
                p.client = if edit.client.trim().is_empty() {
                    None
                } else {
                    Some(edit.client.trim().to_string())
                };
                p.hourly_rate_cents = rate;
                p.color_tag = edit.color.trim().to_string();
                self.db.update_project(p)
            } else {
                Err(ticktape_core::CoreError::NotFound("project".into()))
            }
        } else {
            self.db
                .create_project(&NewProject {
                    name: edit.name.trim().to_string(),
                    client: if edit.client.trim().is_empty() {
                        None
                    } else {
                        Some(edit.client.trim().to_string())
                    },
                    hourly_rate_cents: rate,
                    color_tag: edit.color.trim().to_string(),
                })
                .map(|_| ())
        };
        match result {
            Ok(_) => {
                self.project_edit = None;
                self.show_status(self.tr(Key::ProjectSaved).to_string());
                self.refresh();
            }
            Err(e) => self.show_error(e),
        }
    }

    pub(crate) fn do_confirm(&mut self) {
        let Some(confirm) = self.confirm.clone() else {
            return;
        };
        match confirm.action {
            ConfirmAction::ArchiveProject(id) => {
                if let Err(e) = self
                    .db
                    .archive_project(ticktape_core::model::ProjectId(id), true)
                {
                    self.show_error(e);
                } else {
                    self.show_status(self.tr(Key::ProjectArchived).to_string());
                }
            }
            ConfirmAction::DeleteEntry(id) => {
                if let Err(e) = self.db.delete_entry(ticktape_core::model::EntryId(id)) {
                    self.show_error(e);
                } else {
                    self.show_status(self.tr(Key::EntryDeleted).to_string());
                    self.entry_edit = None;
                }
            }
        }
        self.confirm = None;
        self.refresh();
    }

    pub(crate) fn do_entry_edit(&mut self, id: i64) {
        let Some(entry) = self.all_entries.iter().find(|e| e.id.0 == id).cloned() else {
            return;
        };
        let tz = self.tz();
        let start = entry
            .start_utc
            .with_timezone(&tz)
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();
        let end = entry
            .end_utc
            .map(|e| e.with_timezone(&tz).format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_default();
        self.entry_edit = Some(EntryEditState {
            id,
            project_id: entry.project_id.0,
            note: entry.note,
            start,
            end,
            error: None,
        });
    }

    pub(crate) fn parse_local_dt(&self, s: &str) -> Result<DateTime<Utc>, String> {
        let tz = self.tz();
        let s = s.trim();
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S") {
            return local_naive_to_utc(dt, tz).map_err(|e| e.to_string());
        }
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M") {
            return local_naive_to_utc(dt, tz).map_err(|e| e.to_string());
        }
        Err(self.tr(Key::InvalidDateTime).to_string())
    }

    pub(crate) fn set_entry_edit_error(&mut self, msg: String) {
        if let Some(s) = &mut self.entry_edit {
            s.error = Some(msg);
        } else {
            self.show_error(msg);
        }
    }

    pub(crate) fn do_entry_save(&mut self) {
        let Some(edit) = self.entry_edit.clone() else {
            return;
        };
        let Some(mut entry) = self.all_entries.iter().find(|e| e.id.0 == edit.id).cloned() else {
            return;
        };
        let start = match self.parse_local_dt(&edit.start) {
            Ok(v) => v,
            Err(e) => {
                self.set_entry_edit_error(e);
                return;
            }
        };
        let end = if edit.end.trim().is_empty() {
            None
        } else {
            match self.parse_local_dt(&edit.end) {
                Ok(v) => Some(v),
                Err(e) => {
                    self.set_entry_edit_error(e);
                    return;
                }
            }
        };
        if let Some(end_utc) = end
            && end_utc < start
        {
            self.set_entry_edit_error(self.tr(Key::EndBeforeStart).to_string());
            return;
        }
        entry.project_id = ticktape_core::model::ProjectId(edit.project_id);
        entry.note = edit.note;
        entry.start_utc = start;
        entry.end_utc = end;
        match self.db.update_entry(&entry) {
            Ok(_) => {
                self.entry_edit = None;
                self.show_status(self.tr(Key::EntrySaved).to_string());
                self.refresh();
            }
            Err(e) => self.set_entry_edit_error(e.to_string()),
        }
    }
}

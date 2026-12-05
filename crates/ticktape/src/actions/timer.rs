use super::*;

impl App {
    pub(crate) fn check_idle(&mut self) {
        if self.idle_notice.is_some() {
            return;
        }
        if self.recovery_open.is_some() {
            return;
        }
        let Some(open) = self.open_entry() else {
            return;
        };
        if self.idle_unavailable {
            return;
        }
        match self.idle_source.idle_for() {
            Ok(idle) => {
                let limit = Duration::from_secs(u64::from(self.settings.idle_limit_minutes) * 60);
                if limit.as_secs() > 0 && idle >= limit {
                    self.idle_notice = Some(idle.as_secs() as i64);
                    // keep the open entry reference in mind; we use open_entry() later
                    let _ = open;
                }
            }
            Err(_) => {
                self.idle_unavailable = true;
            }
        }
    }

    pub(crate) fn do_punch_in(&mut self) {
        let Some(project_id) = self.selected_project else {
            self.show_error(self.tr(Key::NoProjectSelected));
            return;
        };
        if self.open_entry().is_some() {
            self.show_error(self.tr(Key::AlreadyRunning));
            return;
        }
        let entry = NewEntry {
            project_id: ticktape_core::model::ProjectId(project_id),
            note: self.note_input.trim().to_string(),
            start_utc: self.now,
            end_utc: None,
            origin: EntryOrigin::Timer,
            idle_discarded_secs: 0,
            idle_marked: false,
        };
        match self.db.insert_entry(&entry) {
            Ok(_) => {
                self.note_input.clear();
                self.status.clear();
                self.refresh();
            }
            Err(e) => self.show_error(e),
        }
    }

    pub(crate) fn do_punch_stop(&mut self) {
        match self.db.stop_open_entry(self.now) {
            Ok(_) => {
                self.refresh();
            }
            Err(e) => self.show_error(e),
        }
    }

    pub(crate) fn do_idle_discard(&mut self) {
        let Some(open) = self.open_entry() else {
            self.idle_notice = None;
            return;
        };
        let idle_secs = self.idle_notice.unwrap_or(0);
        let idle_start = self.now - chrono::Duration::seconds(idle_secs);
        match self.db.discard_idle(open.id, idle_start, self.now) {
            Ok(_) => {
                self.idle_notice = None;
                self.refresh();
            }
            Err(e) => self.show_error(e),
        }
    }

    pub(crate) fn do_idle_split(&mut self) {
        let Some(open) = self.open_entry() else {
            self.idle_notice = None;
            return;
        };
        let idle_secs = self.idle_notice.unwrap_or(0);
        let idle_start = self.now - chrono::Duration::seconds(idle_secs);
        match self.db.split_idle(open.id, idle_start, self.now) {
            Ok(_) => {
                self.idle_notice = None;
                self.refresh();
            }
            Err(e) => self.show_error(e),
        }
    }

    pub(crate) fn do_recovery_stop_at(&mut self) {
        let Some(open) = self.recovery_open.clone() else {
            return;
        };
        let tz = self.tz();
        let today = self.now.with_timezone(&tz).date_naive();
        let t = ticktape_core::time::parse_hhmm(&self.recovery_stop_at);
        let Some(time) = t else {
            self.show_error(self.tr(Key::EndBeforeStart));
            return;
        };
        let local = NaiveDateTime::new(today, time);
        match local_naive_to_utc(local, tz) {
            Ok(end_utc) => {
                if let Err(e) = self.db.stop_entry_at(open.id, end_utc) {
                    self.show_error(e);
                } else {
                    self.recovery_open = None;
                    self.refresh();
                }
            }
            Err(e) => self.show_error(e),
        }
    }
}

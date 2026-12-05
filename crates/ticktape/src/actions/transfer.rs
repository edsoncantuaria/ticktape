use super::*;

impl App {
    pub(crate) fn do_import_preview(&mut self) {
        let path = PathBuf::from(self.import_path.trim());
        let tz = self.tz();
        match imports::preview_file(&path, &self.db, tz) {
            Ok(p) => {
                self.import_preview = Some(p);
                self.status.clear();
            }
            Err(e) => self.show_error(e),
        }
    }

    pub(crate) fn do_import_apply(&mut self) {
        let Some(preview) = self.import_preview.clone() else {
            return;
        };
        match imports::apply_preview(&self.db, &preview) {
            Ok(r) => {
                self.show_status(format!(
                    "{}: {}  {}: {}",
                    self.tr(Key::Imported),
                    r.imported_entries,
                    self.tr(Key::Skipped),
                    r.skipped_duplicates
                ));
                self.import_preview = None;
                self.refresh();
            }
            Err(e) => self.show_error(e),
        }
    }

    pub(crate) fn do_export(&mut self) {
        let tz = self.tz();
        let now = self.now;
        let from = if self.export_from.trim().is_empty() {
            chrono::DateTime::<Utc>::from_timestamp(0, 0).unwrap()
        } else {
            match self.parse_local_dt(&(self.export_from.trim().to_string() + " 00:00:00")) {
                Ok(v) => v,
                Err(e) => {
                    self.show_error(e);
                    return;
                }
            }
        };
        let to = if self.export_to.trim().is_empty() {
            now
        } else {
            match self.parse_local_dt(&(self.export_to.trim().to_string() + " 23:59:59")) {
                Ok(v) => v,
                Err(e) => {
                    self.show_error(e);
                    return;
                }
            }
        };
        let entries = match self.db.list_entries_in_range(from, to) {
            Ok(v) => v,
            Err(e) => {
                self.show_error(e);
                return;
            }
        };
        let projects = match self.db.list_projects(true) {
            Ok(v) => v,
            Err(e) => {
                self.show_error(e);
                return;
            }
        };
        let rows = build_rows(&entries, &projects, tz, self.settings.rounding, now);
        let bytes: Vec<u8> = match self.export_format.as_str() {
            "json" => match export_json(&rows) {
                Ok(s) => s.into_bytes(),
                Err(e) => {
                    self.show_error(e);
                    return;
                }
            },
            "ics" => export_ics(&entries, &projects, now).into_bytes(),
            "invoice-json" => {
                let payload = export_invoice_payload(&rows, tz.name(), self.settings.rounding, now);
                match serde_json::to_string_pretty(&payload) {
                    Ok(s) => s.into_bytes(),
                    Err(e) => {
                        self.show_error(e.to_string());
                        return;
                    }
                }
            }
            _ => match export_csv(&rows, csv_delimiter_for_language(&self.settings.language)) {
                Ok(b) => b,
                Err(e) => {
                    self.show_error(e);
                    return;
                }
            },
        };
        let path = PathBuf::from(self.export_path.trim());
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(&path, bytes) {
            Ok(_) => self.show_status(format!("{}: {}", self.tr(Key::ExportDone), path.display())),
            Err(e) => self.show_error(e),
        }
    }
}

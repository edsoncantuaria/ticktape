mod config;
mod theme;

use std::path::PathBuf;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use chrono_tz::Tz;
use iced::widget::{Space, button, container, row, rule, scrollable, text, text_input};
use iced::{Alignment, Element, Fill, Length, Subscription, Task, Theme};
use ticktape_core::db::Database;
use ticktape_core::exports::{
    build_rows, csv_delimiter_for_language, export_csv, export_ics, export_invoice_payload,
    export_json,
};
use ticktape_core::i18n::{self, Key, Lang};
use ticktape_core::idle::{IdleSource, detect_idle_source};
use ticktape_core::imports;
use ticktape_core::model::{
    Entry, EntryOrigin, NewEntry, NewProject, Project, RoundingMode, RoundingRule, Settings,
    WeekStart,
};
use ticktape_core::report::{day_report, week_report};
use ticktape_core::time::{format_hms, local_naive_to_utc, parse_tz};

use config::{FONT_BODY, FONT_MONO, FONT_SANS};

pub fn main() -> iced::Result {
    let mut app = iced::application(App::new, App::update, App::view)
        .title(|app: &App| app.title())
        .theme(|app: &App| app.theme())
        .subscription(|app: &App| app.subscription())
        .window_size((config::WINDOW_WIDTH, config::WINDOW_HEIGHT))
        .default_font(FONT_BODY);
    for font in config::embedded_fonts() {
        app = app.font(font);
    }
    app.run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Today,
    Week,
    Projects,
    ImportExport,
    Settings,
    About,
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    Navigate(Screen),
    // timer
    NoteInput(String),
    SelectProject(i64),
    PunchIn,
    PunchStop,
    // idle
    IdleDismissKeep,
    IdleDiscard,
    IdleSplit,
    // recovery
    RecoveryKeep,
    RecoveryStopNow,
    RecoveryStopAt(String),
    RecoveryStopAtSubmit,
    // projects
    ProjectNew,
    ProjectEdit(i64),
    ProjectSave,
    ProjectCancel,
    ProjectName(String),
    ProjectClient(String),
    ProjectRate(String),
    ProjectColor(String),
    ProjectArchiveToggle(i64),
    // entry edit
    EntryEdit(i64),
    EntrySave,
    EntryCancel,
    EntryNote(String),
    EntryStart(String),
    EntryEnd(String),
    EntryProject(i64),
    EntryDeleteConfirm(i64),
    // import/export
    ImportPath(String),
    ImportPreview,
    ImportApply,
    ExportPath(String),
    ExportFormatPick(String),
    ExportFrom(String),
    ExportTo(String),
    ExportRun,
    // settings
    SetLanguage(String),
    SetTheme(String),
    SetTimezone(String),
    SetWeekStart(String),
    SetIdleLimit(String),
    SetRoundingMinutes(String),
    SetRoundingMode(String),
    SetFontScale(String),
    SetGitPath(String),
    SaveSettings,
    // generic
    ConfirmCancel,
    ConfirmAccept,
    ErrorDismiss,
}

struct App {
    db: Database,
    settings: Settings,
    lang: Lang,
    screen: Screen,
    now: DateTime<Utc>,
    // timer
    note_input: String,
    selected_project: Option<i64>,
    // idle
    idle_source: Box<dyn IdleSource>,
    idle_notice: Option<i64>, // idle seconds detected
    idle_unavailable: bool,
    // recovery
    recovery_open: Option<Entry>,
    recovery_stop_at: String,
    // projects
    projects: Vec<Project>,
    entries_today: Vec<Entry>,
    all_entries: Vec<Entry>,
    project_edit: Option<ProjectEditState>,
    confirm: Option<ConfirmState>,
    // entry edit
    entry_edit: Option<EntryEditState>,
    // import/export
    import_path: String,
    import_preview: Option<imports::ImportPreview>,
    export_path: String,
    export_format: String,
    export_from: String,
    export_to: String,
    // status
    status: String,
    error: Option<String>,
    idle_limit_text: String,
}

#[derive(Debug, Clone)]
struct ProjectEditState {
    id: Option<i64>,
    name: String,
    client: String,
    rate: String,
    color: String,
}

#[derive(Debug, Clone)]
struct EntryEditState {
    id: i64,
    project_id: i64,
    note: String,
    start: String,
    end: String,
    error: Option<String>,
}

#[derive(Debug, Clone)]
enum ConfirmAction {
    ArchiveProject(i64),
    DeleteEntry(i64),
}

#[derive(Debug, Clone)]
struct ConfirmState {
    message: String,
    action: ConfirmAction,
}

impl App {
    fn new() -> (Self, Task<Message>) {
        let db_path = default_db_path();
        let db = Database::open(&db_path).expect("open database");
        let settings = db.load_settings().unwrap_or_default();
        let lang = Lang::parse(&settings.language).unwrap_or(Lang::En);
        let idle_source = detect_idle_source();
        let idle_unavailable = idle_source.name() == "none";
        let now = Utc::now();
        let projects = db.list_projects(true).unwrap_or_default();
        let all_entries = db.list_entries().unwrap_or_default();
        let recovery_open = db.open_entry().unwrap_or(None);
        let selected_project = projects.iter().find(|p| !p.archived).map(|p| p.id.0);
        let idle_limit_text = settings.idle_limit_minutes.to_string();
        let mut app = Self {
            db,
            settings,
            lang,
            screen: Screen::Today,
            now,
            note_input: String::new(),
            selected_project,
            idle_source,
            idle_notice: None,
            idle_unavailable,
            recovery_open,
            recovery_stop_at: String::new(),
            projects,
            entries_today: Vec::new(),
            all_entries,
            project_edit: None,
            confirm: None,
            entry_edit: None,
            import_path: String::new(),
            import_preview: None,
            export_path: default_export_path(),
            export_format: "csv".to_string(),
            export_from: String::new(),
            export_to: String::new(),
            status: String::new(),
            error: None,
            idle_limit_text,
        };
        app.refresh();
        (app, Task::none())
    }

    fn title(&self) -> String {
        "Ticktape".to_string()
    }

    fn theme(&self) -> Theme {
        theme::build_theme(theme::kind_from_str(&self.settings.theme))
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn tr(&self, key: Key) -> &'static str {
        i18n::t(self.lang, key)
    }

    fn tz(&self) -> Tz {
        parse_tz(&self.settings.timezone).unwrap_or(chrono_tz::UTC)
    }

    fn refresh(&mut self) {
        if let Ok(projects) = self.db.list_projects(true) {
            self.projects = projects;
        }
        if let Ok(entries) = self.db.list_entries() {
            self.all_entries = entries;
        }
        let tz = self.tz();
        let today = self.now.with_timezone(&tz).date_naive();
        self.entries_today = self.entries_for_day(today);
        if self.selected_project.is_none() {
            self.selected_project = self.projects.iter().find(|p| !p.archived).map(|p| p.id.0);
        }
    }

    fn entries_for_day(&self, date: NaiveDate) -> Vec<Entry> {
        let tz = self.tz();
        let mut out: Vec<Entry> = self
            .all_entries
            .iter()
            .filter(|&e| {
                let end = e.end_utc.unwrap_or(self.now);
                ticktape_core::time::seconds_in_local_day(e.start_utc, end, date, tz).unwrap_or(0)
                    > 0
            })
            .cloned()
            .collect();
        out.sort_by(|a, b| a.start_utc.cmp(&b.start_utc).then(a.id.0.cmp(&b.id.0)));
        out
    }

    fn open_entry(&self) -> Option<Entry> {
        self.all_entries
            .iter()
            .find(|e| e.end_utc.is_none())
            .cloned()
    }

    fn project_name(&self, id: i64) -> String {
        self.projects
            .iter()
            .find(|p| p.id.0 == id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("#{id}"))
    }

    fn today_total_secs(&self) -> i64 {
        let tz = self.tz();
        let today = self.now.with_timezone(&tz).date_naive();
        let projects = &self.projects;
        let entries = &self.all_entries;
        let rep = day_report(today, tz, projects, entries, RoundingRule::NONE, self.now);
        rep.map(|r| r.total_seconds).unwrap_or(0)
    }

    fn show_error(&mut self, e: impl std::fmt::Display) {
        self.error = Some(e.to_string());
    }

    fn show_status(&mut self, s: impl Into<String>) {
        self.status = s.into();
    }
}

impl App {
    fn check_idle(&mut self) {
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

    fn do_punch_in(&mut self) {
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

    fn do_punch_stop(&mut self) {
        match self.db.stop_open_entry(self.now) {
            Ok(_) => {
                self.refresh();
            }
            Err(e) => self.show_error(e),
        }
    }

    fn do_idle_discard(&mut self) {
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

    fn do_idle_split(&mut self) {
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

    fn do_recovery_stop_at(&mut self) {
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

    fn do_project_save(&mut self) {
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

    fn do_confirm(&mut self) {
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

    fn do_entry_edit(&mut self, id: i64) {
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

    fn parse_local_dt(&self, s: &str) -> Result<DateTime<Utc>, String> {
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

    fn set_entry_edit_error(&mut self, msg: String) {
        if let Some(s) = &mut self.entry_edit {
            s.error = Some(msg);
        } else {
            self.show_error(msg);
        }
    }

    fn do_entry_save(&mut self) {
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

    fn do_import_preview(&mut self) {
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

    fn do_import_apply(&mut self) {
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

    fn do_export(&mut self) {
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

fn default_db_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("ticktape").join("ticktape.db");
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(xdg).join("ticktape").join("ticktape.db");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/share/ticktape/ticktape.db");
    }
    PathBuf::from("ticktape.db")
}

fn default_export_path() -> String {
    "ticktape-export.csv".to_string()
}

mod view;

#[cfg(test)]
mod tests_ui;

mod update;

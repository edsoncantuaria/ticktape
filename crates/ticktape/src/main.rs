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

mod actions;
mod view;

#[cfg(test)]
mod tests_ui;

mod update;

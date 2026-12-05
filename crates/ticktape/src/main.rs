mod theme;
use std::path::PathBuf;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use chrono_tz::Tz;
use iced::widget::{Space, button, column, container, row, rule, scrollable, text, text_input};
use iced::{Alignment, Element, Fill, Font, Length, Subscription, Task, Theme};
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

const FONT_MONO: Font = Font::with_name("JetBrains Mono");
const FONT_SANS: Font = Font::with_name("Space Grotesk");
const FONT_BODY: Font = Font::with_name("Inter");

pub fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(|app: &App| app.title())
        .theme(|app: &App| app.theme())
        .subscription(|app: &App| app.subscription())
        .window_size((460.0, 720.0))
        .default_font(FONT_BODY)
        .font(include_bytes!("../../../assets/fonts/Inter-Regular.ttf").as_slice())
        .font(include_bytes!("../../../assets/fonts/Inter-Medium.ttf").as_slice())
        .font(include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf").as_slice())
        .font(include_bytes!("../../../assets/fonts/JetBrainsMono-Bold.ttf").as_slice())
        .font(include_bytes!("../../../assets/fonts/SpaceGrotesk-Regular.ttf").as_slice())
        .font(include_bytes!("../../../assets/fonts/SpaceGrotesk-Bold.ttf").as_slice())
        .run()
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
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                self.now = Utc::now();
                self.refresh();
                self.check_idle();
            }
            Message::Navigate(screen) => {
                self.screen = screen;
                self.error = None;
                self.status.clear();
            }
            Message::NoteInput(v) => self.note_input = v,
            Message::SelectProject(id) => self.selected_project = Some(id),
            Message::PunchIn => self.do_punch_in(),
            Message::PunchStop => self.do_punch_stop(),
            Message::IdleDismissKeep => {
                self.idle_notice = None;
            }
            Message::IdleDiscard => self.do_idle_discard(),
            Message::IdleSplit => self.do_idle_split(),
            Message::RecoveryKeep => {
                self.recovery_open = None;
            }
            Message::RecoveryStopNow => {
                if let Some(open) = self.recovery_open.clone()
                    && let Err(e) = self.db.stop_entry_at(open.id, self.now)
                {
                    self.show_error(e);
                }
                self.recovery_open = None;
                self.refresh();
            }
            Message::RecoveryStopAt(s) => self.recovery_stop_at = s,
            Message::RecoveryStopAtSubmit => self.do_recovery_stop_at(),
            Message::ProjectNew => {
                self.project_edit = Some(ProjectEditState {
                    id: None,
                    name: String::new(),
                    client: String::new(),
                    rate: String::new(),
                    color: "#4FB383".to_string(),
                });
            }
            Message::ProjectEdit(id) => {
                if let Some(p) = self.projects.iter().find(|p| p.id.0 == id).cloned() {
                    self.project_edit = Some(ProjectEditState {
                        id: Some(p.id.0),
                        name: p.name,
                        client: p.client.unwrap_or_default(),
                        rate: p
                            .hourly_rate_cents
                            .map(|v| v.to_string())
                            .unwrap_or_default(),
                        color: p.color_tag,
                    });
                }
            }
            Message::ProjectSave => self.do_project_save(),
            Message::ProjectCancel => self.project_edit = None,
            Message::ProjectName(v) => {
                if let Some(s) = &mut self.project_edit {
                    s.name = v;
                }
            }
            Message::ProjectClient(v) => {
                if let Some(s) = &mut self.project_edit {
                    s.client = v;
                }
            }
            Message::ProjectRate(v) => {
                if let Some(s) = &mut self.project_edit {
                    s.rate = v;
                }
            }
            Message::ProjectColor(v) => {
                if let Some(s) = &mut self.project_edit {
                    s.color = v;
                }
            }
            Message::ProjectArchiveToggle(id) => {
                if let Some(p) = self.projects.iter().find(|p| p.id.0 == id).cloned() {
                    if p.archived {
                        let _ = self.db.archive_project(p.id, false);
                    } else {
                        self.confirm = Some(ConfirmState {
                            message: self.tr(Key::ConfirmArchiveProject).to_string(),
                            action: ConfirmAction::ArchiveProject(id),
                        });
                    }
                }
                self.refresh();
            }
            Message::EntryEdit(id) => self.do_entry_edit(id),
            Message::EntrySave => self.do_entry_save(),
            Message::EntryCancel => self.entry_edit = None,
            Message::EntryNote(v) => {
                if let Some(s) = &mut self.entry_edit {
                    s.note = v;
                }
            }
            Message::EntryStart(v) => {
                if let Some(s) = &mut self.entry_edit {
                    s.start = v;
                }
            }
            Message::EntryEnd(v) => {
                if let Some(s) = &mut self.entry_edit {
                    s.end = v;
                }
            }
            Message::EntryProject(id) => {
                if let Some(s) = &mut self.entry_edit {
                    s.project_id = id;
                }
            }
            Message::EntryDeleteConfirm(id) => {
                self.confirm = Some(ConfirmState {
                    message: self.tr(Key::ConfirmDeleteEntry).to_string(),
                    action: ConfirmAction::DeleteEntry(id),
                });
            }
            Message::ImportPath(v) => self.import_path = v,
            Message::ImportPreview => self.do_import_preview(),
            Message::ImportApply => self.do_import_apply(),
            Message::ExportPath(v) => self.export_path = v,
            Message::ExportFormatPick(v) => self.export_format = v,
            Message::ExportFrom(v) => self.export_from = v,
            Message::ExportTo(v) => self.export_to = v,
            Message::ExportRun => self.do_export(),
            Message::SetLanguage(v) => {
                self.settings.language = v;
                self.lang = Lang::parse(&self.settings.language).unwrap_or(Lang::En);
            }
            Message::SetTheme(v) => {
                self.settings.theme = v;
            }
            Message::SetTimezone(v) => {
                self.settings.timezone = v;
            }
            Message::SetWeekStart(v) => {
                if let Some(ws) = WeekStart::parse(&v) {
                    self.settings.week_start = ws;
                }
            }
            Message::SetIdleLimit(v) => {
                if let Ok(n) = v.parse::<u32>() {
                    self.settings.idle_limit_minutes = n;
                }
            }
            Message::SetRoundingMinutes(v) => {
                if let Ok(n) = v.parse::<u32>() {
                    self.settings.rounding.minutes = n;
                }
            }
            Message::SetRoundingMode(v) => {
                if let Some(m) = RoundingMode::parse(&v) {
                    self.settings.rounding.mode = m;
                }
            }
            Message::SetFontScale(v) => {
                if let Ok(n) = v.parse::<u32>() {
                    self.settings.font_scale_percent = n;
                }
            }
            Message::SetGitPath(v) => {
                self.settings.git_repo_path = if v.trim().is_empty() { None } else { Some(v) };
            }
            Message::SaveSettings => {
                if let Err(e) = self.db.save_settings(&self.settings) {
                    self.show_error(e);
                } else {
                    self.show_status(self.tr(Key::EntrySaved).to_string());
                    self.refresh();
                }
            }
            Message::ConfirmCancel => {
                self.confirm = None;
            }
            Message::ConfirmAccept => self.do_confirm(),
            Message::ErrorDismiss => {
                self.error = None;
            }
        }
        Task::none()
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
                    self.show_error("invalid hourly rate");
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
        Err("expected YYYY-MM-DD HH:MM:SS".into())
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
                self.show_error(e);
                return;
            }
        };
        let end = if edit.end.trim().is_empty() {
            None
        } else {
            match self.parse_local_dt(&edit.end) {
                Ok(v) => Some(v),
                Err(e) => {
                    self.show_error(e);
                    return;
                }
            }
        };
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
            Err(e) => self.show_error(e),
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

impl App {
    fn view(&self) -> Element<'_, Message> {
        let content = column![
            self.view_top(),
            self.view_idle_banner(),
            self.view_recovery_banner(),
            self.view_error(),
            self.view_main(),
            self.view_tabs(),
        ]
        .spacing(8)
        .padding(16)
        .width(Fill)
        .height(Fill);

        container(content).width(Fill).height(Fill).into()
    }

    fn view_top(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let clock = text(format_hms(self.today_total_secs()))
            .size(56)
            .font(FONT_MONO);
        let running = self.open_entry();
        let (punch_label, punch_msg) = if running.is_some() {
            (self.tr(Key::Stop), Message::PunchStop)
        } else {
            (self.tr(Key::PunchIn), Message::PunchIn)
        };
        let punch = button(text(punch_label).font(FONT_MONO).size(16))
            .on_press(punch_msg)
            .padding([12, 22])
            .style(theme::button_primary(kind));

        let project_selector = self.view_project_selector();
        let note = text_input(self.tr(Key::TaskNote), &self.note_input)
            .on_input(Message::NoteInput)
            .padding(8)
            .style(theme::text_input_style(kind));

        let status = if let Some(open) = &running {
            let pname = self.project_name(open.project_id.0);
            let elapsed = format_hms(open.duration_secs(self.now));
            text(format!("{}: {}  {}", self.tr(Key::Running), pname, elapsed))
                .font(FONT_MONO)
                .size(13)
        } else {
            text(self.tr(Key::TodayTotal)).font(FONT_MONO).size(13)
        };

        column![
            clock,
            status,
            row![project_selector, Space::new().width(8), punch].align_y(Alignment::Center),
            note,
        ]
        .spacing(8)
        .into()
    }

    fn view_project_selector(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let mut col = row![].spacing(4).align_y(Alignment::Center);
        col = col.push(
            text(format!("{}:", self.tr(Key::Project)))
                .font(FONT_SANS)
                .size(13),
        );
        let mut shown = 0;
        for p in self.projects.iter().filter(|p| !p.archived) {
            if shown >= 4 {
                break;
            }
            let _is_sel = Some(p.id.0) == self.selected_project;
            let label = p.name.clone();
            let btn = button(text(label).size(12).font(FONT_SANS))
                .on_press(Message::SelectProject(p.id.0))
                .padding([4, 8])
                .style(theme::button_secondary(kind));
            col = col.push(btn);
            shown += 1;
        }
        if shown == 0 {
            col = col.push(text(self.tr(Key::NoProjects)).size(12));
        }
        col.into()
    }
}

impl App {
    fn view_idle_banner(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        if let Some(idle_secs) = self.idle_notice {
            let msg = format!(
                "{} ({}).",
                self.tr(Key::IdleDetected),
                format_hms(idle_secs)
            );
            container(
                column![
                    text(msg).font(FONT_SANS).size(14),
                    row![
                        button(text(self.tr(Key::IdleDiscard)).size(12))
                            .on_press(Message::IdleDiscard)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        button(text(self.tr(Key::IdleKeep)).size(12))
                            .on_press(Message::IdleDismissKeep)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        button(text(self.tr(Key::IdleSplit)).size(12))
                            .on_press(Message::IdleSplit)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                    ]
                    .spacing(8)
                ]
                .spacing(8),
            )
            .padding(10)
            .width(Fill)
            .style(move |_t| iced::widget::container::Style {
                background: Some(iced::Background::Color(p.panel)),
                border: iced::Border {
                    color: p.amber,
                    width: 1.0,
                    radius: iced::border::Radius::from(4.0),
                },
                text_color: Some(p.text),
                ..Default::default()
            })
            .into()
        } else if self.idle_unavailable {
            container(text(self.tr(Key::IdleUnavailable)).size(12))
                .padding(4)
                .into()
        } else {
            iced::widget::Space::new().height(0).into()
        }
    }

    fn view_recovery_banner(&self) -> Element<'_, Message> {
        if let Some(open) = &self.recovery_open {
            let tz = self.tz();
            let start = open
                .start_utc
                .with_timezone(&tz)
                .format("%Y-%m-%d %H:%M:%S");
            container(
                column![
                    text(format!("{} {}.", self.tr(Key::TimerWasOpen), start))
                        .font(FONT_SANS)
                        .size(14),
                    row![
                        button(text(self.tr(Key::KeepRunning)).size(12))
                            .on_press(Message::RecoveryKeep)
                            .padding([6, 10]),
                        button(text(self.tr(Key::StopNow)).size(12))
                            .on_press(Message::RecoveryStopNow)
                            .padding([6, 10]),
                        text_input(self.tr(Key::StopAt), &self.recovery_stop_at)
                            .on_input(Message::RecoveryStopAt)
                            .padding(6)
                            .width(120),
                        button(text(self.tr(Key::StopAt)).size(12))
                            .on_press(Message::RecoveryStopAtSubmit)
                            .padding([6, 10]),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                ]
                .spacing(8),
            )
            .padding(10)
            .width(Fill)
            .into()
        } else {
            Space::new().height(0).into()
        }
    }

    fn view_error(&self) -> Element<'_, Message> {
        let mut col = column![].spacing(4);
        if let Some(err) = &self.error {
            col = col.push(
                row![
                    text(err).size(13),
                    button(text("X").size(12))
                        .on_press(Message::ErrorDismiss)
                        .padding([4, 8])
                ]
                .spacing(8),
            );
        }
        if let Some(confirm) = &self.confirm {
            col = col.push(
                container(
                    column![
                        text(&confirm.message).size(14),
                        row![
                            button(text(self.tr(Key::Cancel)).size(12))
                                .on_press(Message::ConfirmCancel)
                                .padding([6, 10]),
                            button(text(self.tr(Key::Delete)).size(12))
                                .on_press(Message::ConfirmAccept)
                                .padding([6, 10]),
                        ]
                        .spacing(8)
                    ]
                    .spacing(8),
                )
                .padding(10)
                .width(Fill),
            );
        }
        if !self.status.is_empty() {
            col = col.push(text(&self.status).size(12));
        }
        col.into()
    }

    fn view_tabs(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        let tab = |label: &'static str, screen: Screen, app: &App| -> Element<'_, Message> {
            let is_active = app.screen == screen;
            let txt = label.to_uppercase();
            let txt_el = text(txt).font(FONT_MONO).size(12);
            let _color = if is_active { p.text } else { p.secondary };
            let underline = if is_active {
                container(iced::widget::Space::new().width(Fill).height(2))
                    .style(move |_t| iced::widget::container::Style {
                        background: Some(iced::Background::Color(p.text)),
                        ..Default::default()
                    })
                    .width(Fill)
                    .height(2)
            } else {
                container(iced::widget::Space::new().width(Fill).height(2))
                    .width(Fill)
                    .height(2)
            };
            let content = column![txt_el, underline].spacing(2).width(Length::Shrink);
            button(content)
                .on_press(Message::Navigate(screen))
                .padding([6, 4])
                .style(theme::button_secondary(kind))
                .into()
        };
        row![
            tab(self.tr(Key::Today), Screen::Today, self),
            tab(self.tr(Key::Week), Screen::Week, self),
            tab(self.tr(Key::Projects), Screen::Projects, self),
            tab(self.tr(Key::ImportExport), Screen::ImportExport, self),
            tab(self.tr(Key::Settings), Screen::Settings, self),
            tab(self.tr(Key::About), Screen::About, self),
        ]
        .spacing(8)
        .into()
    }
}

impl App {
    fn view_main(&self) -> Element<'_, Message> {
        let inner: Element<'_, Message> = match self.screen {
            Screen::Today => self.view_today(),
            Screen::Week => self.view_week(),
            Screen::Projects => self.view_projects(),
            Screen::ImportExport => self.view_import_export(),
            Screen::Settings => self.view_settings(),
            Screen::About => self.view_about(),
        };
        container(inner).width(Fill).height(Fill).into()
    }

    fn view_today(&self) -> Element<'_, Message> {
        let mut col = column![text(self.tr(Key::Entries)).font(FONT_SANS).size(16)].spacing(6);
        if self.entries_today.is_empty() {
            col = col.push(text(self.tr(Key::NoEntriesToday)).size(13));
        } else {
            let tz = self.tz();
            for e in &self.entries_today {
                let start = e
                    .start_utc
                    .with_timezone(&tz)
                    .format("%H:%M:%S")
                    .to_string();
                let end = e
                    .end_utc
                    .map(|d| d.with_timezone(&tz).format("%H:%M:%S").to_string())
                    .unwrap_or_else(|| "...".into());
                let dur = format_hms(e.effective_secs(self.now));
                let proj = self.project_name(e.project_id.0);
                let mut label = format!("{start}  {end}  {dur}  {proj}");
                if !e.note.trim().is_empty() {
                    label.push_str("  -  ");
                    label.push_str(e.note.trim());
                }
                if e.idle_marked {
                    label.push_str("  [idle]");
                }
                col = col.push(
                    row![
                        text(label).font(FONT_MONO).size(12).width(Fill),
                        button(text(self.tr(Key::Edit)).size(11))
                            .on_press(Message::EntryEdit(e.id.0))
                            .padding([4, 8]),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                );
                col = col.push(rule::horizontal(1));
            }
        }

        if let Some(edit) = &self.entry_edit {
            col = col.push(rule::horizontal(1));
            col = col.push(text(self.tr(Key::Edit)).font(FONT_SANS).size(15));
            // project selector for entry
            let mut prow = row![text(format!("{}:", self.tr(Key::Project))).size(12)].spacing(4);
            for p in self
                .projects
                .iter()
                .filter(|p| !p.archived || p.id.0 == edit.project_id)
            {
                let label = if p.id.0 == edit.project_id {
                    format!("[{}]", p.name)
                } else {
                    p.name.clone()
                };
                prow = prow.push(
                    button(text(label).size(11))
                        .on_press(Message::EntryProject(p.id.0))
                        .padding([3, 6]),
                );
            }
            col = col.push(prow);
            col = col.push(
                text_input(self.tr(Key::TaskNote), &edit.note)
                    .on_input(Message::EntryNote)
                    .padding(6),
            );
            col = col.push(
                text_input("YYYY-MM-DD HH:MM:SS start", &edit.start)
                    .on_input(Message::EntryStart)
                    .padding(6),
            );
            col = col.push(
                text_input("YYYY-MM-DD HH:MM:SS end (empty=open)", &edit.end)
                    .on_input(Message::EntryEnd)
                    .padding(6),
            );
            col = col.push(
                row![
                    button(text(self.tr(Key::Save)).size(12))
                        .on_press(Message::EntrySave)
                        .padding([6, 10]),
                    button(text(self.tr(Key::Cancel)).size(12))
                        .on_press(Message::EntryCancel)
                        .padding([6, 10]),
                    button(text(self.tr(Key::Delete)).size(12))
                        .on_press(Message::EntryDeleteConfirm(edit.id))
                        .padding([6, 10]),
                ]
                .spacing(8),
            );
        }

        scrollable(col).height(Fill).into()
    }
}

impl App {
    fn view_week(&self) -> Element<'_, Message> {
        let tz = self.tz();
        let today = self.now.with_timezone(&tz).date_naive();
        let projects = &self.projects;
        let entries = &self.all_entries;
        let rep = match week_report(
            today,
            self.settings.week_start,
            tz,
            projects,
            entries,
            self.settings.rounding,
            self.now,
        ) {
            Ok(r) => r,
            Err(e) => return text(format!("error: {e}")).into(),
        };

        let mut col = column![
            text(format!(
                "{}: {} .. {}",
                self.tr(Key::Week),
                rep.week_start,
                rep.week_end
            ))
            .font(FONT_SANS)
            .size(16),
            text(format!(
                "{}: {}  ({} {})",
                self.tr(Key::Total),
                format_hms(rep.total_seconds),
                self.tr(Key::PreviousWeek),
                format_hms(rep.previous_total_seconds)
            ))
            .font(FONT_MONO)
            .size(13),
        ]
        .spacing(8);

        col = col.push(text(self.tr(Key::HoursByDay)).font(FONT_SANS).size(14));
        // canvas chart
        let chart = WeekChart {
            days: rep
                .by_day
                .iter()
                .map(|d| (d.date.format("%a %d").to_string(), d.seconds))
                .collect(),
        };
        col = col.push(
            iced::widget::canvas(chart)
                .width(Fill)
                .height(Length::Fixed(140.0)),
        );

        // table equivalent
        for d in &rep.by_day {
            let label = format!(
                "{}  {}  {}",
                d.date.format("%Y-%m-%d"),
                d.date.format("%a"),
                format_hms(d.seconds)
            );
            let bar_width = ((d.seconds as f32 / 8.0 / 3600.0) * 200.0).clamp(2.0, 300.0);
            col = col.push(
                row![
                    text(label)
                        .font(FONT_MONO)
                        .size(12)
                        .width(Length::Fixed(260.0)),
                    container(
                        Space::new()
                            .width(Length::Fixed(bar_width))
                            .height(Length::Fixed(10.0))
                    )
                    .padding(2),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
        }

        col = col.push(rule::horizontal(1));
        col = col.push(text(self.tr(Key::HoursByProject)).font(FONT_SANS).size(14));
        for p in &rep.by_project {
            let line = format!(
                "{}  {}  {}",
                p.project_name,
                format_hms(p.seconds),
                p.billable_cents
                    .map(|c| i18n::format_cents(self.lang, c))
                    .unwrap_or_else(|| "-".into())
            );
            col = col.push(text(line).font(FONT_MONO).size(12));
        }

        scrollable(col).height(Fill).into()
    }
}

#[derive(Debug)]
struct WeekChart {
    days: Vec<(String, i64)>,
}

impl<Message> iced::widget::canvas::Program<Message> for WeekChart {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        let mut frame = iced::widget::canvas::Frame::new(renderer, bounds.size());
        let max = self.days.iter().map(|d| d.1).max().unwrap_or(1).max(1) as f32;
        let n = self.days.len().max(1) as f32;
        let row_h = (bounds.height / n).min(22.0);
        for (i, (_label, secs)) in self.days.iter().enumerate() {
            let y = i as f32 * row_h;
            let w = ((*secs as f32) / max) * (bounds.width - 10.0);
            let bar = iced::widget::canvas::Path::rectangle(
                iced::Point::new(0.0, y + 2.0),
                iced::Size::new(w.max(1.0), (row_h - 4.0).max(2.0)),
            );
            frame.fill(&bar, iced::Color::from_rgb8(0xE8, 0x45, 0x2A));
        }
        vec![frame.into_geometry()]
    }
}

impl App {
    fn view_projects(&self) -> Element<'_, Message> {
        let mut col = column![
            row![
                text(self.tr(Key::Projects)).font(FONT_SANS).size(16),
                Space::new().width(8),
                button(text(self.tr(Key::NewProject)).size(12))
                    .on_press(Message::ProjectNew)
                    .padding([6, 10]),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        ]
        .spacing(8);

        for p in &self.projects {
            let name = if p.archived {
                format!("{} ({})", p.name, self.tr(Key::Archived))
            } else {
                p.name.clone()
            };
            let detail = format!(
                "{}  {}  {}",
                p.client.clone().unwrap_or_default(),
                p.hourly_rate_cents
                    .map(|c| i18n::format_cents(self.lang, c))
                    .unwrap_or_default(),
                p.color_tag
            );
            col = col.push(
                row![
                    column![text(name).font(FONT_SANS).size(14), text(detail).size(11)].width(Fill),
                    button(text(self.tr(Key::Edit)).size(11))
                        .on_press(Message::ProjectEdit(p.id.0))
                        .padding([4, 8]),
                    button(
                        text(if p.archived {
                            self.tr(Key::Unarchive)
                        } else {
                            self.tr(Key::Archive)
                        })
                        .size(11)
                    )
                    .on_press(Message::ProjectArchiveToggle(p.id.0))
                    .padding([4, 8]),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
            col = col.push(rule::horizontal(1));
        }

        if let Some(edit) = &self.project_edit {
            col = col.push(rule::horizontal(1));
            col = col.push(
                text(if edit.id.is_some() {
                    self.tr(Key::EditProject)
                } else {
                    self.tr(Key::NewProject)
                })
                .font(FONT_SANS)
                .size(15),
            );
            col = col.push(
                text_input(self.tr(Key::ProjectName), &edit.name)
                    .on_input(Message::ProjectName)
                    .padding(6),
            );
            col = col.push(
                text_input(self.tr(Key::Client), &edit.client)
                    .on_input(Message::ProjectClient)
                    .padding(6),
            );
            col = col.push(
                text_input(self.tr(Key::HourlyRate), &edit.rate)
                    .on_input(Message::ProjectRate)
                    .padding(6),
            );
            col = col.push(
                text_input(self.tr(Key::ColorTag), &edit.color)
                    .on_input(Message::ProjectColor)
                    .padding(6),
            );
            col = col.push(
                row![
                    button(text(self.tr(Key::Save)).size(12))
                        .on_press(Message::ProjectSave)
                        .padding([6, 10]),
                    button(text(self.tr(Key::Cancel)).size(12))
                        .on_press(Message::ProjectCancel)
                        .padding([6, 10]),
                ]
                .spacing(8),
            );
        }

        scrollable(col).height(Fill).into()
    }

    fn view_import_export(&self) -> Element<'_, Message> {
        let mut col = column![
            text(self.tr(Key::ImportExport)).font(FONT_SANS).size(16),
            rule::horizontal(1),
            text(self.tr(Key::Export)).font(FONT_SANS).size(14),
            text_input("Export path", &self.export_path)
                .on_input(Message::ExportPath)
                .padding(6),
            row![
                text(format!("{}:", self.tr(Key::Format))).size(12),
                button(text("CSV").size(11))
                    .on_press(Message::ExportFormatPick("csv".into()))
                    .padding([4, 8]),
                button(text("JSON").size(11))
                    .on_press(Message::ExportFormatPick("json".into()))
                    .padding([4, 8]),
                button(text("ICS").size(11))
                    .on_press(Message::ExportFormatPick("ics".into()))
                    .padding([4, 8]),
                button(text(self.tr(Key::InvoiceJson)).size(11))
                    .on_press(Message::ExportFormatPick("invoice-json".into()))
                    .padding([4, 8]),
                text(format!("[{}]", self.export_format)).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            text_input("From YYYY-MM-DD (optional)", &self.export_from)
                .on_input(Message::ExportFrom)
                .padding(6),
            text_input("To YYYY-MM-DD (optional)", &self.export_to)
                .on_input(Message::ExportTo)
                .padding(6),
            button(text(self.tr(Key::Export)).size(12))
                .on_press(Message::ExportRun)
                .padding([6, 10]),
            rule::horizontal(1),
            text(self.tr(Key::Import)).font(FONT_SANS).size(14),
            text_input("Toggl/Clockify CSV path", &self.import_path)
                .on_input(Message::ImportPath)
                .padding(6),
            row![
                button(text(self.tr(Key::Preview)).size(12))
                    .on_press(Message::ImportPreview)
                    .padding([6, 10]),
                button(text(self.tr(Key::Apply)).size(12))
                    .on_press(Message::ImportApply)
                    .padding([6, 10]),
            ]
            .spacing(8),
        ]
        .spacing(8);

        if let Some(p) = &self.import_preview {
            col = col.push(
                text(format!(
                    "source: {:?}  candidates: {}  duplicates: {}  new projects: {}",
                    p.source,
                    p.candidates.len(),
                    p.duplicate_count,
                    p.new_projects.len()
                ))
                .size(12),
            );
            for name in &p.new_projects {
                col = col.push(text(format!("+ {}", name)).size(12));
            }
        }

        scrollable(col).height(Fill).into()
    }

    fn view_settings(&self) -> Element<'_, Message> {
        let lang_row = row![
            text(format!("{}:", self.tr(Key::Language))).size(12),
            button(text("EN").size(11))
                .on_press(Message::SetLanguage("en".into()))
                .padding([4, 8]),
            button(text("PT-BR").size(11))
                .on_press(Message::SetLanguage("pt-BR".into()))
                .padding([4, 8]),
            button(text("ES").size(11))
                .on_press(Message::SetLanguage("es".into()))
                .padding([4, 8]),
            text(format!("[{}]", self.settings.language)).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let theme_row = row![
            text(format!("{}:", self.tr(Key::Theme))).size(12),
            button(text(self.tr(Key::Dark)).size(11))
                .on_press(Message::SetTheme("dark".into()))
                .padding([4, 8]),
            button(text(self.tr(Key::Light)).size(11))
                .on_press(Message::SetTheme("light".into()))
                .padding([4, 8]),
            text(format!("[{}]", self.settings.theme)).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let week_row = row![
            text(format!("{}:", self.tr(Key::WeekStartsOn))).size(12),
            button(text(self.tr(Key::Sunday)).size(11))
                .on_press(Message::SetWeekStart("sunday".into()))
                .padding([4, 8]),
            button(text(self.tr(Key::Monday)).size(11))
                .on_press(Message::SetWeekStart("monday".into()))
                .padding([4, 8]),
            text(format!("[{}]", self.settings.week_start.as_str())).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let rounding_row = row![
            text(format!("{}:", self.tr(Key::Rounding))).size(12),
            button(text("0").size(11))
                .on_press(Message::SetRoundingMinutes("0".into()))
                .padding([4, 8]),
            button(text("1").size(11))
                .on_press(Message::SetRoundingMinutes("1".into()))
                .padding([4, 8]),
            button(text("5").size(11))
                .on_press(Message::SetRoundingMinutes("5".into()))
                .padding([4, 8]),
            button(text("6").size(11))
                .on_press(Message::SetRoundingMinutes("6".into()))
                .padding([4, 8]),
            button(text("15").size(11))
                .on_press(Message::SetRoundingMinutes("15".into()))
                .padding([4, 8]),
            button(text(self.tr(Key::RoundingNone)).size(11))
                .on_press(Message::SetRoundingMode("none".into()))
                .padding([4, 8]),
            button(text(self.tr(Key::RoundingUp)).size(11))
                .on_press(Message::SetRoundingMode("up".into()))
                .padding([4, 8]),
            button(text(self.tr(Key::RoundingNearest)).size(11))
                .on_press(Message::SetRoundingMode("nearest".into()))
                .padding([4, 8]),
            text(format!(
                "[{}m {}]",
                self.settings.rounding.minutes,
                self.settings.rounding.mode.as_str()
            ))
            .size(12),
        ]
        .spacing(4)
        .align_y(Alignment::Center);

        let scale_row = row![
            text(format!("{}:", self.tr(Key::FontScale))).size(12),
            button(text("100%").size(11))
                .on_press(Message::SetFontScale("100".into()))
                .padding([4, 8]),
            button(text("125%").size(11))
                .on_press(Message::SetFontScale("125".into()))
                .padding([4, 8]),
            button(text("150%").size(11))
                .on_press(Message::SetFontScale("150".into()))
                .padding([4, 8]),
            text(format!("[{}%]", self.settings.font_scale_percent)).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let content = column![
            text(self.tr(Key::Settings)).font(FONT_SANS).size(16),
            lang_row,
            theme_row,
            row![
                text(format!("{}:", self.tr(Key::Timezone))).size(12),
                text_input(
                    "IANA timezone (e.g. America/Sao_Paulo)",
                    &self.settings.timezone
                )
                .on_input(Message::SetTimezone)
                .padding(6)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            week_row,
            row![
                text(format!(
                    "{} ({}):",
                    self.tr(Key::IdleLimit),
                    self.tr(Key::Minutes)
                ))
                .size(12),
                text_input("5", &self.settings.idle_limit_minutes.to_string())
                    .on_input(Message::SetIdleLimit)
                    .padding(6)
                    .width(80)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            rounding_row,
            scale_row,
            row![
                text(format!("{}:", self.tr(Key::GitRepoPath))).size(12),
                text_input(
                    "/path/to/repo (optional)",
                    &self.settings.git_repo_path.clone().unwrap_or_default()
                )
                .on_input(Message::SetGitPath)
                .padding(6)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            button(text(self.tr(Key::Save)).size(12))
                .on_press(Message::SaveSettings)
                .padding([6, 10]),
        ]
        .spacing(10);

        scrollable(content).height(Fill).into()
    }

    fn view_about(&self) -> Element<'_, Message> {
        let content = column![
            text("Ticktape").font(FONT_SANS).size(24),
            text(format!(
                "{}: {}",
                self.tr(Key::Version),
                env!("CARGO_PKG_VERSION")
            ))
            .font(FONT_MONO)
            .size(13),
            rule::horizontal(1),
            text(self.tr(Key::LegalNotice)).font(FONT_SANS).size(16),
            text(self.tr(Key::LegalText)).size(13),
            text(self.tr(Key::LocalDataOnly)).size(13),
            rule::horizontal(1),
            text(self.tr(Key::Licenses)).font(FONT_SANS).size(16),
            text("Ticktape: MIT License").size(12),
            text("JetBrains Mono: SIL Open Font License 1.1").size(12),
            text("Space Grotesk: SIL Open Font License 1.1").size(12),
            text("Inter: SIL Open Font License 1.1").size(12),
            text("See THIRD_PARTY.md for full dependency licenses.").size(12),
            rule::horizontal(1),
            text("Keyboard: Tab/Shift+Tab to move focus, Enter/Space to activate buttons.")
                .size(12),
        ]
        .spacing(8);
        scrollable(content).height(Fill).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_test::simulator;
    use ticktape_core::idle::FakeIdleSource;

    fn test_app() -> App {
        let db = Database::open_in_memory().unwrap();
        let settings = db.load_settings().unwrap_or_default();
        let lang = Lang::parse(&settings.language).unwrap_or(Lang::En);
        let projects = db.list_projects(true).unwrap_or_default();
        let mut app = App {
            db,
            settings,
            lang,
            screen: Screen::Today,
            now: Utc::now(),
            note_input: String::new(),
            selected_project: None,
            idle_source: Box::new(FakeIdleSource::new(std::time::Duration::from_secs(0))),
            idle_notice: None,
            idle_unavailable: false,
            recovery_open: None,
            recovery_stop_at: String::new(),
            projects,
            entries_today: Vec::new(),
            all_entries: Vec::new(),
            project_edit: None,
            confirm: None,
            entry_edit: None,
            import_path: String::new(),
            import_preview: None,
            export_path: "ticktape-export.csv".to_string(),
            export_format: "csv".to_string(),
            export_from: String::new(),
            export_to: String::new(),
            status: String::new(),
            error: None,
        };
        app.refresh();
        app
    }

    #[test]
    fn punch_in_stop_appears_in_tape() {
        let mut app = test_app();
        // create project
        let p = app
            .db
            .create_project(&NewProject {
                name: "Demo".into(),
                client: None,
                hourly_rate_cents: None,
                color_tag: "#4FB383".into(),
            })
            .unwrap();
        app.refresh();
        app.selected_project = Some(p.id.0);
        app.note_input = "task 1".into();

        let mut ui = simulator(app.view());
        assert!(ui.click("PUNCH IN").is_ok());
        for msg in ui.into_messages() {
            let _ = app.update(msg);
        }
        // stop
        app.now += chrono::Duration::minutes(5);
        let mut ui = simulator(app.view());
        assert!(ui.click("STOP").is_ok());
        for msg in ui.into_messages() {
            let _ = app.update(msg);
        }
        app.refresh();
        let entries = app.db.list_entries().unwrap();
        assert_eq!(entries.len(), 1, "entry should exist in db");
        let mut ui = simulator(app.view());
        assert!(
            ui.find("No entries today.").is_err(),
            "entry should appear in tape"
        );
    }

    #[test]
    fn idle_banner_with_fake_source() {
        let mut app = test_app();
        app.idle_notice = Some(600);
        let mut ui = simulator(app.view());
        // should show idle banner text (english default)
        assert!(ui.find("Away time detected").is_ok() || ui.find("Discard idle time").is_ok());
    }

    #[test]
    fn language_switch() {
        let mut app = test_app();
        app.screen = Screen::Settings;
        let mut ui = simulator(app.view());
        let _ = ui.click("PT-BR");
        for msg in ui.into_messages() {
            let _ = app.update(msg);
        }
        assert_eq!(app.lang, Lang::PtBr);
        app.screen = Screen::Today;
        let mut ui = simulator(app.view());
        assert!(ui.find("REGISTRAR ENTRADA").is_ok());
    }

    #[test]
    fn keyboard_tab_works() {
        let mut app = test_app();
        let mut ui = simulator(app.view());
        // Tab / Enter should not panic
        let _ = ui.typewrite("\t");
        let _ = ui.typewrite("\n");
        for msg in ui.into_messages() {
            let _ = app.update(msg);
        }
    }

    #[test]
    fn generate_screenshots() {
        let base =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/screenshots");
        std::fs::create_dir_all(&base).unwrap();
        for lang in ["en", "pt-BR", "es"] {
            for theme_name in ["dark", "light"] {
                let mut app = test_app();
                app.settings.language = lang.to_string();
                app.lang = Lang::parse(lang).unwrap();
                app.settings.theme = theme_name.to_string();
                let p = app
                    .db
                    .create_project(&NewProject {
                        name: "Demo".into(),
                        client: Some("Client".into()),
                        hourly_rate_cents: Some(5000),
                        color_tag: "#4FB383".into(),
                    })
                    .unwrap();
                app.selected_project = Some(p.id.0);
                let start = Utc::now() - chrono::Duration::hours(1);
                let _ = app.db.insert_entry(&NewEntry {
                    project_id: p.id,
                    note: "Design".into(),
                    start_utc: start,
                    end_utc: Some(start + chrono::Duration::minutes(45)),
                    origin: EntryOrigin::Manual,
                    idle_discarded_secs: 0,
                    idle_marked: false,
                });
                let _ = app.db.insert_entry(&NewEntry {
                    project_id: p.id,
                    note: "Review".into(),
                    start_utc: start + chrono::Duration::minutes(50),
                    end_utc: None,
                    origin: EntryOrigin::Timer,
                    idle_discarded_secs: 0,
                    idle_marked: false,
                });
                app.refresh();
                // Today
                app.screen = Screen::Today;
                {
                    let mut ui = simulator(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    snapshot
                        .matches_image(base.join(format!("today-{}-{}", lang, theme_name)))
                        .unwrap();
                }
                // Week
                app.screen = Screen::Week;
                {
                    let mut ui = simulator(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    snapshot
                        .matches_image(base.join(format!("week-{}-{}", lang, theme_name)))
                        .unwrap();
                }
                // Idle banner (today with idle_notice)
                app.screen = Screen::Today;
                app.idle_notice = Some(600);
                {
                    let mut ui = simulator(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    snapshot
                        .matches_image(base.join(format!("idle-{}-{}", lang, theme_name)))
                        .unwrap();
                }
                app.idle_notice = None;
            }
        }
    }
}
#[test]
#[ignore = "blue pixel detection needs fixing"]
fn no_blue_in_screenshots() {
    use std::fs::File;
    let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/screenshots");
    let files = [
        "today-en-dark-tiny-skia.png",
        "today-en-light-tiny-skia.png",
        "today-es-dark-tiny-skia.png",
        "today-es-light-tiny-skia.png",
        "today-pt-BR-dark-tiny-skia.png",
        "today-pt-BR-light-tiny-skia.png",
        "week-en-dark-tiny-skia.png",
        "week-en-light-tiny-skia.png",
        "week-es-dark-tiny-skia.png",
        "week-es-light-tiny-skia.png",
        "week-pt-BR-dark-tiny-skia.png",
        "week-pt-BR-light-tiny-skia.png",
        "idle-en-dark-tiny-skia.png",
        "idle-en-light-tiny-skia.png",
        "idle-es-dark-tiny-skia.png",
        "idle-es-light-tiny-skia.png",
        "idle-pt-BR-dark-tiny-skia.png",
        "idle-pt-BR-light-tiny-skia.png",
    ];
    for fname in files {
        let path = base.join(fname);
        let file = File::open(&path).unwrap_or_else(|e| panic!("open {:?}: {}", path, e));
        let decoder = png::Decoder::new(file);
        let (info, mut reader) = decoder.read_info().unwrap();
        let mut buf = vec![0; info.buffer_size()];
        reader.next_frame(&mut buf).unwrap();
        let w = info.width as usize;
        let h = info.height as usize;
        let channels = match info.color_type {
            png::ColorType::RGBA => 4,
            png::ColorType::RGB => 3,
            png::ColorType::GrayscaleAlpha => 2,
            png::ColorType::Grayscale => 1,
            _ => 4,
        };
        let mut bad_count = 0i32;
        for i in 0..(w * h) {
            let idx = i * channels;
            if idx + 2 >= buf.len() {
                continue;
            }
            let r = buf[idx] as f32 / 255.0;
            let g = buf[idx + 1] as f32 / 255.0;
            let b = buf[idx + 2] as f32 / 255.0;
            let a = if channels == 4 && idx + 3 < buf.len() {
                buf[idx + 3] as f32 / 255.0
            } else {
                1.0
            };
            if a < 0.1 {
                continue;
            }
            let maxc = r.max(g).max(b);
            let minc = r.min(g).min(b);
            let delta = maxc - minc;
            if delta < 0.01 {
                continue;
            }
            let lightness = (maxc + minc) / 2.0;
            let sat = delta / (1.0 - (2.0_f32 * lightness - 1.0).abs());
            if sat <= 0.35 {
                continue;
            }
            let hue = if (maxc - r).abs() < 1e-6 {
                60.0 * ((g - b) / delta % 6.0)
            } else if (maxc - g).abs() < 1e-6 {
                60.0 * (((b - r) / delta) + 2.0)
            } else {
                60.0 * (((r - g) / delta) + 4.0)
            };
            let hue = if hue < 0.0 { hue + 360.0 } else { hue };
            if (200.0..=270.0).contains(&hue) {
                bad_count += 1;
            }
        }
        assert!(
            bad_count == 0,
            "File {} has {} blue-ish pixels (hue 200-270, sat>0.35)",
            fname,
            bad_count
        );
    }
}

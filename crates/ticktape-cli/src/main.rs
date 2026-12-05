use std::fs;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use clap::{Parser, Subcommand, ValueEnum};
use ticktape_core::db::Database;
use ticktape_core::exports::{
    build_rows, csv_delimiter_for_language, export_csv, export_ics, export_invoice_payload,
    export_json,
};
use ticktape_core::imports;
use ticktape_core::model::{EntryOrigin, NewEntry, NewProject, Settings};
use ticktape_core::report::{day_report, week_report};
use ticktape_core::time::{format_hms, local_naive_to_utc, parse_tz};

#[derive(Parser)]
#[command(name = "ttape", version, about = "Ticktape command line interface")]
struct Cli {
    /// Path to the SQLite database file.
    #[arg(long, global = true)]
    db: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start a timer for a project.
    Start {
        /// Project name (created if missing).
        project: String,
        /// Optional task/note.
        note: Vec<String>,
    },
    /// Stop the running timer.
    Stop,
    /// Show running timer status (exit code 0 if running, 1 if not).
    Status,
    /// Show today's totals.
    Today,
    /// Show this week's totals.
    Week,
    /// Export entries.
    Export {
        #[arg(long, value_enum)]
        format: ExportFormat,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
        /// Output file (defaults to stdout for csv/json/ics, stdout for invoice-json).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Import a Toggl/Clockify CSV file.
    Import {
        /// CSV file path.
        file: PathBuf,
        /// Apply the import (without this flag, shows preview only).
        #[arg(long)]
        apply: bool,
    },
    /// Print instructions for wiring a global start/stop shortcut.
    ServeShortcutHelp,
}

#[derive(Clone, ValueEnum)]
enum ExportFormat {
    Csv,
    Json,
    Ics,
    InvoiceJson,
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("ttape: {e}");
        std::process::exit(2);
    }
}

fn run(cli: Cli) -> ticktape_core::Result<()> {
    let db_path = cli.db.unwrap_or_else(default_db_path);
    let db = Database::open(&db_path)?;
    let settings = db.load_settings()?;

    match cli.command {
        Commands::Start { project, note } => cmd_start(&db, &settings, &project, &note.join(" ")),
        Commands::Stop => cmd_stop(&db),
        Commands::Status => cmd_status(&db, &settings),
        Commands::Today => cmd_today(&db, &settings),
        Commands::Week => cmd_week(&db, &settings),
        Commands::Export {
            format,
            from,
            to,
            out,
        } => cmd_export(&db, &settings, format, from, to, out),
        Commands::Import { file, apply } => cmd_import(&db, &settings, &file, apply),
        Commands::ServeShortcutHelp => {
            print_shortcut_help();
            Ok(())
        }
    }
}

fn default_db_path() -> PathBuf {
    if let Some(dir) = dirs_next() {
        return dir.join("ticktape").join("ticktape.db");
    }
    PathBuf::from("ticktape.db")
}

fn dirs_next() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    }
}

fn resolve_project(
    db: &Database,
    name: &str,
) -> ticktape_core::Result<ticktape_core::model::Project> {
    let name_trim = name.trim();
    if name_trim.is_empty() {
        return Err(ticktape_core::CoreError::Invalid(
            "project name cannot be empty".into(),
        ));
    }
    let projects = db.list_projects(true)?;
    if let Some(p) = projects
        .into_iter()
        .find(|p| p.name.eq_ignore_ascii_case(name_trim))
    {
        return Ok(p);
    }
    db.create_project(&NewProject {
        name: name_trim.to_string(),
        client: None,
        hourly_rate_cents: None,
        color_tag: "#4FB383".to_string(),
    })
}

fn cmd_start(
    db: &Database,
    _settings: &Settings,
    project: &str,
    note: &str,
) -> ticktape_core::Result<()> {
    let project = resolve_project(db, project)?;
    let entry = db.insert_entry(&NewEntry {
        project_id: project.id,
        note: note.trim().to_string(),
        start_utc: Utc::now(),
        end_utc: None,
        origin: EntryOrigin::Timer,
        idle_discarded_secs: 0,
        idle_marked: false,
    })?;
    println!(
        "started\t{}\t{}\t{}",
        entry.id.0,
        project.name,
        entry.start_utc.to_rfc3339()
    );
    Ok(())
}

fn cmd_stop(db: &Database) -> ticktape_core::Result<()> {
    let entry = db.stop_open_entry(Utc::now())?;
    let secs = entry.duration_secs(Utc::now());
    println!("stopped\t{}\t{}", entry.id.0, format_hms(secs));
    Ok(())
}

fn cmd_status(db: &Database, settings: &Settings) -> ticktape_core::Result<()> {
    let tz = parse_tz(&settings.timezone).unwrap_or(chrono_tz::UTC);
    if let Some(open) = db.open_entry()? {
        let project = db
            .get_project(open.project_id)?
            .map(|p| p.name)
            .unwrap_or_else(|| "?".into());
        let elapsed = open.duration_secs(Utc::now());
        let local_start = open
            .start_utc
            .with_timezone(&tz)
            .format("%Y-%m-%d %H:%M:%S");
        println!(
            "running\t{}\t{}\t{}\t{}",
            open.id.0,
            project,
            local_start,
            format_hms(elapsed)
        );
        Ok(())
    } else {
        println!("stopped");
        std::process::exit(1);
    }
}

fn cmd_today(db: &Database, settings: &Settings) -> ticktape_core::Result<()> {
    let tz = parse_tz(&settings.timezone).unwrap_or(chrono_tz::UTC);
    let today = Local::now().with_timezone(&tz).date_naive();
    let projects = db.list_projects(true)?;
    let entries = db.list_entries()?;
    let report = day_report(
        today,
        tz,
        &projects,
        &entries,
        settings.rounding,
        Utc::now(),
    )?;
    println!(
        "date\t{}\tseconds\t{}\trounded\t{}",
        report.date, report.total_seconds, report.total_rounded_seconds
    );
    for p in &report.by_project {
        println!(
            "project\t{}\t{}\t{}",
            p.project_name,
            format_hms(p.seconds),
            p.rounded_seconds
        );
    }
    Ok(())
}

fn cmd_week(db: &Database, settings: &Settings) -> ticktape_core::Result<()> {
    let tz = parse_tz(&settings.timezone).unwrap_or(chrono_tz::UTC);
    let today = Local::now().with_timezone(&tz).date_naive();
    let projects = db.list_projects(true)?;
    let entries = db.list_entries()?;
    let report = week_report(
        today,
        settings.week_start,
        tz,
        &projects,
        &entries,
        settings.rounding,
        Utc::now(),
    )?;
    println!(
        "week\t{}\t{}\tseconds\t{}\trounded\t{}",
        report.week_start, report.week_end, report.total_seconds, report.total_rounded_seconds
    );
    for d in &report.by_day {
        println!(
            "day\t{}\t{}\t{}",
            d.date,
            format_hms(d.seconds),
            d.rounded_seconds
        );
    }
    for p in &report.by_project {
        println!(
            "project\t{}\t{}\t{}",
            p.project_name,
            format_hms(p.seconds),
            p.rounded_seconds
        );
    }
    println!(
        "previous_week_seconds\t{}\t{}",
        report.previous_total_seconds, report.previous_total_rounded_seconds
    );
    Ok(())
}

fn parse_date_arg(
    s: &str,
    tz: chrono_tz::Tz,
    end_of_day: bool,
) -> ticktape_core::Result<chrono::DateTime<Utc>> {
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        let t = if end_of_day {
            NaiveTime::from_hms_opt(23, 59, 59).unwrap()
        } else {
            NaiveTime::MIN
        };
        let local = NaiveDateTime::new(d, t);
        return local_naive_to_utc(local, tz);
    }
    // try RFC3339
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
        return Ok(dt.with_timezone(&Utc));
    }
    Err(ticktape_core::CoreError::Invalid(format!(
        "invalid date: {s} (expected YYYY-MM-DD)"
    )))
}

fn cmd_export(
    db: &Database,
    settings: &Settings,
    format: ExportFormat,
    from: Option<String>,
    to: Option<String>,
    out: Option<PathBuf>,
) -> ticktape_core::Result<()> {
    let tz = parse_tz(&settings.timezone).unwrap_or(chrono_tz::UTC);
    let now = Utc::now();
    let from_dt = match from {
        Some(s) => parse_date_arg(&s, tz, false)?,
        None => chrono::DateTime::<Utc>::from_timestamp(0, 0).unwrap(),
    };
    let to_dt = match to {
        Some(s) => parse_date_arg(&s, tz, true)?,
        None => now,
    };
    let projects = db.list_projects(true)?;
    let entries = db.list_entries_in_range(from_dt, to_dt)?;
    let rows = build_rows(&entries, &projects, tz, settings.rounding, now);

    let bytes: Vec<u8> = match format {
        ExportFormat::Csv => export_csv(&rows, csv_delimiter_for_language(&settings.language))?,
        ExportFormat::Json => export_json(&rows)?.into_bytes(),
        ExportFormat::Ics => export_ics(&entries, &projects, now).into_bytes(),
        ExportFormat::InvoiceJson => {
            let payload = export_invoice_payload(&rows, tz.name(), settings.rounding, now);
            serde_json::to_string_pretty(&payload)?.into_bytes()
        }
    };

    if let Some(path) = out {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, &bytes)?;
    } else {
        use std::io::Write;
        std::io::stdout().write_all(&bytes)?;
    }
    Ok(())
}

fn cmd_import(
    db: &Database,
    settings: &Settings,
    file: &Path,
    apply: bool,
) -> ticktape_core::Result<()> {
    let tz = parse_tz(&settings.timezone).unwrap_or(chrono_tz::UTC);
    let preview = imports::preview_file(file, db, tz)?;
    println!("source\t{:?}", preview.source);
    println!("candidates\t{}", preview.candidates.len());
    println!("duplicates\t{}", preview.duplicate_count);
    println!("new_projects\t{}", preview.new_projects.len());
    for p in &preview.new_projects {
        println!("new_project\t{p}");
    }
    if apply {
        let result = imports::apply_preview(db, &preview)?;
        println!("imported\t{}", result.imported_entries);
        println!("created_projects\t{}", result.created_projects);
        println!("skipped_duplicates\t{}", result.skipped_duplicates);
    } else {
        println!("preview_only\ttrue");
    }
    Ok(())
}

fn print_shortcut_help() {
    println!(
        r#"Ticktape global shortcut setup

Ticktape does not register a portable global hotkey inside the desktop app.
On Wayland, global shortcuts must be configured by the desktop environment or
compositor. This is intentional and honest: the app does not fake a shortcut
that only works on some systems.

Use the CLI binary `ttape` with the same database as the GUI.

Default database path:
  Linux:   $XDG_DATA_HOME/ticktape/ticktape.db (or ~/.local/share/ticktape/ticktape.db)
  Windows: %APPDATA%\ticktape\ticktape.db

Commands for shortcuts:
  ttape start "Project name" "optional note"
  ttape stop
  ttape status

GNOME (Wayland/X11):
  Settings -> Keyboard -> Keyboard Shortcuts -> Custom Shortcuts
  Name: Ticktape start/stop
  Command: sh -c 'ttape status >/dev/null 2>&1 && ttape stop || ttape start "My Project"'
  Shortcut: choose your key combination

KDE Plasma:
  System Settings -> Shortcuts -> Custom Shortcuts -> Edit -> New -> Global Shortcut -> Command/URL
  Command: sh -c 'ttape status >/dev/null 2>&1 && ttape stop || ttape start "My Project"'

Windows:
  Create a shortcut (.lnk) or PowerShell script:
    powershell -WindowStyle Hidden -Command "ttape status; if ($LASTEXITCODE -eq 0) {{ ttape stop }} else {{ ttape start 'My Project' }}"
  Then assign a Shortcut key in the .lnk properties, or use AutoHotkey/PowerToys Run.

Notes:
  - Use the same --db path in the shortcut if you use a custom database location.
  - `ttape status` exits 0 when a timer is running and 1 when stopped.
  - This command only prints help. It does not change system settings.
"#
    );
}

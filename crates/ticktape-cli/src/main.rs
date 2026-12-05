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

mod commands;

use commands::*;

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

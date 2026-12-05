use super::report::parse_date_arg;
use super::*;

pub(crate) fn cmd_export(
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

pub(crate) fn cmd_import(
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

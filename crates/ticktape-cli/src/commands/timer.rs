use super::*;

pub(super) fn resolve_project(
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

pub(crate) fn cmd_start(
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

pub(crate) fn cmd_stop(db: &Database) -> ticktape_core::Result<()> {
    let entry = db.stop_open_entry(Utc::now())?;
    let secs = entry.duration_secs(Utc::now());
    println!("stopped\t{}\t{}", entry.id.0, format_hms(secs));
    Ok(())
}

pub(crate) fn cmd_status(db: &Database, settings: &Settings) -> ticktape_core::Result<()> {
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

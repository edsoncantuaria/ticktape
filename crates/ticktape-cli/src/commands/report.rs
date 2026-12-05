use super::*;

pub(crate) fn cmd_today(db: &Database, settings: &Settings) -> ticktape_core::Result<()> {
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

pub(crate) fn cmd_week(db: &Database, settings: &Settings) -> ticktape_core::Result<()> {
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

pub(in crate::commands) fn parse_date_arg(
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

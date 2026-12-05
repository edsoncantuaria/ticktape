use chrono::{NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use ticktape_core::db::Database;
use ticktape_core::exports::{
    build_rows, csv_delimiter_for_language, export_csv, export_ics, export_invoice_payload,
    export_json,
};
use ticktape_core::i18n::{self, Key, Lang};
use ticktape_core::imports;
use ticktape_core::model::{
    EntryOrigin, NewEntry, NewProject, RoundingMode, RoundingRule, WeekStart,
};
use ticktape_core::report::{day_report, week_report};
use ticktape_core::time::{parse_tz, seconds_in_local_day, split_by_local_days, week_range};

fn tz(name: &str) -> Tz {
    parse_tz(name).unwrap()
}
fn mk_db() -> Database {
    Database::open_in_memory().unwrap()
}
fn mk_project(db: &Database, name: &str) -> ticktape_core::model::Project {
    db.create_project(&NewProject {
        name: name.to_string(),
        client: Some("Client".to_string()),
        hourly_rate_cents: Some(10000),
        color_tag: "#4FB383".to_string(),
    })
    .unwrap()
}

#[test]
fn rounding_modes_all() {
    let secs = 7 * 60 + 1; // 7m01s
    let cases = [
        (0, RoundingMode::None, 421),
        (1, RoundingMode::Up, 480),
        (1, RoundingMode::Nearest, 420),
        (5, RoundingMode::Up, 600),
        (5, RoundingMode::Nearest, 300),
        (6, RoundingMode::Up, 720),
        (6, RoundingMode::Nearest, 360),
        (15, RoundingMode::Up, 900),
        (15, RoundingMode::Nearest, 0),
    ];
    for (minutes, mode, expected) in cases {
        let rule = RoundingRule { minutes, mode };
        assert_eq!(
            rule.round_secs(secs),
            expected,
            "minutes={minutes} mode={mode:?}"
        );
    }
    assert_eq!(
        RoundingRule {
            minutes: 15,
            mode: RoundingMode::Nearest
        }
        .round_secs(7 * 60 + 30),
        900
    );
    assert_eq!(
        RoundingRule {
            minutes: 15,
            mode: RoundingMode::Up
        }
        .round_secs(0),
        0
    );
}

#[test]
fn overlap_is_rejected() {
    let db = mk_db();
    let p = mk_project(&db, "A");
    let start = Utc.with_ymd_and_hms(2026, 5, 10, 10, 0, 0).unwrap();
    let end = Utc.with_ymd_and_hms(2026, 5, 10, 11, 0, 0).unwrap();
    db.insert_entry(&NewEntry {
        project_id: p.id,
        note: "first".into(),
        start_utc: start,
        end_utc: Some(end),
        origin: EntryOrigin::Manual,
        idle_discarded_secs: 0,
        idle_marked: false,
    })
    .unwrap();
    let err = db
        .insert_entry(&NewEntry {
            project_id: p.id,
            note: "overlap".into(),
            start_utc: Utc.with_ymd_and_hms(2026, 5, 10, 10, 30, 0).unwrap(),
            end_utc: Some(Utc.with_ymd_and_hms(2026, 5, 10, 11, 30, 0).unwrap()),
            origin: EntryOrigin::Manual,
            idle_discarded_secs: 0,
            idle_marked: false,
        })
        .unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("overlap") || msg.to_lowercase().contains("overlap"),
        "{msg}"
    );
    let ok = db.insert_entry(&NewEntry {
        project_id: p.id,
        note: "adjacent".into(),
        start_utc: end,
        end_utc: Some(Utc.with_ymd_and_hms(2026, 5, 10, 12, 0, 0).unwrap()),
        origin: EntryOrigin::Manual,
        idle_discarded_secs: 0,
        idle_marked: false,
    });
    assert!(ok.is_ok());
}

#[test]
fn only_one_open_entry() {
    let db = mk_db();
    let p = mk_project(&db, "A");
    let start = Utc.with_ymd_and_hms(2026, 5, 10, 10, 0, 0).unwrap();
    db.insert_entry(&NewEntry {
        project_id: p.id,
        note: "open".into(),
        start_utc: start,
        end_utc: None,
        origin: EntryOrigin::Timer,
        idle_discarded_secs: 0,
        idle_marked: false,
    })
    .unwrap();
    let err = db
        .insert_entry(&NewEntry {
            project_id: p.id,
            note: "second".into(),
            start_utc: Utc.with_ymd_and_hms(2026, 5, 10, 11, 0, 0).unwrap(),
            end_utc: None,
            origin: EntryOrigin::Timer,
            idle_discarded_secs: 0,
            idle_marked: false,
        })
        .unwrap_err();
    assert!(err.to_string().to_lowercase().contains("running"));
}

#[test]
fn midnight_crossing_split_sao_paulo() {
    let tz = tz("America/Sao_Paulo");
    // 23:30 local on 2026-05-10 to 00:30 local on 2026-05-11
    let start = tz
        .with_ymd_and_hms(2026, 5, 10, 23, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let end = tz
        .with_ymd_and_hms(2026, 5, 11, 0, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let parts = split_by_local_days(start, end, tz).unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].0, NaiveDate::from_ymd_opt(2026, 5, 10).unwrap());
    assert_eq!(parts[0].1, 30 * 60);
    assert_eq!(parts[1].0, NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
    assert_eq!(parts[1].1, 30 * 60);
}

#[test]
fn dst_spring_forward_new_york_no_lost_hour() {
    // US DST 2026 starts 2026-03-08: 02:00 jumps to 03:00.
    let tz = tz("America/New_York");
    let start = tz
        .with_ymd_and_hms(2026, 3, 8, 1, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let end = tz
        .with_ymd_and_hms(2026, 3, 8, 3, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    // Real elapsed is 1 hour (the 2:30-3:30 wall clock jump means only 1h passed).
    assert_eq!((end - start).num_seconds(), 3600);
    let day = NaiveDate::from_ymd_opt(2026, 3, 8).unwrap();
    let secs = seconds_in_local_day(start, end, day, tz).unwrap();
    assert_eq!(secs, 3600);
}

#[test]
fn dst_fall_back_new_york_no_duplicate_hour() {
    // US DST 2026 ends 2026-11-01: 02:00 falls back to 01:00.
    let tz = tz("America/New_York");
    let start = tz
        .with_ymd_and_hms(2026, 11, 1, 0, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    // 2.5 hours later in UTC terms should be 1h30 local wall? 00:30 + 2h30 real = 02:00 UTC-offset-adjusted.
    // Pick end as 2:30 EST (after fall back) explicitly by using UTC math.
    let end = start + chrono::Duration::hours(2) + chrono::Duration::minutes(30);
    let day = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
    let secs = seconds_in_local_day(start, end, day, tz).unwrap();
    assert_eq!(secs, 2 * 3600 + 30 * 60);
    // No more than real elapsed.
    assert_eq!(secs, (end - start).num_seconds());
}

#[test]
fn dst_spring_forward_sao_paulo() {
    // Brazil DST ended historically; but we test a known DST start: 2018-11-04 in America/Sao_Paulo clocks moved forward?
    // Better use a known transition: 2017-10-15 spring forward in Sao Paulo (clocks jumped 00:00 -> 01:00).
    let tz = tz("America/Sao_Paulo");
    let day = NaiveDate::from_ymd_opt(2017, 10, 15).unwrap();
    // An entry spanning the gap: 23:30 previous day to 01:30 local on 15th.
    let start = tz
        .with_ymd_and_hms(2017, 10, 14, 23, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let end = tz
        .with_ymd_and_hms(2017, 10, 15, 1, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let real = (end - start).num_seconds();
    let parts = split_by_local_days(start, end, tz).unwrap();
    let total: i64 = parts.iter().map(|p| p.1).sum();
    assert_eq!(total, real);
    let day_secs = seconds_in_local_day(start, end, day, tz).unwrap();
    assert!(day_secs > 0);
    assert!(day_secs <= real);
}

#[test]
fn dst_fall_back_sao_paulo() {
    // Sao Paulo fall back 2018-02-18: clocks went 00:00 back to 23:00 of 17th.
    let tz = tz("America/Sao_Paulo");
    let day = NaiveDate::from_ymd_opt(2018, 2, 17).unwrap();
    let start = tz
        .with_ymd_and_hms(2018, 2, 17, 22, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let end = start + chrono::Duration::hours(2); // crosses the fallback
    let real = (end - start).num_seconds();
    let secs = seconds_in_local_day(start, end, day, tz).unwrap();
    // Should count real elapsed within that local day window, not duplicated.
    assert_eq!(secs, real);
}

#[test]
fn dst_spring_forward_madrid() {
    // Europe/Madrid DST starts 2026-03-29: 02:00 -> 03:00.
    let tz = tz("Europe/Madrid");
    let start = tz
        .with_ymd_and_hms(2026, 3, 29, 1, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let end = tz
        .with_ymd_and_hms(2026, 3, 29, 3, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let real = (end - start).num_seconds();
    assert_eq!(real, 3600);
    let day = NaiveDate::from_ymd_opt(2026, 3, 29).unwrap();
    let secs = seconds_in_local_day(start, end, day, tz).unwrap();
    assert_eq!(secs, 3600);
}

#[test]
fn dst_fall_back_madrid() {
    // Europe/Madrid DST ends 2026-10-25: 03:00 -> 02:00.
    let tz = tz("Europe/Madrid");
    let start = tz
        .with_ymd_and_hms(2026, 10, 25, 1, 30, 0)
        .unwrap()
        .with_timezone(&Utc);
    let end = start + chrono::Duration::hours(2) + chrono::Duration::minutes(30);
    let real = (end - start).num_seconds();
    let day = NaiveDate::from_ymd_opt(2026, 10, 25).unwrap();
    let secs = seconds_in_local_day(start, end, day, tz).unwrap();
    assert_eq!(secs, real);
}

#[test]
fn week_start_sunday_and_monday() {
    let date = NaiveDate::from_ymd_opt(2026, 5, 6).unwrap(); // Wednesday
    let (sun_start, sun_end) = week_range(date, WeekStart::Sunday);
    assert_eq!(sun_start, NaiveDate::from_ymd_opt(2026, 5, 3).unwrap());
    assert_eq!(sun_end, NaiveDate::from_ymd_opt(2026, 5, 9).unwrap());
    let (mon_start, mon_end) = week_range(date, WeekStart::Monday);
    assert_eq!(mon_start, NaiveDate::from_ymd_opt(2026, 5, 4).unwrap());
    assert_eq!(mon_end, NaiveDate::from_ymd_opt(2026, 5, 10).unwrap());
}

#[test]
fn idle_discard_keep_split() {
    let db = mk_db();
    let p = mk_project(&db, "A");
    let start = Utc.with_ymd_and_hms(2026, 5, 10, 9, 0, 0).unwrap();
    let idle_start = Utc.with_ymd_and_hms(2026, 5, 10, 10, 0, 0).unwrap();
    let now = Utc.with_ymd_and_hms(2026, 5, 10, 10, 20, 0).unwrap();

    // discard
    let e1 = db
        .insert_entry(&NewEntry {
            project_id: p.id,
            note: "d".into(),
            start_utc: start,
            end_utc: None,
            origin: EntryOrigin::Timer,
            idle_discarded_secs: 0,
            idle_marked: false,
        })
        .unwrap();
    let discarded = db.discard_idle(e1.id, idle_start, now).unwrap();
    assert_eq!(discarded.end_utc, Some(idle_start));
    assert_eq!(discarded.idle_discarded_secs, 20 * 60);
    assert_eq!(discarded.effective_secs(now), 3600);

    // keep: no DB change needed; just verify duration remains full
    let e2 = db
        .insert_entry(&NewEntry {
            project_id: p.id,
            note: "k".into(),
            start_utc: Utc.with_ymd_and_hms(2026, 5, 10, 11, 0, 0).unwrap(),
            end_utc: None,
            origin: EntryOrigin::Timer,
            idle_discarded_secs: 0,
            idle_marked: false,
        })
        .unwrap();
    // "keep" means we don't alter the entry
    let kept = db.get_entry(e2.id).unwrap().unwrap();
    assert_eq!(kept.end_utc, None);
    let keep_now = Utc.with_ymd_and_hms(2026, 5, 10, 12, 0, 0).unwrap();
    assert_eq!(kept.effective_secs(keep_now), 3600);

    // split
    let start3 = Utc.with_ymd_and_hms(2026, 5, 10, 13, 0, 0).unwrap();
    let idle_start3 = Utc.with_ymd_and_hms(2026, 5, 10, 14, 0, 0).unwrap();
    let now3 = Utc.with_ymd_and_hms(2026, 5, 10, 14, 15, 0).unwrap();
    // close e2 first so we can create a new open one
    db.stop_entry_at(e2.id, Utc.with_ymd_and_hms(2026, 5, 10, 12, 0, 0).unwrap())
        .unwrap();
    let e3 = db
        .insert_entry(&NewEntry {
            project_id: p.id,
            note: "s".into(),
            start_utc: start3,
            end_utc: None,
            origin: EntryOrigin::Timer,
            idle_discarded_secs: 0,
            idle_marked: false,
        })
        .unwrap();
    let (work, idle, resumed) = db.split_idle(e3.id, idle_start3, now3).unwrap();
    assert_eq!(work.end_utc, Some(idle_start3));
    assert!(!work.idle_marked);
    assert!(idle.idle_marked);
    assert_eq!(idle.start_utc, idle_start3);
    assert_eq!(idle.end_utc, Some(now3));
    assert_eq!(resumed.start_utc, now3);
    assert_eq!(resumed.end_utc, None);
    assert!(!resumed.idle_marked);
    assert_eq!(resumed.project_id, p.id);
}

#[test]
fn import_toggl_csv() {
    let db = mk_db();
    let csv = "User,Email,Client,Project,Task,Description,Billable,Start date,Start time,End date,End time,Duration,Tags,Amount ()\nEdson,edson@example.com,ACME,Website,,Homepage,No,2026-05-10,09:00:00,2026-05-10,10:30:00,01:30:00,,\n";
    let tz = tz("UTC");
    let preview = imports::preview_csv(csv, &db, tz).unwrap();
    assert_eq!(preview.source, imports::ImportSource::Toggl);
    assert_eq!(preview.candidates.len(), 1);
    assert_eq!(preview.duplicate_count, 0);
    let result = imports::apply_preview(&db, &preview).unwrap();
    assert_eq!(result.imported_entries, 1);
    assert_eq!(result.created_projects, 1);
    // duplicate detection
    let preview2 = imports::preview_csv(csv, &db, tz).unwrap();
    assert_eq!(preview2.duplicate_count, 1);
    let result2 = imports::apply_preview(&db, &preview2).unwrap();
    assert_eq!(result2.imported_entries, 0);
    assert_eq!(result2.skipped_duplicates, 1);
}

#[test]
fn import_clockify_csv() {
    let db = mk_db();
    let csv = "Project,Client,Description,Task,User,Group,Email,Tags,Billable,Start Date,Start Time,End Date,End Time,Duration (h),Duration (decimal),Billable Rate (USD),Billable Amount (USD)\nApp,ACME,Fix bug,,Edson,,edson@example.com,,No,2026-05-11,14:00:00,2026-05-11,15:15:00,01:15:00,1.25,0,0\n";
    let tz = tz("UTC");
    let preview = imports::preview_csv(csv, &db, tz).unwrap();
    assert_eq!(preview.source, imports::ImportSource::Clockify);
    assert_eq!(preview.candidates.len(), 1);
    let result = imports::apply_preview(&db, &preview).unwrap();
    assert_eq!(result.imported_entries, 1);
}

#[test]
fn export_csv_json_ics_and_invoice() {
    let db = mk_db();
    let p = mk_project(&db, "Website");
    let start = Utc.with_ymd_and_hms(2026, 5, 10, 9, 0, 0).unwrap();
    let end = Utc.with_ymd_and_hms(2026, 5, 10, 10, 7, 0).unwrap();
    db.insert_entry(&NewEntry {
        project_id: p.id,
        note: "Design".into(),
        start_utc: start,
        end_utc: Some(end),
        origin: EntryOrigin::Timer,
        idle_discarded_secs: 0,
        idle_marked: false,
    })
    .unwrap();
    let entries = db.list_entries().unwrap();
    let projects = db.list_projects(true).unwrap();
    let rows = build_rows(
        &entries,
        &projects,
        tz("UTC"),
        RoundingRule {
            minutes: 15,
            mode: RoundingMode::Up,
        },
        end,
    );

    let csv = export_csv(&rows, csv_delimiter_for_language("pt-BR")).unwrap();
    let csv_s = String::from_utf8(csv.clone()).unwrap();
    assert!(csv_s.starts_with('\u{feff}'));
    assert!(csv_s.contains(';'));
    assert!(csv_s.contains("Website"));

    let json = export_json(&rows).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(parsed.as_array().unwrap().len() == 1);

    let ics = export_ics(&entries, &projects, end);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    assert!(ics.contains("BEGIN:VEVENT"));
    assert!(ics.contains("DTSTART:20260510T090000Z"));
    assert!(ics.contains("END:VCALENDAR"));

    let invoice = export_invoice_payload(
        &rows,
        "UTC",
        RoundingRule {
            minutes: 15,
            mode: RoundingMode::Up,
        },
        end,
    );
    assert_eq!(invoice.schema, "ticktape.invoice");
    assert_eq!(invoice.schema_version, 1);
    assert_eq!(invoice.lines.len(), 1);
    assert!(invoice.total_rounded_seconds >= invoice.total_seconds);
    assert!(invoice.total_billable_cents.is_some());
}

#[test]
fn i18n_parity() {
    for key in i18n::ALL_KEYS {
        let en = i18n::t(Lang::En, *key);
        let pt = i18n::t(Lang::PtBr, *key);
        let es = i18n::t(Lang::Es, *key);
        assert!(!en.is_empty(), "missing en for {:?}", key);
        assert!(!pt.is_empty(), "missing pt-BR for {:?}", key);
        assert!(!es.is_empty(), "missing es for {:?}", key);
    }
    // sanity: at least some keys differ between languages
    assert_ne!(
        i18n::t(Lang::En, Key::Today),
        i18n::t(Lang::PtBr, Key::Today)
    );
}

#[test]
fn migration_and_persistence() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ticktape.db");
    {
        let db = Database::open(&path).unwrap();
        let p = db
            .create_project(&NewProject {
                name: "P".into(),
                client: None,
                hourly_rate_cents: None,
                color_tag: "#4FB383".into(),
            })
            .unwrap();
        db.insert_entry(&NewEntry {
            project_id: p.id,
            note: "n".into(),
            start_utc: Utc.with_ymd_and_hms(2026, 5, 10, 9, 0, 0).unwrap(),
            end_utc: Some(Utc.with_ymd_and_hms(2026, 5, 10, 10, 0, 0).unwrap()),
            origin: EntryOrigin::Manual,
            idle_discarded_secs: 0,
            idle_marked: false,
        })
        .unwrap();
    }
    {
        let db = Database::open(&path).unwrap();
        let projects = db.list_projects(true).unwrap();
        assert_eq!(projects.len(), 1);
        let entries = db.list_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].note, "n");
    }
}

#[test]
fn day_report_and_week_previous() {
    let db = mk_db();
    let p = mk_project(&db, "A");
    let tz = tz("UTC");
    // This week: 2026-05-06 is a Wednesday; week starting Monday => 2026-05-04..2026-05-10
    let start = tz
        .with_ymd_and_hms(2026, 5, 6, 9, 0, 0)
        .unwrap()
        .with_timezone(&Utc);
    let end = tz
        .with_ymd_and_hms(2026, 5, 6, 11, 0, 0)
        .unwrap()
        .with_timezone(&Utc);
    db.insert_entry(&NewEntry {
        project_id: p.id,
        note: "work".into(),
        start_utc: start,
        end_utc: Some(end),
        origin: EntryOrigin::Manual,
        idle_discarded_secs: 0,
        idle_marked: false,
    })
    .unwrap();
    // previous week entry
    let ps = tz
        .with_ymd_and_hms(2026, 4, 29, 9, 0, 0)
        .unwrap()
        .with_timezone(&Utc);
    let pe = tz
        .with_ymd_and_hms(2026, 4, 29, 10, 0, 0)
        .unwrap()
        .with_timezone(&Utc);
    db.insert_entry(&NewEntry {
        project_id: p.id,
        note: "prev".into(),
        start_utc: ps,
        end_utc: Some(pe),
        origin: EntryOrigin::Manual,
        idle_discarded_secs: 0,
        idle_marked: false,
    })
    .unwrap();

    let entries = db.list_entries().unwrap();
    let projects = db.list_projects(true).unwrap();
    let day = day_report(
        NaiveDate::from_ymd_opt(2026, 5, 6).unwrap(),
        tz,
        &projects,
        &entries,
        RoundingRule::NONE,
        end,
    )
    .unwrap();
    assert_eq!(day.total_seconds, 7200);
    assert_eq!(day.by_project.len(), 1);
    assert_eq!(day.by_project[0].project_name, "A");

    let week = week_report(
        NaiveDate::from_ymd_opt(2026, 5, 6).unwrap(),
        WeekStart::Monday,
        tz,
        &projects,
        &entries,
        RoundingRule::NONE,
        end,
    )
    .unwrap();
    assert_eq!(week.total_seconds, 7200);
    assert_eq!(week.previous_total_seconds, 3600);
}

#[test]
fn concurrency_gui_cli_same_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shared.db");
    let db1 = Database::open(&path).unwrap();
    let db2 = Database::open(&path).unwrap();
    let p = db1
        .create_project(&NewProject {
            name: "Shared".into(),
            client: None,
            hourly_rate_cents: None,
            color_tag: "#4FB383".into(),
        })
        .unwrap();
    // CLI inserts while "GUI" reads
    db2.insert_entry(&NewEntry {
        project_id: p.id,
        note: "from cli".into(),
        start_utc: Utc.with_ymd_and_hms(2026, 5, 10, 9, 0, 0).unwrap(),
        end_utc: Some(Utc.with_ymd_and_hms(2026, 5, 10, 10, 0, 0).unwrap()),
        origin: EntryOrigin::Manual,
        idle_discarded_secs: 0,
        idle_marked: false,
    })
    .unwrap();
    let entries = db1.list_entries().unwrap();
    assert_eq!(entries.len(), 1);
    // GUI inserts another
    db1.insert_entry(&NewEntry {
        project_id: p.id,
        note: "from gui".into(),
        start_utc: Utc.with_ymd_and_hms(2026, 5, 10, 10, 0, 0).unwrap(),
        end_utc: Some(Utc.with_ymd_and_hms(2026, 5, 10, 11, 0, 0).unwrap()),
        origin: EntryOrigin::Timer,
        idle_discarded_secs: 0,
        idle_marked: false,
    })
    .unwrap();
    let entries2 = db2.list_entries().unwrap();
    assert_eq!(entries2.len(), 2);
}

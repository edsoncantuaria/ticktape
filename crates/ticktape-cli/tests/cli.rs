use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn ttape() -> Command {
    Command::cargo_bin("ttape").unwrap()
}

#[test]
fn start_stop_status_and_today() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("t.db");

    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["status"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("stopped"));

    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["start", "Website", "homepage"])
        .assert()
        .success()
        .stdout(predicate::str::contains("started"));

    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["status"])
        .assert()
        .success()
        .stdout(predicate::str::contains("running"))
        .stdout(predicate::str::contains("Website"));

    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["stop"])
        .assert()
        .success()
        .stdout(predicate::str::contains("stopped"));

    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["status"])
        .assert()
        .code(1);

    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["today"])
        .assert()
        .success()
        .stdout(predicate::str::contains("date"));
}

#[test]
fn week_export_import_and_shortcut_help() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("t.db");
    let csv_path = dir.path().join("toggl.csv");
    fs::write(&csv_path, "User,Email,Client,Project,Task,Description,Billable,Start date,Start time,End date,End time,Duration,Tags,Amount ()\nEdson,e@e.com,ACME,Site,,Note,No,2026-05-10,09:00:00,2026-05-10,10:00:00,01:00:00,,\n").unwrap();

    // import preview then apply
    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["import"])
        .arg(&csv_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("preview_only"));
    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["import"])
        .arg(&csv_path)
        .arg("--apply")
        .assert()
        .success()
        .stdout(predicate::str::contains("imported\t1"));

    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["week"])
        .assert()
        .success()
        .stdout(predicate::str::contains("week"));

    let out = dir.path().join("out.csv");
    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["export", "--format", "csv", "--out"])
        .arg(&out)
        .assert()
        .success();
    let content = fs::read_to_string(&out).unwrap();
    assert!(content.contains("Site"));

    let out_json = dir.path().join("out.json");
    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["export", "--format", "json", "--out"])
        .arg(&out_json)
        .assert()
        .success();
    let j: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&out_json).unwrap()).unwrap();
    assert!(!j.as_array().unwrap().is_empty());

    let out_ics = dir.path().join("out.ics");
    ttape()
        .args(["--db"])
        .arg(&db)
        .args(["export", "--format", "ics", "--out"])
        .arg(&out_ics)
        .assert()
        .success();
    let ics = fs::read_to_string(&out_ics).unwrap();
    assert!(ics.contains("BEGIN:VCALENDAR"));

    ttape()
        .args(["serve-shortcut-help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Wayland"))
        .stdout(predicate::str::contains("ttape status"));
}

#[test]
fn concurrency_gui_and_cli_same_db() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("shared.db");

    // Simulate GUI by using the core library directly in this process.
    let db = ticktape_core::db::Database::open(&db_path).unwrap();
    let p = db
        .create_project(&ticktape_core::model::NewProject {
            name: "Shared".into(),
            client: None,
            hourly_rate_cents: None,
            color_tag: "#4FB383".into(),
        })
        .unwrap();

    // CLI starts a timer on the same DB file.
    ttape()
        .args(["--db"])
        .arg(&db_path)
        .args(["start", "Shared", "from-cli"])
        .assert()
        .success();

    // GUI sees the running entry.
    let open = db.open_entry().unwrap();
    assert!(open.is_some());
    let open = open.unwrap();
    assert_eq!(open.project_id, p.id);

    // CLI stops it.
    ttape()
        .args(["--db"])
        .arg(&db_path)
        .args(["stop"])
        .assert()
        .success();

    // GUI sees it closed.
    let open2 = db.open_entry().unwrap();
    assert!(open2.is_none());
    let entries = db.list_entries().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].note, "from-cli");
}

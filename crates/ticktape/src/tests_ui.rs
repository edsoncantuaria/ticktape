use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;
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

        let mut ui = config::test_simulator(app.view());
        assert!(ui.click("PUNCH IN").is_ok());
        for msg in ui.into_messages() {
            let _ = app.update(msg);
        }
        // stop
        app.now += chrono::Duration::minutes(5);
        let mut ui = config::test_simulator(app.view());
        assert!(ui.click("STOP").is_ok());
        for msg in ui.into_messages() {
            let _ = app.update(msg);
        }
        app.refresh();
        let entries = app.db.list_entries().unwrap();
        assert_eq!(entries.len(), 1, "entry should exist in db");
        let mut ui = config::test_simulator(app.view());
        assert!(
            ui.find("No entries today.").is_err(),
            "entry should appear in tape"
        );
    }

    #[test]
    fn idle_banner_with_fake_source() {
        let mut app = test_app();
        app.idle_notice = Some(600);
        let mut ui = config::test_simulator(app.view());
        // should show idle banner text (english default)
        assert!(ui.find("Away time detected").is_ok() || ui.find("Discard idle time").is_ok());
    }

    #[test]
    fn language_switch() {
        let mut app = test_app();
        app.screen = Screen::Settings;
        let mut ui = config::test_simulator(app.view());
        let _ = ui.click("PT-BR");
        for msg in ui.into_messages() {
            let _ = app.update(msg);
        }
        assert_eq!(app.lang, Lang::PtBr);
        app.screen = Screen::Today;
        let mut ui = config::test_simulator(app.view());
        assert!(ui.find("REGISTRAR ENTRADA").is_ok());
    }

    #[test]
    fn keyboard_tab_works() {
        let mut app = test_app();
        let mut ui = config::test_simulator(app.view());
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
                // Fixed fixture time: Fri 2026-12-04 14:00:00 UTC, week Mon 2026-11-30..Sun 2026-12-06.
                app.now = chrono::DateTime::parse_from_rfc3339("2026-12-04T14:00:00Z")
                    .unwrap()
                    .with_timezone(&Utc);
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
                let p2 = app
                    .db
                    .create_project(&NewProject {
                        name: "Backend".into(),
                        client: Some("ACME".into()),
                        hourly_rate_cents: Some(8000),
                        color_tag: "#E0961F".into(),
                    })
                    .unwrap();
                app.selected_project = Some(p.id.0);
                let now = app.now;
                // Distribute across the week so charts make sense.
                let day0 = now - chrono::Duration::days(3);
                let day1 = now - chrono::Duration::days(2);
                let day2 = now - chrono::Duration::days(1);
                let day3 = now - chrono::Duration::hours(2);
                let entries = [
                    (
                        p.id,
                        "Planning",
                        day0,
                        Some(day0 + chrono::Duration::hours(2)),
                        EntryOrigin::Manual,
                    ),
                    (
                        p2.id,
                        "API",
                        day0 + chrono::Duration::hours(3),
                        Some(day0 + chrono::Duration::hours(4) + chrono::Duration::minutes(30)),
                        EntryOrigin::Manual,
                    ),
                    (
                        p.id,
                        "Design",
                        day1,
                        Some(day1 + chrono::Duration::hours(3) + chrono::Duration::minutes(15)),
                        EntryOrigin::Manual,
                    ),
                    (
                        p2.id,
                        "Tests",
                        day2,
                        Some(day2 + chrono::Duration::minutes(45)),
                        EntryOrigin::Manual,
                    ),
                    (
                        p.id,
                        "Review",
                        day3,
                        Some(day3 + chrono::Duration::minutes(30)),
                        EntryOrigin::Manual,
                    ),
                    (
                        p.id,
                        "Docs",
                        day3 + chrono::Duration::minutes(35),
                        None,
                        EntryOrigin::Timer,
                    ),
                ];
                for (pid, note, start, end, origin) in entries {
                    let _ = app.db.insert_entry(&NewEntry {
                        project_id: pid,
                        note: note.into(),
                        start_utc: start,
                        end_utc: end,
                        origin,
                        idle_discarded_secs: 0,
                        idle_marked: false,
                    });
                }
                app.refresh();
                // Today
                app.screen = Screen::Today;
                {
                    let mut ui = config::test_simulator(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    assert!(
                        snapshot
                            .matches_image(base.join(format!("today-{}-{}", lang, theme_name)))
                            .unwrap(),
                        "screenshot mismatch: today-{}-{}",
                        lang,
                        theme_name
                    );
                }
                // Today (minimum window size)
                {
                    let mut ui = config::test_simulator_min(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    assert!(
                        snapshot
                            .matches_image(base.join(format!("today-min-{}-{}", lang, theme_name)))
                            .unwrap(),
                        "screenshot mismatch: today-min-{}-{}",
                        lang,
                        theme_name
                    );
                }
                // Week
                app.screen = Screen::Week;
                {
                    let mut ui = config::test_simulator(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    assert!(
                        snapshot
                            .matches_image(base.join(format!("week-{}-{}", lang, theme_name)))
                            .unwrap(),
                        "screenshot mismatch"
                    );
                }
                // Idle banner (today with idle_notice)
                app.screen = Screen::Today;
                app.idle_notice = Some(600);
                {
                    let mut ui = config::test_simulator(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    assert!(
                        snapshot
                            .matches_image(base.join(format!("idle-{}-{}", lang, theme_name)))
                            .unwrap(),
                        "screenshot mismatch"
                    );
                }
                app.idle_notice = None;

                // Extra screen captures requested for review: EN dark + pt-BR light only.
                let capture_extra = (lang == "en" && theme_name == "dark")
                    || (lang == "pt-BR" && theme_name == "light");
                if capture_extra {
                    let suffix = format!("{}-{}", lang, theme_name);

                    // Projects
                    app.screen = Screen::Projects;
                    {
                        let mut ui = config::test_simulator(app.view());
                        let theme = app.theme();
                        let snapshot = ui.snapshot(&theme).unwrap();
                        assert!(
                            snapshot
                                .matches_image(base.join(format!("projects-{}", suffix)))
                                .unwrap(),
                            "screenshot mismatch"
                        );
                    }

                    // Projects: archive confirmation
                    app.confirm = Some(super::ConfirmState {
                        message: i18n::t(app.lang, i18n::Key::ConfirmArchiveProject).to_string(),
                        action: super::ConfirmAction::ArchiveProject(p.id.0),
                    });
                    {
                        let mut ui = config::test_simulator(app.view());
                        let theme = app.theme();
                        let snapshot = ui.snapshot(&theme).unwrap();
                        assert!(
                            snapshot
                                .matches_image(
                                    base.join(format!("projects-confirm-archive-{}", suffix)),
                                )
                                .unwrap(),
                            "screenshot mismatch"
                        );
                    }
                    app.confirm = None;

                    // Import / Export
                    app.screen = Screen::ImportExport;
                    app.import_preview = Some(ticktape_core::imports::ImportPreview {
                        source: ticktape_core::imports::ImportSource::Toggl,
                        candidates: vec![ticktape_core::imports::ImportCandidate {
                            source: ticktape_core::imports::ImportSource::Toggl,
                            project_name: "Demo".into(),
                            client: None,
                            note: "Imported".into(),
                            start_utc: app.now - chrono::Duration::hours(2),
                            end_utc: Some(app.now - chrono::Duration::hours(1)),
                            duplicate: false,
                        }],
                        duplicate_count: 1,
                        new_projects: vec!["New Client".into()],
                    });
                    {
                        let mut ui = config::test_simulator(app.view());
                        let theme = app.theme();
                        let snapshot = ui.snapshot(&theme).unwrap();
                        assert!(
                            snapshot
                                .matches_image(base.join(format!("import-export-{}", suffix)))
                                .unwrap(),
                            "screenshot mismatch"
                        );
                    }
                    app.import_preview = None;

                    // Settings
                    app.screen = Screen::Settings;
                    {
                        let mut ui = config::test_simulator(app.view());
                        let theme = app.theme();
                        let snapshot = ui.snapshot(&theme).unwrap();
                        assert!(
                            snapshot
                                .matches_image(base.join(format!("settings-{}", suffix)))
                                .unwrap(),
                            "screenshot mismatch"
                        );
                    }

                    // About
                    app.screen = Screen::About;
                    {
                        let mut ui = config::test_simulator(app.view());
                        let theme = app.theme();
                        let snapshot = ui.snapshot(&theme).unwrap();
                        assert!(
                            snapshot
                                .matches_image(base.join(format!("about-{}", suffix)))
                                .unwrap(),
                            "screenshot mismatch"
                        );
                    }

                    // Entry edit
                    app.screen = Screen::Today;
                    let entry_id = app.entries_today.first().map(|e| e.id.0).unwrap_or(1);
                    let proj_id = app.selected_project.unwrap_or(p.id.0);
                    app.entry_edit = Some(super::EntryEditState {
                        id: entry_id,
                        project_id: proj_id,
                        note: "Design".into(),
                        start: "2026-12-04 10:00:00".into(),
                        end: "2026-12-04 10:45:00".into(),
                    });
                    {
                        let mut ui = config::test_simulator(app.view());
                        let theme = app.theme();
                        let snapshot = ui.snapshot(&theme).unwrap();
                        assert!(
                            snapshot
                                .matches_image(base.join(format!("entry-edit-{}", suffix)))
                                .unwrap(),
                            "screenshot mismatch"
                        );
                    }

                    // Confirm delete entry
                    app.confirm = Some(super::ConfirmState {
                        message: i18n::t(app.lang, i18n::Key::ConfirmDeleteEntry).to_string(),
                        action: super::ConfirmAction::DeleteEntry(entry_id),
                    });
                    {
                        let mut ui = config::test_simulator(app.view());
                        let theme = app.theme();
                        let snapshot = ui.snapshot(&theme).unwrap();
                        assert!(
                            snapshot
                                .matches_image(
                                    base.join(format!("entry-confirm-delete-{}", suffix))
                                )
                                .unwrap(),
                            "screenshot mismatch"
                        );
                    }
                    app.confirm = None;
                    app.entry_edit = None;
                }
            }
        }
    }
}
#[test]
fn no_blue_in_screenshots() {
    use std::fs::File;
    let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/screenshots");
    let mut files: Vec<String> = std::fs::read_dir(&base)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with("-tiny-skia.png"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no screenshots found in {:?}", base);
    for fname in files {
        let path = base.join(&fname);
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

#[test]
fn demo_tag_colors_are_not_blue_indigo() {
    fn is_blue_indigo(hex: &str) -> bool {
        let s = hex.trim().trim_start_matches('#');
        if s.len() != 6 {
            return false;
        }
        let r = u8::from_str_radix(&s[0..2], 16).unwrap() as f32 / 255.0;
        let g = u8::from_str_radix(&s[2..4], 16).unwrap() as f32 / 255.0;
        let b = u8::from_str_radix(&s[4..6], 16).unwrap() as f32 / 255.0;
        let maxc = r.max(g).max(b);
        let minc = r.min(g).min(b);
        let delta = maxc - minc;
        if delta < 0.01 {
            return false;
        }
        let lightness = (maxc + minc) / 2.0;
        let sat = delta / (1.0 - (2.0_f32 * lightness - 1.0).abs());
        if sat <= 0.35 {
            return false;
        }
        let hue = if (maxc - r).abs() < 1e-6 {
            60.0 * ((g - b) / delta % 6.0)
        } else if (maxc - g).abs() < 1e-6 {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };
        let hue = if hue < 0.0 { hue + 360.0 } else { hue };
        (200.0..=270.0).contains(&hue)
    }
    // Demo/screenshot tags must not be blue/indigo.
    for tag in ["#4FB383", "#E0961F"] {
        assert!(!is_blue_indigo(tag), "tag {tag} is blue/indigo");
    }
}

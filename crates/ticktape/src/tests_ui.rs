use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;
    use ticktape_core::idle::FakeIdleSource;

    pub(super) fn test_app() -> App {
        let db = Database::open_in_memory().unwrap();
        let settings = db.load_settings().unwrap_or_default();
        let lang = Lang::parse(&settings.language).unwrap_or(Lang::En);
        let projects = db.list_projects(true).unwrap_or_default();
        let idle_limit_text = settings.idle_limit_minutes.to_string();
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
            idle_limit_text,
        };
        app.refresh();
        app
    }

    #[test]
    fn punch_in_stop_appears_in_tape() {
        let mut app = tests::test_app();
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
        let mut app = tests::test_app();
        app.idle_notice = Some(600);
        let mut ui = config::test_simulator(app.view());
        // should show idle banner text (english default)
        assert!(ui.find("Away time detected").is_ok() || ui.find("Discard idle time").is_ok());
    }

    #[test]
    fn language_switch() {
        let mut app = tests::test_app();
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
        let mut app = tests::test_app();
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
                let mut app = tests::test_app();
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
                        client: Some("AcmeCo".into()),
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

                // Capture all secondary screens for all languages/themes.
                {
                    let capture_extra = true;
                    let _ = capture_extra;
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
                        new_projects: vec!["Acme Extra".into()],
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
                        error: None,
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

/// Source of every screen module, for tests that scan view code for forbidden patterns.
fn view_sources() -> String {
    [
        include_str!("view/mod.rs"),
        include_str!("view/today.rs"),
        include_str!("view/week.rs"),
        include_str!("view/projects.rs"),
        include_str!("view/import_export.rs"),
        include_str!("view/settings.rs"),
        include_str!("view/about.rs"),
    ]
    .concat()
}

#[test]
fn view_has_no_bracketed_selected_state() {
    let sources = view_sources();
    let src = sources.as_str();
    assert!(
        !src.contains("format!(\"[{}]\"") && !src.contains("format!(\"["),
        "view must not render selected state as bracketed text"
    );
}

#[test]
fn segmented_active_differs_from_inactive() {
    use iced::widget::button::Status as ButtonStatus;
    let kind = crate::theme::AppThemeKind::Dark;
    let active = crate::theme::button_segmented(kind, true);
    let inactive = crate::theme::button_segmented(kind, false);
    let theme = crate::theme::build_theme(kind);
    let a = active(&theme, ButtonStatus::Active);
    let b = inactive(&theme, ButtonStatus::Active);
    assert_ne!(
        format!("{:?}", a.background),
        format!("{:?}", b.background),
        "active segmented item must have different background than inactive"
    );
    assert_ne!(
        format!("{:?}", a.text_color),
        format!("{:?}", b.text_color),
        "active segmented item must have different text color than inactive"
    );
}

#[test]
fn vermilion_only_in_punch_or_danger_button_styles() {
    let src = include_str!("theme.rs");
    let mut i = 0;
    while i < src.len() {
        if let Some(pos) = src[i..].find("pub fn button_") {
            let start = i + pos;
            let name_end = src[start + 7..].find('(').unwrap() + start + 7;
            let name = &src[start + 7..name_end];
            let brace = src[start..].find('{').unwrap() + start;
            let mut depth = 0usize;
            let mut end = brace;
            for (j, ch) in src[brace..].char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = brace + j;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let block = &src[start..=end];
            let allowed = name == "button_punch" || name == "button_danger";
            if !allowed {
                assert!(
                    !block.contains("vermilion"),
                    "button style {name} must not use vermilion (only punch/danger allowed)"
                );
            }
            i = end + 1;
        } else {
            break;
        }
    }
    assert!(src.contains("pub fn button_punch"));
    assert!(src.contains("pub fn button_danger"));
}

#[test]
fn input_helpers_define_font_explicitly() {
    let sources = view_sources();
    let src = sources.as_str();
    assert!(src.contains("fn mono_input"));
    assert!(src.contains("fn sans_input"));
    let mut count = 0usize;
    for line in src.lines() {
        let t = line.trim();
        if t.contains("text_input(")
            && !t.starts_with("fn mono_input")
            && !t.starts_with("fn sans_input")
        {
            if t == "text_input(placeholder, value).font(FONT_MONO)"
                || t == "text_input(placeholder, value).font(FONT_SANS)"
            {
                continue;
            }
            count += 1;
        }
    }
    assert_eq!(
        count, 0,
        "raw text_input() calls found outside helpers: {count}"
    );
}

#[test]
fn view_has_no_alphabetic_literals_in_text_or_placeholder() {
    let sources = view_sources();
    let src = sources.as_str();
    let mut bad: Vec<String> = Vec::new();
    let b = src.as_bytes();
    let mut i = 0usize;
    while i + 5 < b.len() {
        if src[i..].starts_with("txt(\"") {
            let start = i + 5;
            let mut j = start;
            while j < b.len() && b[j] != b'"' {
                if b[j] == b'\\' {
                    j += 1;
                }
                j += 1;
            }
            let lit = &src[start..j.min(src.len())];
            let has_alpha = lit.chars().any(|c| c.is_alphabetic());
            let allow = lit.is_empty()
                || !has_alpha
                || lit == "HH:MM"
                || lit == "CSV"
                || lit == "JSON"
                || lit == "ICS";
            if has_alpha && !allow {
                bad.push(lit.to_string());
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    assert!(
        bad.is_empty(),
        "alphabetic literals passed to txt() in view: {bad:?}"
    );
    let mut bad_ph: Vec<String> = Vec::new();
    for call in ["mono_input(\"", "sans_input(\""] {
        let mut pos = 0usize;
        while let Some(p) = src[pos..].find(call) {
            let start = pos + p + call.len();
            let mut j = start;
            while j < b.len() && b[j] != b'"' {
                if b[j] == b'\\' {
                    j += 1;
                }
                j += 1;
            }
            let lit = &src[start..j.min(src.len())];
            let has_alpha = lit.chars().any(|c| c.is_alphabetic());
            let allow = !has_alpha || lit == "HH:MM";
            if has_alpha && !allow {
                bad_ph.push(lit.to_string());
            }
            pos = j + 1;
        }
    }
    assert!(
        bad_ph.is_empty(),
        "alphabetic placeholder literals in input helpers: {bad_ph:?}"
    );
}

#[test]
fn no_english_ui_words_in_ptbr_and_es_screens() {
    let forbidden = [
        "Import", "Export", "Preview", "Apply", "From", "To", "Format", "Client", "New", "Save",
        "Cancel", "Delete", "Project", "Settings", "About", "Week", "Today",
    ];
    for lang in ["pt-BR", "es"] {
        let mut app = tests::test_app();
        app.now = chrono::DateTime::parse_from_rfc3339("2026-12-04T14:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        app.settings.language = lang.to_string();
        app.lang = Lang::parse(lang).unwrap();
        let p = app
            .db
            .create_project(&NewProject {
                name: "Demo".into(),
                client: Some("AcmeCo".into()),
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
        for (pid, note, start, end, origin) in [
            (
                p.id,
                "Planning",
                now - chrono::Duration::hours(3),
                Some(now - chrono::Duration::hours(2)),
                EntryOrigin::Manual,
            ),
            (
                p2.id,
                "API",
                now - chrono::Duration::hours(2),
                None,
                EntryOrigin::Timer,
            ),
        ] {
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
            new_projects: vec!["Acme Extra".into()],
        });
        let screens: Vec<(&str, Screen)> = vec![
            ("today", Screen::Today),
            ("week", Screen::Week),
            ("projects", Screen::Projects),
            ("import", Screen::ImportExport),
            ("settings", Screen::Settings),
            ("about", Screen::About),
        ];
        for (name, screen) in screens {
            app.screen = screen;
            if name == "today" {
                if let Some(e) = app.entries_today.first() {
                    app.entry_edit = Some(super::EntryEditState {
                        id: e.id.0,
                        project_id: e.project_id.0,
                        note: e.note.clone(),
                        start: "2026-12-04 10:00:00".into(),
                        end: "2026-12-04 10:45:00".into(),
                        error: Some(app.tr(Key::EndBeforeStart).to_string()),
                    });
                }
            } else {
                app.entry_edit = None;
            }
            let mut ui = config::test_simulator(app.view());
            for word in &forbidden {
                if ui.find(*word).is_ok() {
                    // Word-boundary exemption: localized words that contain the English token.
                    let dominated = match *word {
                        "Import" => {
                            ui.find(app.tr(Key::ImportExport)).is_ok()
                                || ui.find(app.tr(Key::Import)).is_ok()
                        }
                        "Export" => {
                            ui.find(app.tr(Key::ImportExport)).is_ok()
                                || ui.find(app.tr(Key::Export)).is_ok()
                        }
                        "Format" => ui.find(app.tr(Key::Format)).is_ok(),
                        "Client" => ui.find(app.tr(Key::Client)).is_ok(),
                        _ => false,
                    };
                    if !dominated {
                        panic!("English UI word '{word}' found on screen '{name}' in lang {lang}");
                    }
                }
            }
        }
    }
}

#[test]
fn entry_edit_has_inline_validation_and_labels() {
    let mut app = tests::test_app();
    let p = app
        .db
        .create_project(&NewProject {
            name: "Demo".into(),
            client: None,
            hourly_rate_cents: None,
            color_tag: "#4FB383".into(),
        })
        .unwrap();
    let now = Utc::now();
    let e = app
        .db
        .insert_entry(&NewEntry {
            project_id: p.id,
            note: "t".into(),
            start_utc: now - chrono::Duration::hours(1),
            end_utc: Some(now),
            origin: EntryOrigin::Manual,
            idle_discarded_secs: 0,
            idle_marked: false,
        })
        .unwrap();
    app.refresh();
    app.do_entry_edit(e.id.0);
    if let Some(edit) = &mut app.entry_edit {
        edit.start = "2026-12-04 10:00:00".into();
        edit.end = "2026-12-04 09:00:00".into();
    }
    app.do_entry_save();
    let err = app.entry_edit.as_ref().and_then(|e| e.error.clone());
    assert!(err.is_some(), "end before start must set inline error");
    let err = err.unwrap();
    assert!(err != "expected YYYY-MM-DD HH:MM:SS");

    app.settings.language = "pt-BR".into();
    app.lang = Lang::PtBr;
    let mut ui = config::test_simulator(app.view());
    assert!(
        ui.find("INÍCIO").is_ok() || ui.find("FIM").is_ok(),
        "entry edit must show localized labels"
    );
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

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
                    let mut ui = config::test_simulator(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    snapshot
                        .matches_image(base.join(format!("today-{}-{}", lang, theme_name)))
                        .unwrap();
                }
                // Today (minimum window size)
                {
                    let mut ui = config::test_simulator_min(app.view());
                    let theme = app.theme();
                    let snapshot = ui.snapshot(&theme).unwrap();
                    snapshot
                        .matches_image(base.join(format!("today-min-{}-{}", lang, theme_name)))
                        .unwrap();
                }
                // Week
                app.screen = Screen::Week;
                {
                    let mut ui = config::test_simulator(app.view());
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
                    let mut ui = config::test_simulator(app.view());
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

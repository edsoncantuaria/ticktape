# Decisions

## Reference projects (issue #61)

| Reference | What I mirrored | Where | Divergence |
| --- | --- | --- | --- |
| iced examples | One module per screen, view code separated from state and update | `crates/ticktape/src/view/*.rs`, `update.rs` | Screens are `impl App` blocks, not separate widgets: they all read the same app state |
| cargo-dist / ripgrep | Workspace with a core library, a thin GUI and a thin CLI | `crates/ticktape-core`, `ticktape`, `ticktape-cli` | No dist tooling yet: releases are built by hand |
| egui demo | Translations as exhaustive tables per language | `crates/ticktape-core/src/i18n/{en,pt_br,es}.rs` | `Key` is a Rust enum, so a missing translation does not compile |

## Clean-code pass (2026-12-05, no behavior change)

Suite stayed at 41 passing tests and clippy `-D warnings` stayed clean after every step.

| File before | Lines | After | Largest piece |
| --- | --- | --- | --- |
| `crates/ticktape/src/view.rs` | 1271 | `view/{mod,today,week,projects,import_export,settings,about}.rs` | 380 (`view/mod.rs`) |
| `crates/ticktape/src/main.rs` | 748 | `main.rs` + `actions/{timer,records,transfer}.rs` | 339 (`main.rs`) |
| `crates/ticktape-core/src/i18n.rs` | 921 | `i18n/{mod,key,format,en,pt_br,es}.rs` | 254 (`key.rs`) |
| `crates/ticktape-core/src/db.rs` | 662 | `db/{mod,projects,entries,idle,settings}.rs` | 249 (`entries.rs`) |
| `crates/ticktape-cli/src/main.rs` | 416 | `main.rs` + `commands/{timer,report,transfer,shortcut}.rs` | 130 (`main.rs`) |

Source-scanning UI tests (`tests_ui.rs`) now read every `view/*.rs` through one helper.

## Still open

- `theme.rs` (448), `view/mod.rs` (380), `imports.rs` (342) and `main.rs` (339) are over 300 lines.
- Several view functions are longer than 40 lines (`view_today`, `view_week`); splitting them into row/header helpers is the next step.
- `println!` in the CLI is its real output, not debug logging; `unwrap`/`expect` counted by the meter are in tests.

## Product choices

- Idle detection never fakes precision: if no backend works the UI says so and offers manual pause.
- Rounding is applied to reports and exports only; stored time is exact.
- No network access at all: no account, sync or telemetry.

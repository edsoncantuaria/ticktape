# Ticktape

English · [Português](README.pt-BR.md) · [Español](README.es.md)

Local-first desktop time tracker for freelancers and small teams.

Ticktape is a native desktop app (Rust + iced) with a companion CLI (`ttape`). It tracks projects and time entries locally in SQLite. No account, no cloud sync, no telemetry.

> Ticktape is not a legal timekeeping or labor-compliance system.

## Quickstart

Expected output:

```console
$ ttape start "Acme redesign" "wireframes"
started	1	Acme redesign	2026-12-05T15:24:42.965392149+00:00
$ ttape status
running	1	Acme redesign	2026-12-05 15:24:42	00:00:00
$ ttape stop
stopped	1	00:00:00
```

## What it validates

- A single running timer: starting another one is refused, and manual entries cannot overlap.
- Import (Toggl, Clockify) shows a preview and detects duplicates before anything is written.
- Rounding applies to reports and exports only, never to stored time.
- Idle detection reports "unavailable" when no backend works instead of faking precision.
- Core logic has 41 automated tests across the workspace, including UI snapshot tests in the three languages and both themes.

## Features

- One running timer at a time (punch in / stop)
- Projects (client, hourly rate, color tag, archive)
- Manual entry edit with overlap protection
- Idle detection (Windows / X11 / GNOME Mutter) with explicit fallback to manual pause
- Day and week reports (hours by day/project, billable amount)
- Export: CSV, JSON, ICS, invoice JSON
- Import: Toggl and Clockify CSV (preview + duplicate detection)
- Local SQLite database (WAL) shared by GUI and CLI
- UI languages: English, Portuguese (Brazil), Spanish
- Dark theme by default, optional light theme

## Build

Requirements: Rust 1.88+ (edition 2024). On Linux, X11/Wayland development libraries required by iced/winit may be needed.

```bash
cargo build --release -p ticktape -p ticktape-cli
```

Binaries:
- `target/release/ticktape` (GUI)
- `target/release/ttape` (CLI)

## CLI

```bash
ttape start "Project name" "optional note"
ttape stop
ttape status
ttape today
ttape week
ttape export --format csv --from 2026-01-01 --to 2026-01-31 --out report.csv
ttape import toggl.csv --apply
ttape serve-shortcut-help
```

`ttape status` exits with code 0 when running, 1 when stopped.

## Global shortcut

Ticktape does not register a portable global hotkey inside the app (Wayland limitation). Use your desktop environment to bind a shortcut to `ttape`. Run:

```bash
ttape serve-shortcut-help
```

## Idle detection (honest)

- Windows: `GetLastInputInfo` (user input idle time).
- Linux X11: XScreenSaver extension.
- Linux Wayland/GNOME: `org.gnome.Mutter.IdleMonitor` over D-Bus.
- If no backend works, Ticktape shows: "Idle detection unavailable in this environment: use manual pause." No fake precision.

Ticktape never captures screenshots, key presses, window titles, or content.

## Data

Default database:
- Linux: `~/.local/share/ticktape/ticktape.db` (or `$XDG_DATA_HOME/ticktape/ticktape.db`)
- Windows: `%APPDATA%\ticktape\ticktape.db`

## How to test
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

MIT. See `LICENSE`, `LEGAL.md`, and `THIRD_PARTY.md`.

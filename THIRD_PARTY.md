# Third-party notices

## Fonts (embedded)

- **JetBrains Mono** (Regular, Bold) — Copyright JetBrains.
  License: SIL Open Font License 1.1 (OFL-1.1).
  Source: https://github.com/JetBrains/JetBrainsMono

- **Space Grotesk** (Regular, Bold) — Copyright Florian Karsten.
  License: SIL Open Font License 1.1 (OFL-1.1).
  Source: https://fonts.google.com/specimen/Space+Grotesk

- **Inter** (Regular, Medium) — Copyright Rasmus Andersson.
  License: SIL Open Font License 1.1 (OFL-1.1).
  Source: https://github.com/rsms/inter

The full OFL 1.1 text is available at: https://scripts.sil.org/OFL

## Rust crates (main dependencies)

This project depends on crates from crates.io. Main direct dependencies include:

- `iced` (MIT) — GUI framework
- `iced_test` (MIT) — GUI testing
- `rusqlite` (MIT) — SQLite bindings (bundled SQLite)
- `chrono` (MIT/Apache-2.0) — date/time
- `chrono-tz` (MIT/Apache-2.0) — IANA time zones
- `serde` / `serde_json` (MIT/Apache-2.0) — serialization
- `csv` (Unlicense/MIT) — CSV export/import
- `clap` (MIT/Apache-2.0) — CLI parsing
- `thiserror` (MIT/Apache-2.0) — error types
- `x11rb` (MIT/Apache-2.0) — X11 idle detection (Linux)
- `zbus` (MIT) — D-Bus idle detection (Linux/GNOME)
- `windows-sys` (MIT/Apache-2.0) — Windows idle detection

For the full dependency tree and licenses, run:

```bash
cargo tree
cargo metadata --format-version 1
```

Packagers should audit the full resolved dependency set for their distribution.

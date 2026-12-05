# Contributing

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Rules: business logic lives in `ticktape-core` and is tested there; the GUI and CLI only call it. Every UI string needs English, Portuguese and Spanish. Keep new files under 300 lines and functions under 40. UI changes need updated screenshots (`docs/screenshots`) in both themes.

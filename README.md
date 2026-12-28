# Kiro 記録

[![CI](https://github.com/Simdrom/kiro/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/Simdrom/kiro/actions/workflows/ci.yml)
[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-orange?logo=rust)](Cargo.toml)
![Windows](https://img.shields.io/badge/platform-Windows-0078D4)

*Kiro* (記録, shortened from *kiroku* — record or log) is an ultra-lightweight
background game playtime tracker for Windows, written in pure safe Rust.

It is the sister app to **[Kuro 黒](https://github.com/Simdrom/kuro)**, sharing
its visual design system, typography, icon set, themes, accessibility contrast
guarantees, and CI/CD quality gates.

## Highlights

- **Ultra-lightweight background tracking.** A single native Rust binary with
  SQLite (`bundled`), no Electron, no WebView, and no window hooks. Polls only
  running executable names/paths every few seconds (`2–60s` configurable).
- **Runs in the system tray.** Close-to-tray, `--hidden` startup flag, single
  instance guard, pause/resume, and live playing indicator right in the tray.
- **Automatic launcher detection.** Recognizes games installed in Steam, Epic
  Games, GOG Galaxy, Xbox Games, Battle.net, Riot Games, Ubisoft, EA, itch.io,
  plus popular standalone titles — while ignoring launchers, crash reporters,
  anti-cheat helpers, and redistributables.
- **Custom rules & manual games.** Override display names, launchers, and
  categories for any `.exe`, or ignore specific executables.
- **Modern visual charts.**
  - Live **Now Playing** banner with ticking timer
  - Daily playtime column chart (`7d` / `30d` / `90d`) with hover tooltips
  - `7 × 24` **weekly activity heatmap** (day × hour)
  - Day-of-week & hour-of-day distributions
  - Session length histogram
  - Launcher **donut chart**, category & status breakdowns
- **Rich library & session tables.** Cards and Table layouts, status chips with
  counts, search, launcher/period/sort filters, pinning, hiding, notes, scores,
  manual session logging, and JSON/CSV export & backup.
- **Kuro sister aesthetic.** System, Light, Dark, and pure Black themes, 9 accent
  colors, Compact/Normal/Spacious density, Rounded/Square corners, High contrast,
  5 app icon schemes, and `Ctrl+K` command palette.

## Project structure

```text
kiro/
├─ crates/
│  ├─ core/ (kiro-core)    Domain model, launcher detection, filters, stats & SQLite store
│  └─ app/  (kiro-app)     Native egui UI, background tracker thread & Windows tray
├─ .github/workflows/      CI (fmt, clippy, tests, MSRV, release, cargo-deny, lint) & Release
├─ deny.toml · clippy.toml · rustfmt.toml · cliff.toml · about.toml
└─ LICENSE-MIT · LICENSE-APACHE
```

## Run from source

```powershell
cargo run --release -p kiro-app
```

Start minimized to the system tray:

```powershell
kiro.exe --hidden
```

## Quality checks

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`unsafe` code is forbidden across the entire workspace.

## License

Dual-licensed under MIT OR Apache-2.0. Phosphor icons are licensed under MIT
(`crates/app/assets/fonts/PHOSPHOR-LICENSE.txt`).

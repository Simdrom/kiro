# Kiro 記録

[![CI](https://github.com/Simdrom/kiro/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/Simdrom/kiro/actions/workflows/ci.yml?query=branch%3Adevelop)
[![Release](https://github.com/Simdrom/kiro/actions/workflows/release.yml/badge.svg)](https://github.com/Simdrom/kiro/releases/latest)
[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-orange?logo=rust)](Cargo.toml)
![Windows](https://img.shields.io/badge/platform-Windows-0078D4)

*Kiro* (記録, shortened from *kiroku* — record or log) is an ultra-lightweight
background game playtime tracker for Windows, written in pure safe Rust.

It is the sister app to **[Kuro 黒](https://github.com/Simdrom/kuro)**, sharing
its visual design system, typography, icon set, themes, accessibility contrast
guarantees, installer style, translations, and CI/CD quality gates.

**[Download](https://github.com/Simdrom/kiro/releases/latest)** ·
**[Security](SECURITY.md)**

## Contents

- [Highlights](#highlights)
- [New since 0.1](#new-since-01)
- [A tour of Kiro](#a-tour-of-kiro)
- [Install](#install)
- [Run from source](#run-from-source)
- [Project structure](#project-structure) · [Security](#security) · [Tests](#tests) ·
  [Branches and releases](#branches-and-releases)

## Highlights

- **Ultra-lightweight background tracking.** A single native Rust binary with
  SQLite (`bundled`), no Electron, no WebView, and no window hooks or overlays.
  Polls only running executable names and paths every few seconds (`2–60s`
  configurable).
- **Lives in the system tray.** Close-to-tray, `--hidden` startup flag, single
  instance guard via local socket, pause/resume toggle, and a live playing
  status right in the tray menu.
- **Automatic launcher detection.** Recognizes games installed in Steam, Epic
  Games, GOG Galaxy, Xbox Games, Battle.net, Riot Games, Ubisoft, EA, itch.io,
  and popular standalone titles — while ignoring launchers, crash reporters,
  anti-cheat helpers, and redistributables.
- **Custom rules & manual games.** Override display names, launchers, and
  categories for any `.exe`, ignore specific executables, or add games and
  manual sessions yourself.
- **Modern visual analytics.** Live **Now Playing** banner with ticking timer,
  daily playtime column chart (`7d` / `30d` / `90d`), `7 × 24` weekly activity
  heatmap (day × hour), day-of-week and hour-of-day distributions, session
  length histogram, launcher donut chart, and category/status breakdowns.
- **Rich library & session log.** Cards and Table layouts, status chips, search,
  launcher/category/period/sort filters aligned to local calendar days, pinning,
  hiding, notes, scores, and JSON/CSV backup & export.
- **Kuro sister aesthetic.** System, Light, Dark, and pure Black themes, 9
  accent colors (including Windows system accent), Compact/Normal/Spacious
  density, Rounded/Square corners, Higher contrast, animations toggle, 24-/12-hour
  clock, 5 app icon schemes, and a `Ctrl+K` command palette.
- **Seven languages & automatic updates.** Available in English, Spanish,
  French, German, Italian, Norwegian Bokmål, and Korean. Ships with a Windows
  installer and in-app updates verified with SHA-256 checksums.
- **Local and private.** No account, no analytics, no ads. Everything stays in
  a single SQLite database in `%LOCALAPPDATA%\Kiro`.

## New since 0.1

`develop` is currently on **0.4.0**; the highlights added since **0.1.0** are:

| Version | Feature | What it does |
| --- | --- | --- |
| 0.4.0 *(in dev)* | Local-day period filters | Aligns `Today`, `7 days`, `30 days`, `90 days`, and `This year` cutoffs and overview totals to local calendar days |
| 0.3.0 | Category selector | Pick a game's category from a dropdown of genres and existing categories, or enter a custom one, right in the game detail view |
| 0.3.0 | Consistent spacing | Uniform right-side spacing across all views so content no longer sits against the scrollbar |
| 0.2.0 | Installer & auto-updates | Windows setup (`kiro-setup.exe`), in-app update check with SHA-256 verification, and release notes in 7 languages |
| 0.2.0 | 7-language interface | Interface translated into English, Spanish, French, German, Italian, Norwegian Bokmål, and Korean |

## A tour of Kiro

### Dashboard

The **Dashboard** opens with a live **Now Playing** banner whenever a tracked
game is running, plus an overview of your playtime today, this week, this month,
and all time, along with streaks, average session length, and longest session.
Below it sits the daily playtime column chart (`7d` / `30d` / `90d`) with hover
tooltips.

### Library

**Library** groups your games by status (**Playing**, **Completed**, **Paused**,
**Backlog**, **Dropped**). Search by title, executable, category, or launcher;
filter by status, launcher, category, period, minimum duration, or hidden items;
and sort by playtime, last played, title, sessions, average session, or score.
Pinned games always stay at the top. Switch between **Cards** and **Table**
layouts at any time.

### Game detail

Click any game to open its detail view: edit its title, launcher, status,
category (choosing from a dropdown of genres and existing categories or typing a
custom one), score, and notes; pin or hide it; inspect its executable path and
statistics; log a manual session; or delete the game and its sessions.

### Sessions

**Sessions** shows a chronological log of recorded play sessions, filterable by
search query, game, launcher, local-day period, and minimum length. Delete
individual sessions if needed.

### Analytics

**Analytics** goes deeper into your habits with:

- A `7 × 24` **weekly activity heatmap** (day × hour)
- Day-of-week and hour-of-day playtime distributions
- A **session length histogram** (`<15m`, `15-30m`, `30-60m`, `1-2h`, `2-4h`, `4h+`)
- Launcher, category, and status breakdowns

### Command palette

Press **Ctrl+K** to jump quickly to any screen, game, or action (such as pausing
or resuming tracking) without leaving the keyboard. Press **Esc** to close it.

### Narrow window & system tray

A wide window displays a `212 px` left sidebar; below `700 px` wide it switches
to a bottom navigation bar so Kiro stays usable snapped to a corner of the
screen.

Closing the window hides Kiro to the system tray (when **Keep running in system
tray when closed** is enabled). From the tray menu you can see whether Kiro is
idle, paused, or actively playing a game, open the window, pause/resume
tracking, or quit.

### Settings & customization

Settings are grouped into Kuro-style cards:

- **Appearance** — language (System or one of 7 languages), theme (`System`,
  `Light`, `Dark`, `Black`), accent color (`System`, `Blue`, `Amber`, `Green`,
  `Teal`, `Indigo`, `Purple`, `Pink`, `Red`), density (`Compact`, `Normal`,
  `Spacious`), corners (`Rounded`, `Square`), app icon (`Ink`, `Night`, `Leaf`,
  `Candy`, `Mono`), higher contrast, animations, and 24-hour clock.
- **Background tracking** — pause/resume, auto-detection in launcher libraries,
  close to tray, start minimized to tray, scan interval (`2–60s`), and minimum
  session length.
- **Ignored executables & Custom game rules** — block specific `.exe` files or
  override their displayed title, launcher, and category.
- **Data & backup** — view database size, export/import JSON backups, and
  export games or sessions to CSV.
- **About** — version, license, repository link, **Check for updates**,
  automatic daily check toggle, **Install now** (with SHA-256 verification), and
  **Skip this version**.

## Install

Download `kiro-<version>-windows-x64-setup.exe` from
[Releases](https://github.com/Simdrom/kiro/releases/latest). It installs for
your user only, without administrator rights, into
`%LOCALAPPDATA%\Programs\Kiro`. The `.zip` holds the same program without an
installer.

The setup inspects what is on your computer and offers the one action that fits:

| Installed | Button | What it does |
| --- | --- | --- |
| None | **Install** | Installs Kiro with a Start menu shortcut and an optional desktop shortcut |
| Older | **Update to X** | Lists what is new since the installed version, closes Kiro, and replaces it |
| The same | **Reinstall** | Writes the program again to repair the installation |
| Newer | **Go back to X** | Installs this older version if it can still read your database schema; otherwise refuses without changing anything |

Your database and settings in `%LOCALAPPDATA%\Kiro` are kept in every case.
When uninstalling (from the setup or Windows **Settings › Apps**), your data
stays unless you tick the option to delete it.

The files are not signed, so Windows SmartScreen may warn that the publisher is
unknown. Compare the download with `SHA256SUMS` from the same release:

```powershell
Get-FileHash .\kiro-0.3.0-windows-x64-setup.exe -Algorithm SHA256
```

The setup writes a log to `%TEMP%\Kiro-Setup.log`.

For scripts, the setup accepts:

| Switch | Effect |
| --- | --- |
| `/S` | Silent mode (no window) |
| `/uninstall` | Uninstalls Kiro |
| `/purge` | With `/uninstall`, also deletes data and settings |
| `/desktop=yes` or `/desktop=no` | Controls creation of a desktop shortcut |
| `/downgrade` | Lets silent mode go back to an older version |
| `/launch` | Silent mode: opens Kiro afterwards (or the old copy if it failed) |
| `/update` | Used by Kiro's in-app updater: shows progress window, then relaunches Kiro |

Silent mode exits with code `1` if it refused or failed.

## Run from source

```powershell
cargo run --release -p kiro-app
```

Needs stable Rust with the MSVC toolchain. Start minimized to the system tray:

```powershell
kiro.exe --hidden
```

Debug builds include a console so you can read logs via `RUST_LOG`:

```powershell
$env:RUST_LOG = "kiro=info"; cargo run -p kiro-app
```

To build the installer (`kiro-setup.exe`) with the app embedded:

```powershell
cargo build --release --locked -p kiro-app
mkdir out; copy target\release\kiro.exe out
cargo about generate --locked --fail -o out\THIRD-PARTY-LICENSES.html about.hbs
$env:KIRO_PAYLOAD = "$PWD\out"
cargo build --release --locked -p kiro-setup
```

Without `KIRO_PAYLOAD`, `kiro-setup` still builds for checks and tests, but
carries no payload to install.

## Project structure

A Cargo workspace of three crates. Each depends only on those above it so the
domain rules can be tested without a window or Windows tray.

| Crate | Package | What it holds |
| --- | --- | --- |
| `crates/core` | `kiro-core` | Domain model, launcher detection, filters, statistics, settings, and SQLite store. No UI, no network. |
| `crates/app` | `kiro-app` (`kiro.exe`) | Native `egui` interface, background process tracker thread, Windows tray, i18n, and GitHub update checker. |
| `crates/setup` | `kiro-setup` | Windows installer, updater, and uninstaller (`KIRO_PAYLOAD` embedded at build time). |

```text
kiro/
├─ crates/
│  ├─ core/src/
│  │  ├─ lib.rs            Public re-exports
│  │  ├─ model.rs          Game, GameStatus, Launcher, Session, CustomRule, ExportBundle
│  │  ├─ detect.rs         Launcher/standalone detection & ignored helpers
│  │  ├─ filter.rs         GameFilter, SessionFilter, local-day Period cutoffs & SortBy
│  │  ├─ stats.rs          Overview, streaks, daily series, heatmap, histogram & shares
│  │  ├─ settings.rs       Settings, Theme, Tint, Density, Corners & AppIcon
│  │  └─ store.rs          SQLite store (WAL, schema versioning, JSON/CSV export)
│  ├─ app/src/
│  │  ├─ main.rs           Entry point, --hidden flag, single-instance check, tray setup
│  │  ├─ app.rs            App state, routing, Ctrl+K palette, toasts, close-to-tray
│  │  ├─ tracker.rs        Background sysinfo polling thread & session flushing
│  │  ├─ system.rs         Single-instance local socket & Windows tray icon/menu
│  │  ├─ updates.rs        GitHub release checker & SHA-256 verified setup downloader
│  │  ├─ exe_icon.rs       Executable icon extraction cache
│  │  ├─ icon.rs · icons.rs  App icon renderer & Phosphor glyphs
│  │  ├─ theme.rs · widgets.rs · format.rs · i18n.rs
│  │  ├─ strings.txt       UI translations in 7 languages
│  │  └─ ui/               dashboard, library, detail, sessions, analytics, settings
│  └─ setup/src/
│     ├─ main.rs           CLI flags (/S, /uninstall, /purge, /update, /launch…)
│     ├─ engine.rs         Install, update, reinstall, downgrade & uninstall logic
│     ├─ ui.rs · text.rs   Installer window & 7-language strings
│     ├─ notes.rs          Reads whats-new.txt
│     ├─ win.rs            COM shortcuts & process helpers (only crate allowing unsafe)
│     ├─ build.rs          Compresses kiro.exe and licences into the binary
│     └─ whats-new.txt     User-facing changelog in 7 languages
├─ .github/workflows/      CI & Release workflows
├─ .github/rulesets/       Branch & tag ruleset definitions
└─ deny.toml · clippy.toml · rustfmt.toml · cliff.toml · about.toml · about.hbs
```

## Security

- `unsafe` code is **forbidden** in `kiro-core` and `kiro-app`, and denied
  everywhere in `kiro-setup` except Windows COM/Win32 calls in
  `crates/setup/src/win.rs`.
- **No hooks or overlays.** The tracker only inspects running executable names
  and paths via `sysinfo`.
- **No telemetry, no analytics, no accounts.** Your library stays locally in
  `%LOCALAPPDATA%\Kiro\kiro.db`.
- **Safe update checks.** Kiro talks only to `api.github.com` (once a day, can
  be disabled). Downloads are restricted to HTTPS on `github.com`,
  `objects.githubusercontent.com`, and `release-assets.githubusercontent.com`,
  capped at 128 MB, and verified against `SHA256SUMS` before running.
- `cargo deny check` checks advisories, licences, and sources in CI.

See [SECURITY.md](SECURITY.md) for how to report a vulnerability.

## Tests

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Branches and releases

Work happens on `develop`, the default branch. `main` holds what is published
and only moves through a release.

The version is defined in the root `Cargo.toml`, and on `develop` it is always
the next release. To publish it, run **Actions › Release** from `develop` with
*dry run* off. It validates preconditions, runs the full CI, packages the `.zip`,
`kiro-setup.exe`, and `SHA256SUMS`, atomically moves `main` and pushes the tag,
publishes the GitHub release, and bumps `develop` to the next minor version.

`crates/setup/whats-new.txt` holds the user-facing changelog in 7 languages
(`en|es|fr|de|it|nb|ko`). Its first section always matches `Cargo.toml`.

## License

Dual-licensed under MIT OR Apache-2.0. Phosphor icons are licensed under MIT
(`crates/app/assets/fonts/PHOSPHOR-LICENSE.txt`).

# Architecture

## Three crates

Kiro is a Cargo workspace of three crates. Each depends only on those above it so the domain logic can be tested without a GUI or Windows tray.

| Crate | Package | What it holds |
| --- | --- | --- |
| `crates/core` | `kiro-core` | Domain model, launcher detection, filters, statistics, settings, and SQLite store. No UI, no network. |
| `crates/app` | `kiro-app` (`kiro.exe`) | Native `egui` interface, background process tracker thread, Windows tray, i18n, and GitHub update checker. |
| `crates/setup` | `kiro-setup` | Windows installer, updater, and uninstaller (`KIRO_PAYLOAD` embedded at build time). |

```mermaid
flowchart LR
  core[kiro-core] --> app[kiro-app]
  core --> setup[kiro-setup]
```

## How data flows

```mermaid
flowchart LR
  Sys[Running processes] --> Tracker[tracker.rs thread]
  Tracker -- TrackerEvent --> App[app.rs]
  Tray[system.rs tray / IPC] -- SysEvent --> App
  Updates[updates.rs thread] -- Release --> App
  App --> Store[(SQLite kiro.db)]
  Store --> UI[ui/ screens]
```

1. **Background tracking** runs on the `kiro-tracker` thread (`sysinfo`), sending `Active` and `SessionEnded` events over an `mpsc` channel.
2. **Windows integration** (`system.rs`) handles the single-instance local socket and the tray icon/menu, forwarding `SysEvent` messages to the UI loop.
3. **Update checks** (`updates.rs`) run on a background thread and verify downloaded setups with SHA-256 before spawning `/update`.
4. **Persistence** uses a bundled SQLite database in WAL mode with `user_version` schema tracking.

## kiro-core

| File | What it does |
| --- | --- |
| `lib.rs` | Public re-exports |
| `model.rs` | `Game`, `GameStatus`, `Launcher`, `Session`, `CustomRule`, `ExportBundle` |
| `detect.rs` | Launcher and standalone executable detection, ignored helpers/paths |
| `filter.rs` | `GameFilter`, `SessionFilter`, local-day `Period` cutoffs, and `SortBy` |
| `stats.rs` | `Overview`, streaks, `daily_series`, weekday/hour totals, `7 × 24` heatmap, histogram, shares |
| `settings.rs` | `Settings`, `Theme`, `Tint`, `Density`, `Corners`, `AppIcon` |
| `store.rs` | SQLite store (`games`, `sessions`, `custom_rules`, `kv`), WAL mode, `SCHEMA_VERSION`, backup/export |

## kiro-app

| File or folder | What it does |
| --- | --- |
| `main.rs` | Entry point, `--hidden` flag, single-instance guard, tray creation |
| `app.rs` | `App` state, routing, sidebar/bottom bar, `Ctrl+K` palette, toasts, close-to-tray |
| `tracker.rs` | Background `sysinfo` polling loop, config updates, session flushing |
| `system.rs` | Single-instance local socket & Windows tray icon/menu |
| `updates.rs` | GitHub release checker, HTTPS host allowlist, SHA-256 verified setup downloader |
| `exe_icon.rs` | Executable icon extraction cache |
| `icon.rs`, `icons.rs` | App icon renderer (5 schemes) & Phosphor icon glyphs |
| `theme.rs`, `widgets.rs`, `format.rs`, `i18n.rs` | Themes, shared Kuro-style widgets, formatting, 7-language i18n |
| `strings.txt` | All UI translations (`en\|es\|fr\|de\|it\|nb\|ko`) |
| `ui/` | `dashboard`, `library`, `detail`, `sessions`, `analytics`, `settings` |

## kiro-setup

| File | What it does |
| --- | --- |
| `main.rs` | Parses `/S`, `/uninstall`, `/purge`, `/downgrade`, `/launch`, `/update`, `/desktop=yes\|no` |
| `engine.rs` | Install, update, reinstall, downgrade, and uninstall logic; `%TEMP%\Kiro-Setup.log` |
| `ui.rs`, `text.rs` | Installer window and texts in 7 languages |
| `notes.rs` | Reads `whats-new.txt` |
| `win.rs` | Windows COM shortcuts and process helpers (the only file allowing `unsafe`) |
| `build.rs` | Compresses `kiro.exe` and `THIRD-PARTY-LICENSES.html` via `miniz_oxide` |
| `whats-new.txt` | User-facing changelog in 7 languages |

## Where data lives

| What | Where |
| --- | --- |
| SQLite database (`kiro.db`) | `%LOCALAPPDATA%\Kiro` |
| Window geometry (`window.ron`) | `%LOCALAPPDATA%\Kiro` |
| Installed binary | `%LOCALAPPDATA%\Programs\Kiro` |
| Setup log | `%TEMP%\Kiro-Setup.log` |

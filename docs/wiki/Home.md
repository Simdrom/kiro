# Kiro 記録

*Kiro* (記録, shortened from *kiroku* — record or log) is an ultra-lightweight background game playtime tracker for Windows, written in pure safe Rust.

It is the sister app to **[Kuro 黒](https://github.com/Simdrom/kuro)**, sharing its visual design system, typography, icon set, themes, accessibility contrast guarantees, installer style, translations, and CI/CD quality gates.

> Independent project. Not affiliated with Valve/Steam, Epic Games, GOG, Microsoft/Xbox, Blizzard, Riot Games, Ubisoft, EA, or itch.io.

## Using Kiro

| Page | What you will find |
| --- | --- |
| [[Installing and updating]] | Download, the setup's four actions, in-app updates, uninstalling, silent mode |
| [[Getting started]] | First launch, `--hidden` startup, system tray, how tracking begins |
| [[Dashboard and analytics]] | Now Playing banner, overview, streaks, daily chart, heatmap, histograms |
| [[Library and game detail]] | Cards and Table layouts, status chips, filters, pinning, categories, notes, scores |
| [[Sessions and tracking]] | Automatic launcher detection, ignored executables, custom rules, manual sessions |
| [[Settings]] | Every section of Settings, appearance options, data & backups |
| [[Keyboard and tray]] | `Ctrl+K` command palette, `Esc`, tray menu, single-instance guard |
| [[Privacy and security]] | What Kiro stores, what it sends, and how updates are verified |
| [[FAQ and troubleshooting]] | Common questions and what to do when something goes wrong |

## Working on Kiro

| Page | What you will find |
| --- | --- |
| [[Building from source]] | Toolchain, running, debug logs, building the setup |
| [[Architecture]] | The three crates and how the UI, tracker thread and SQLite store connect |
| [[Contributing]] | Branches, commits, the changelog, translations, tests, code rules |
| [[CI and releases]] | Every workflow, the rulesets and how a release is published |

## At a glance

- Ultra-lightweight native Rust binary with bundled SQLite — no Electron, no WebView, no hooks or overlays.
- Automatic detection across Steam, Epic, GOG, Xbox, Battle.net, Riot, Ubisoft, EA, itch.io, and standalone titles.
- Seven languages: English, Spanish, French, German, Italian, Norwegian Bokmål, and Korean.
- Themes: System, Light, Dark, and pure Black, with 9 accent colors and 5 app icon schemes.
- Local and private: no account, no analytics, no ads; data stays in `%LOCALAPPDATA%\Kiro`.

The [README](https://github.com/Simdrom/kiro#readme) has the same tour; [Releases](https://github.com/Simdrom/kiro/releases) has the downloads and what changed in each version.

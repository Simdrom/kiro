# FAQ and troubleshooting

## Questions

**Is Kiro free?** Yes, dual-licensed under MIT OR Apache-2.0, with no ads and no analytics.

**Is it related to Kuro?** Yes. Kiro is the sister app to [Kuro 黒](https://github.com/Simdrom/kuro), sharing its visual design system, themes, icon set, translations, installer, and CI/CD standards.

**Does it work on macOS or Linux?** Kiro is built for Windows: the system tray, installer, and launcher path detection target Windows.

**Does Kiro use overlays or game hooks?** No. It only polls running executable names and paths via `sysinfo` every few seconds (`2–60s`).

**Where is my data?** In `%LOCALAPPDATA%\Kiro\kiro.db` (plus window geometry in `window.ron`). See [[Installing and updating]].

**Can I back up or move my data?** Yes. Use **Settings › Data & backup** to export/import a JSON backup or export games and sessions to CSV.

## Problems

**Windows SmartScreen says the publisher is unknown.** Release binaries are not code-signed. Compare the file's hash against `SHA256SUMS` from the same release before running it.

**A game is not detected automatically.** Add it manually in **Library**, or add a **Custom game rule** in **Settings** mapping its `.exe` filename to the title, launcher, and category.

**A launcher or helper app is being tracked as a game.** Add its `.exe` filename to **Ignored executables** in **Settings**.

**The setup refuses to go back to an older version.** A newer Kiro changed the SQLite schema in a way the older version cannot read. Your data is untouched; stay on the newer version.

**The setup failed.** Check `%TEMP%\Kiro-Setup.log` for step-by-step details.

**In-app update is unavailable.** In-app installation is enabled only for installed copies of Kiro (not loose/portable executables) and when the release includes both the setup executable and `SHA256SUMS`.

**Launching Kiro does not open a new window.** Kiro enforces a single instance and may already be running minimized in the system tray. Check the tray icon or run it again to bring the existing window forward.

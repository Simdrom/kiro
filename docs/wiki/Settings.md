# Settings

Settings are organized into Kuro-style grouped cards:

| Section | What it controls |
| --- | --- |
| **Appearance** | Language (System or 7 languages), theme (`System`, `Light`, `Dark`, `Black`), accent color (`System`, `Blue`, `Amber`, `Green`, `Teal`, `Indigo`, `Purple`, `Pink`, `Red`), density (`Compact`, `Normal`, `Spacious`), corners (`Rounded`, `Square`), app icon (`Ink`, `Night`, `Leaf`, `Candy`, `Mono`), higher contrast, animations, 24-hour clock |
| **Background tracking** | Pause/resume tracking, auto-detect games in launcher libraries, keep running in system tray when closed, start minimized to tray, scan interval (seconds), minimum session length (seconds) |
| **Ignored executables** | List of `.exe` filenames Kiro should never track |
| **Custom game rules** | Per-executable overrides for display title, launcher, and category |
| **Data & backup** | Database size, export/import JSON backup, export games CSV, export sessions CSV |
| **About** | Application name, version, design credit, license, website link, manual **Check for updates**, automatic daily check toggle, **Install now** / **Download**, and **Skip this version** |

All settings are saved immediately to the SQLite `kv` table in `%LOCALAPPDATA%\Kiro\kiro.db`.

When **Language** is set to **System**, Kiro matches your Windows locale and falls back to English if unavailable. Supported languages: English (`en`), Spanish (`es`), French (`fr`), German (`de`), Italian (`it`), Norwegian Bokmål (`nb`), and Korean (`ko`).

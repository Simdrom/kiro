# Sessions and tracking

## How background tracking works

Kiro runs a dedicated background thread (`kiro-tracker`) that polls running processes using `sysinfo`. It reads only executable names and paths — **no window hooks, no overlays, no DLL injection, and no screenshots**.

- **Scan interval:** configurable from `2` to `60` seconds (default `5s`).
- **Minimum session length:** configurable in seconds (default `30s`). Short launches below this threshold are discarded when closed so accidental clicks or launchers do not clutter your history.
- **Shutdown flush:** when Kiro exits, any active session meeting the minimum length is flushed to SQLite.

## Automatic launcher detection

When **Auto-detect games in launcher libraries** is enabled, Kiro classifies running executables from:

- **Steam**
- **Epic Games**
- **GOG Galaxy**
- **Xbox Games**
- **Battle.net**
- **Riot Games**
- **Ubisoft**
- **EA**
- **itch.io**
- **Standalone** (popular known titles outside launcher directories)

Launchers, web helpers, crash reporters, anti-cheat services (e.g., EasyAntiCheat, BattlEye), installers, and redistributables (`_CommonRedist`, `DirectX`, `vcredist`, etc.) are automatically ignored.

## Ignored executables & custom rules

In **Settings**, you can:

- **Ignore** any executable filename (e.g. `launcher.exe`) so Kiro never tracks it.
- **Add custom game rules** mapping an `.exe` filename to your preferred **Display title**, **Launcher**, and **Category**. Custom rules take priority over automatic detection.

## Sessions log

The **Sessions** view lists every recorded session with its game title, launcher, start/end timestamps, and duration. You can filter sessions by search query, game, launcher, local-day period, and minimum duration, and delete individual sessions when needed.

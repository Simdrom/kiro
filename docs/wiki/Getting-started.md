# Getting started

## Your first launch

Kiro needs no account, no login, and no setup wizard. Open Kiro and it starts watching running executables in the background immediately, using a local SQLite database in `%LOCALAPPDATA%\Kiro\kiro.db`.

Whenever you launch a game from a supported launcher (Steam, Epic, GOG, Xbox, Battle.net, Riot, Ubisoft, EA, itch.io) or a recognized standalone executable, Kiro picks it up on the next scan and shows it in the **Now Playing** banner on the Dashboard and in the system tray.

## Starting minimized

To start Kiro straight in the system tray without opening the main window, either:

- turn on **Start minimized to tray** in **Settings › Background tracking**, or
- launch with the `--hidden` flag:

```powershell
kiro.exe --hidden
```

Only one instance of Kiro runs at a time. Launching it a second time simply brings the existing window to the front.

## Adding games manually

If a game lives outside standard launcher folders or is not recognized automatically:

- add it directly from the Library using the add-game form, or
- create a **Custom game rule** in **Settings** to map its `.exe` filename to the title, launcher, and category you want.

## Pausing and resuming

Click **Pause tracking** in the system tray menu, in the **Ctrl+K** command palette, or in **Settings › Background tracking** whenever you want Kiro to stop recording sessions temporarily.

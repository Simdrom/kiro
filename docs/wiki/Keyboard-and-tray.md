# Keyboard and tray

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+K` | Toggle the command palette |
| `Esc` | Close the command palette |

## Command palette

Press `Ctrl+K` from any screen to open the command palette, filter by typing, and jump directly to screens, games, or quick actions (such as pausing/resuming tracking) without using the mouse.

## System tray

When **Keep running in system tray when closed** is enabled, closing Kiro's window hides it to the Windows system tray instead of exiting.

The tray menu shows:

- Live status: **Kiro 記録 · Idle**, **Kiro 記録 · Paused**, or **Playing: \<game\>**
- **Open Kiro** — restores and focuses the window
- **Pause tracking** / **Resume tracking**
- **Quit** — stops the tracker, flushes active sessions meeting the minimum length, and exits

## Single-instance guard

Kiro listens on a local IPC socket (`%TEMP%\kiro-single-instance.sock`). Launching a second instance asks the running instance to show its window and exits immediately.

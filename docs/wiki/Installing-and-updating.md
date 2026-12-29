# Installing and updating

## Download

Download `kiro-<version>-windows-x64-setup.exe` from [Releases](https://github.com/Simdrom/kiro/releases/latest). Each release includes:

| File | What it is |
| --- | --- |
| `kiro-<version>-windows-x64-setup.exe` | The Windows setup, with `kiro.exe` and its licences embedded |
| `kiro-<version>-windows-x64.zip` | The same program without an installer, with `README.md` and licences |
| `SHA256SUMS` | The SHA-256 checksum of each file |

The files are not signed, so Windows SmartScreen may warn that the publisher is unknown. Compare the downloaded file against `SHA256SUMS`:

```powershell
Get-FileHash .\kiro-0.3.0-windows-x64-setup.exe -Algorithm SHA256
```

## What the setup does

The setup installs for your user only, without administrator rights, into `%LOCALAPPDATA%\Programs\Kiro`. It detects what is already installed and offers the one action that fits:

| Installed | Button | What it does |
| --- | --- | --- |
| None | **Install** | Installs Kiro, with a Start menu shortcut and an optional desktop shortcut |
| An older version | **Update to X** | Lists what is new since the installed version, closes Kiro, and replaces it |
| The same version | **Reinstall** | Writes the program again to repair the installation |
| A newer version | **Go back to X** | Installs this older version if it can still read your database schema; otherwise refuses and changes nothing |

Your database and settings are kept in every case. When updating, the setup displays the release notes for every version between the installed one and its own, in your language.

## Where things live

| What | Where |
| --- | --- |
| The program | `%LOCALAPPDATA%\Programs\Kiro` |
| Database (`kiro.db`) and window layout (`window.ron`) | `%LOCALAPPDATA%\Kiro` |
| Setup log | `%TEMP%\Kiro-Setup.log` |

## Uninstalling

Run **Uninstall…** from the setup or Windows **Settings › Apps**. It closes Kiro and removes the program, shortcuts, and registry entries. Your data in `%LOCALAPPDATA%\Kiro` stays unless you tick the option to delete it.

## Silent mode, for scripts

| Switch | Effect |
| --- | --- |
| `/S` | Silent mode (no window) |
| `/uninstall` | Uninstalls Kiro |
| `/purge` | With `/uninstall`, also deletes data and settings |
| `/desktop=yes` or `/desktop=no` | Whether to create a desktop shortcut |
| `/downgrade` | Allows silent mode to go back to an older version (refused otherwise) |
| `/launch` | Silent mode: opens Kiro afterwards (or the old copy if it failed) |
| `/update` | Used by Kiro's in-app updater: shows a progress window, then relaunches Kiro |

Silent mode exits with code `1` when it refused or failed. Details go to `%TEMP%\Kiro-Setup.log`.

## In-app updates

About once a day, Kiro asks GitHub whether a newer release is available (you can also click **Check for updates** in **Settings › About**).

When a newer version is found:

- **Installed copy:** **Install now** downloads the setup into `%TEMP%`, verifies its SHA-256 against `SHA256SUMS`, runs it with `/update`, closes Kiro, replaces it, and reopens automatically.
- **Portable copy:** **Download** opens the release page on GitHub.
- You can also choose **Skip this version**, or disable **Check for new versions** entirely.

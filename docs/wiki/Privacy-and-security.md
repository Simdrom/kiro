# Privacy and security

## In short

- No account, no telemetry, no analytics, and no ads.
- Your game library and sessions live solely on your computer in `%LOCALAPPDATA%\Kiro\kiro.db`.
- No window hooks, no overlays, no DLL injection, and no screenshots.
- The only network request Kiro makes is checking GitHub for a newer release (about once a day, and you can turn it off).

## Who Kiro talks to

| Service | When | What for |
| --- | --- | --- |
| GitHub (`api.github.com`) | About once a day (unless disabled), or when clicking **Check for updates** | Checking `Simdrom/kiro`'s latest release |
| GitHub Releases (`github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`) | Only when you click **Install now** | Downloading `kiro-<version>-windows-x64-setup.exe` and `SHA256SUMS` |

## How Kiro protects you

- **No unsafe code:** `unsafe` is forbidden in `kiro-core` and `kiro-app`, and denied everywhere in `kiro-setup` except `crates/setup/src/win.rs` (needed for Windows COM shortcuts and process inspection).
- **Minimal process inspection:** `kiro-tracker` reads only executable names and paths via `sysinfo`.
- **HTTPS-only verified updates:** downloads must come from the allowed GitHub HTTPS hosts, are capped at 128 MB (`SHA256SUMS` at 64 KB), and the SHA-256 checksum is verified before the installer is executed.
- **Supply chain:** `cargo deny check` verifies advisories, licences, and sources in CI.

## Reporting a vulnerability

Please do not open a public issue. Use [GitHub's private vulnerability reporting](https://github.com/Simdrom/kiro/security/advisories/new). Only the latest release gets security fixes. See [SECURITY.md](https://github.com/Simdrom/kiro/blob/develop/SECURITY.md) for scope and what to include.

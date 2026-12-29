# Building from source

## Requirements

- **Windows** with the **MSVC** toolchain (Visual Studio Build Tools, "Desktop development with C++").
- **Rust stable** via [rustup](https://rustup.rs). `rust-toolchain.toml` selects stable with `rustfmt` and `clippy`. The minimum supported Rust version is defined in the root `Cargo.toml` (`1.95`), and CI verifies it.

## Running

```powershell
cargo run --release -p kiro-app
```

Start minimized to the system tray:

```powershell
kiro.exe --hidden
```

Debug builds (`cargo run -p kiro-app`) include a console so logs can be read using `RUST_LOG`:

```powershell
$env:RUST_LOG = "kiro=info"; cargo run -p kiro-app
```

Release builds are windowed (`windows_subsystem = "windows"`) and have no console.

## Building the setup

`kiro-setup` embeds `kiro.exe` and `THIRD-PARTY-LICENSES.html` compressed at build time from `KIRO_PAYLOAD`:

```powershell
cargo build --release --locked -p kiro-app
mkdir out; copy target\release\kiro.exe out
cargo about generate --locked --fail -o out\THIRD-PARTY-LICENSES.html about.hbs
$env:KIRO_PAYLOAD = "$PWD\out"
cargo build --release --locked -p kiro-setup
```

Without `KIRO_PAYLOAD`, `kiro-setup` still compiles for checks and tests, but carries no payload to install. `cargo about` is installed with `cargo install cargo-about --locked`.

## Release profile

| Setting | Why |
| --- | --- |
| `lto = "thin"`, `codegen-units = 1` | Smaller, faster binary |
| `strip = true` | No debug symbols in published binaries |
| `overflow-checks = true` | Arithmetic overflow fails loudly instead of silently wrapping |
| `[profile.dev.package."*"] opt-level = 2` | Keeps debug UI smooth |

## Checks before a pull request

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

More in [[Contributing]].

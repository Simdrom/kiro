# CI and releases

## Workflows

| Workflow | When | What it does |
| --- | --- | --- |
| **CI** (`ci.yml`) | Every PR; pushes to `develop` (ignoring `.md`, `LICENSE*`, `.gitignore`); weekly on Monday; manually; called by Release | Runs all checks and builds |
| **Release** (`release.yml`) | Manually (`workflow_dispatch`) from `develop` | Checks preconditions, runs CI, packages, tags, publishes, and bumps `develop` |

All GitHub Actions are pinned by commit SHA, default token permissions are read-only, and each job requests only the permissions it needs.

## The CI jobs

| Job | Runner | When | What it checks |
| --- | --- | --- | --- |
| **Format** | Ubuntu | PRs, pushes | `cargo fmt --all --check` |
| **Clippy and tests** | Windows | PRs, pushes | `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked --no-fail-fast` |
| **What's new** | Ubuntu | PRs, pushes | Warns if `feat` or `fix` commits leave `crates/setup/whats-new.txt` untouched |
| **Minimum Rust version** | Windows | PRs, pushes, manual | `cargo check` with the `rust-version` from `Cargo.toml` |
| **Release build** | Windows | Pushes, manual, Release | Builds `kiro.exe`, `THIRD-PARTY-LICENSES.html` (`cargo-about`), and `kiro-setup.exe`; uploads artifact for 14 days |
| **Advisories, licences and sources** | Ubuntu | Always + weekly | `cargo deny check` |
| **Workflow lint** | Ubuntu | PRs, pushes | `zizmor` and `actionlint` over `.github` |

## Branch rules

Rulesets are stored in `.github/rulesets/` and applied with `.github/rulesets/apply.sh`:

| File | Rule |
| --- | --- |
| `branch-history.json` | Protects `main` and `develop` from deletion and force-pushes |
| `main-updates.json` | Restricts updates to `main` |
| `develop-checks.json` | Requires CI checks to pass before merging into `develop` |
| `version-tags.json` | Keeps `v*` tags immutable |

## Publishing a release

The version is read from the root `Cargo.toml`; on `develop` it is always the next release.

1. Ensure `crates/setup/whats-new.txt` has entries under `[<version>]` in all 7 languages.
2. Run **Actions › Release** from `develop` with **dry run** enabled first (the default) to verify packaging without publishing.
3. Run it again with **dry run** off to publish.

```mermaid
flowchart LR
  P[Check and describe] --> CI[CI]
  CI --> K[Package]
  K --> T[Tag and publish]
  T --> N[Next version on develop]
```

| Job | What it does |
| --- | --- |
| **Check and describe** | Verifies ref is `develop`, version tag is unused on other commits, `main` is an ancestor of `develop`, and `whats-new.txt` is non-empty; builds notes from `whats-new.txt` + `git cliff` |
| **CI** | Calls `ci.yml` |
| **Package** | Creates `kiro-<version>-windows-x64.zip`, copies `kiro-setup.exe`, and generates `SHA256SUMS` |
| **Tag and publish** | Atomically pushes `main` and `v<version>`, creates/updates the GitHub Release, and uploads artifacts |
| **Next version on develop** | Bumps `Cargo.toml` to the next minor version, adds an empty section to `whats-new.txt`, runs `cargo update --workspace`, and pushes to `develop` |

The release workflow requires the `RELEASE_DEPLOY_KEY` secret to push to protected branches.

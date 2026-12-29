# Contributing

## Branches

| Branch | What it holds | How it moves |
| --- | --- | --- |
| `develop` | Default branch; all work happens here | Pull requests passing required checks |
| `main` | Published releases | Only through the Release workflow |
| `v*` tags | Published versions | Created by the release; immutable |

Work on a feature branch and open a pull request against `develop`.

## Commit messages

Commits follow [Conventional Commits](https://www.conventionalcommits.org), used by `git cliff` to build release notes:

| Prefix | Shown in release notes as |
| --- | --- |
| `feat:` | New |
| `fix:` | Fixed |
| `perf:` | Faster |
| `refactor!:` | Changed |
| `ci:`, `chore:`, `docs:`, `test:`, `refactor:` … | Not shown |

## The changelog users read

`crates/setup/whats-new.txt` is the changelog users see in the setup when updating and at the top of each GitHub release (English lines).

- Its first section must match the version in the root `Cargo.toml`.
- Add a short, user-friendly line for visible changes, in all seven languages separated by `|`: `en|es|fr|de|it|nb|ko`.
- CI warns when `feat` or `fix` commits leave `whats-new.txt` untouched, and the release workflow refuses an empty section.

## Translations

UI strings live in `crates/app/src/strings.txt`, one row per key, across the same seven languages (`en|es|fr|de|it|nb|ko`). When adding new UI text, include all seven columns.

## Checks

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Code rules

- `unsafe` is forbidden in `kiro-core` and `kiro-app`, and denied in `kiro-setup` except `crates/setup/src/win.rs`.
- Clippy runs with `-D warnings`; `clippy.toml` and `rustfmt.toml` define repository settings.
- New dependencies must pass `cargo deny check` (`deny.toml`), and accepted licences must be listed in `about.toml`.

## Reporting bugs and vulnerabilities

For bugs, open a GitHub issue with your Kiro and Windows versions and reproduction steps. For vulnerabilities, report privately as described in [[Privacy and security]].

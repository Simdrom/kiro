//! Checks GitHub releases for newer Kiro versions and downloads verified setups.

use std::cmp::Ordering;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use ureq::ResponseExt;

pub const REPOSITORY: &str = "Simdrom/kiro";
pub const WEBSITE: &str = "https://github.com/Simdrom/kiro";
const DOWNLOADS: &str = "https://github.com/Simdrom/kiro/releases/download/";
const HOSTS: [&str; 3] =
    ["github.com", "objects.githubusercontent.com", "release-assets.githubusercontent.com"];
const MAX_SETUP: u64 = 128 * 1024 * 1024;
const MAX_SUMS: u64 = 64 * 1024;

#[cfg(windows)]
const APP_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{7E4C9A12-3B61-4F2A-9D84-2A8E6B1F0C39}_is1";

/// A published release of Kiro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Release {
    /// `x.y.z`, without the `v` prefix of the tag.
    pub version: String,
    /// Release page URL on GitHub.
    pub url: String,
    /// Download URL for the Windows setup executable, if attached.
    #[serde(default)]
    pub setup: String,
    /// Download URL for `SHA256SUMS`, if attached.
    #[serde(default)]
    pub sums: String,
    /// Release notes body (optional summary).
    #[serde(default)]
    pub notes: String,
}

impl Release {
    pub fn setup_name(&self) -> String {
        format!("kiro-{}-windows-x64-setup.exe", self.version)
    }

    pub fn installable(&self) -> bool {
        !self.setup.is_empty() && !self.sums.is_empty()
    }
}

/// Compares `X.Y.Z` versions numerically.
pub fn compare(a: &str, b: &str) -> Ordering {
    let parse = |v: &str| v.split('.').map(str::parse::<u64>).collect::<Result<Vec<_>, _>>().ok();
    match (parse(a), parse(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Returns `true` when running an installed copy of Kiro (not a loose dev/portable exe).
pub fn is_installed() -> bool {
    #[cfg(windows)]
    {
        let Ok(me) = std::env::current_exe() else { return false };
        let Ok(key) = windows_registry::CURRENT_USER.open(APP_KEY) else { return false };
        let Ok(dir) = key.get_string("InstallLocation") else { return false };
        matches!(
            (me.parent().and_then(|p| p.canonicalize().ok()), Path::new(&dir).canonicalize().ok()),
            (Some(a), Some(b)) if a == b
        )
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn agent() -> ureq::Agent {
    let ua = format!("Kiro/{}", env!("CARGO_PKG_VERSION"));
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent(ua)
        .max_redirects(5)
        .build()
        .new_agent()
}

fn check_host(url: &str) -> Result<(), String> {
    let Some(rest) = url.strip_prefix("https://") else {
        return Err("Only HTTPS release URLs are allowed.".into());
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("").to_ascii_lowercase();
    if HOSTS.iter().any(|h| *h == host) { Ok(()) } else { Err(format!("Unexpected download host: {host}")) }
}

fn parse_release(v: &Value) -> Result<Release, String> {
    let tag = v.get("tag_name").and_then(Value::as_str).ok_or("Missing tag_name")?;
    let version = tag.strip_prefix('v').unwrap_or(tag).to_owned();
    let url = v
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|u| u.starts_with("https://github.com/"))
        .unwrap_or(WEBSITE)
        .to_owned();
    let notes = v.get("body").and_then(Value::as_str).unwrap_or("").to_owned();

    let mut setup = String::new();
    let mut sums = String::new();
    let want_setup = format!("kiro-{version}-windows-x64-setup.exe");

    if let Some(assets) = v.get("assets").and_then(Value::as_array) {
        for a in assets {
            let name = a.get("name").and_then(Value::as_str).unwrap_or("");
            let dl = a.get("browser_download_url").and_then(Value::as_str).unwrap_or("");
            if !dl.starts_with(DOWNLOADS) {
                continue;
            }
            if name == want_setup {
                setup = dl.to_owned();
            } else if name == "SHA256SUMS" {
                sums = dl.to_owned();
            }
        }
    }

    Ok(Release { version, url, setup, sums, notes })
}

fn sum_for(sums: &str, name: &str) -> Option<String> {
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        if file == name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 0x0f) as usize] as char);
    }
    out
}

/// Fetches the latest published GitHub release.
pub fn check_latest() -> Result<Release, String> {
    let url = format!("https://api.github.com/repos/{REPOSITORY}/releases/latest");
    let mut resp = agent()
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .call()
        .map_err(|e| e.to_string())?;
    let v: Value = resp.body_mut().read_json().map_err(|e| e.to_string())?;
    parse_release(&v)
}

/// Downloads the setup executable into `%TEMP%` and verifies its SHA-256 against `SHA256SUMS`.
pub fn download_setup(r: &Release) -> Result<PathBuf, String> {
    if !r.installable() {
        return Err("This release does not include a Windows installer.".into());
    }
    check_host(&r.sums)?;
    check_host(&r.setup)?;

    let client = agent();
    let mut sums_buf = Vec::new();
    let mut sums_resp = client.get(&r.sums).call().map_err(|e| e.to_string())?;
    sums_resp.body_mut().as_reader().take(MAX_SUMS).read_to_end(&mut sums_buf).map_err(|e| e.to_string())?;
    let sums = String::from_utf8(sums_buf).map_err(|_| "SHA256SUMS is not valid UTF-8")?;
    let name = r.setup_name();
    let want = sum_for(&sums, &name).ok_or_else(|| format!("No checksum found for {name}"))?;

    let dest = std::env::temp_dir().join(&name);
    let part = dest.with_extension("exe.part");
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut total: u64 = 0;

    let dl_result = (|| -> Result<(), String> {
        let mut resp = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(180)))
            .user_agent(format!("Kiro/{}", env!("CARGO_PKG_VERSION")))
            .max_redirects(5)
            .build()
            .new_agent()
            .get(&r.setup)
            .call()
            .map_err(|e| e.to_string())?;
        let final_uri = resp.get_uri().to_string();
        check_host(&final_uri)?;

        let mut reader = resp.body_mut().as_reader();
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            total = total.saturating_add(n as u64);
            if total > MAX_SETUP {
                return Err("Downloaded setup exceeds maximum allowed size.".into());
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        }
        file.flush().map_err(|e| e.to_string())?;
        Ok(())
    })();
    drop(file);

    if let Err(e) = dl_result {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }

    let got = hex(&hasher.finalize());
    if got != want {
        let _ = std::fs::remove_file(&part);
        return Err("SHA-256 checksum mismatch for downloaded setup.".into());
    }

    let _ = std::fs::remove_file(&dest);
    std::fs::rename(&part, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

/// Launches the verified setup executable in `/update` mode.
pub fn launch_setup(path: &Path) -> Result<(), String> {
    std::process::Command::new(path).arg("/update").spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_numerically() {
        assert_eq!(compare("0.1.0", "0.2.0"), Ordering::Less);
        assert_eq!(compare("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(compare("1.0.0", "1.0.0"), Ordering::Equal);
    }

    #[test]
    fn parses_release_and_checksums() {
        let v: Value = serde_json::json!({
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/Simdrom/kiro/releases/tag/v0.2.0",
            "body": "Release notes",
            "assets": [
                {
                    "name": "kiro-0.2.0-windows-x64-setup.exe",
                    "browser_download_url": "https://github.com/Simdrom/kiro/releases/download/v0.2.0/kiro-0.2.0-windows-x64-setup.exe"
                },
                {
                    "name": "SHA256SUMS",
                    "browser_download_url": "https://github.com/Simdrom/kiro/releases/download/v0.2.0/SHA256SUMS"
                }
            ]
        });
        let r = parse_release(&v).unwrap();
        assert_eq!(r.version, "0.2.0");
        assert!(r.installable());

        let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let sums = format!("{hash}  kiro-0.2.0-windows-x64-setup.exe\n");
        assert_eq!(sum_for(&sums, "kiro-0.2.0-windows-x64-setup.exe").as_deref(), Some(hash));
        assert!(sum_for(&sums, "other.exe").is_none());
    }

    #[test]
    fn allows_only_github_hosts() {
        assert!(check_host("https://github.com/Simdrom/kiro/releases/latest").is_ok());
        assert!(check_host("https://objects.githubusercontent.com/foo").is_ok());
        assert!(check_host("http://github.com/insecure").is_err());
        assert!(check_host("https://evil.example.com/setup.exe").is_err());
    }
}

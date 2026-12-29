//! What is installed, and installing or removing it, for the current user only. The window
//! and silent mode (/S) both drive it. Every step goes to the log, also kept in
//! %TEMP%\Kiro-Setup.log.

use std::cmp::Ordering;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use interprocess::local_socket::{GenericFilePath, Stream, ToFsName, prelude::*};

use crate::text::{t, tf};
use crate::win;

pub const EXE: &str = "kiro.exe";
const SETUP: &str = "setup.exe";
const LICENCES: &str = "THIRD-PARTY-LICENSES.html";
const SHORTCUT: &str = "Kiro.lnk";
/// Unique uninstall registry key so Windows lists one Kiro per user.
const APP_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{7E4C9A12-3B61-4F2A-9D84-2A8E6B1F0C39}_is1";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

static PROGRAM: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/kiro.exe.z"));
static LICENCES_Z: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/THIRD-PARTY-LICENSES.html.z"));

/// The version this setup installs. Test builds pretend to be another one.
pub fn version() -> &'static str {
    option_env!("KIRO_SETUP_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
}

/// The newest database layout the Kiro inside can open.
pub fn schema() -> i64 {
    option_env!("KIRO_SETUP_SCHEMA").and_then(|s| s.parse().ok()).unwrap_or(kiro_core::store::SCHEMA_VERSION)
}

/// Compares X.Y.Z versions by number. One that cannot be read counts as older.
pub fn compare(a: &str, b: &str) -> Ordering {
    let parse = |v: &str| v.split('.').map(str::parse::<u64>).collect::<Result<Vec<_>, _>>().ok();
    match (parse(a), parse(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

// ---- log ----------------------------------------------------------------------------------------

#[derive(Default)]
pub struct Log {
    lines: Mutex<Vec<String>>,
    step: Mutex<(usize, String)>,
}

/// Steps an install goes through, for the progress bar.
pub const STEPS: usize = 5;

impl Log {
    /// Says which step (1 to [`STEPS`]) is being done, in words.
    pub fn step(&self, n: usize, what: String) {
        self.add(format!("[{n}/{STEPS}] {what}"));
        *self.step.lock().unwrap_or_else(|e| e.into_inner()) = (n, what);
    }

    /// The step being done: how many have started, and what it is.
    pub fn current(&self) -> (usize, String) {
        self.step.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn add(&self, line: impl Into<String>) {
        let line = line.into();
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::temp_dir().join("Kiro-Setup.log"))
        {
            let _ = writeln!(f, "{line}");
        }
        self.lines.lock().unwrap_or_else(|e| e.into_inner()).push(line);
    }

    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

// ---- what is installed --------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Installed {
    pub version: String,
    pub dir: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    pub installed: Option<Installed>,
    /// Where the running copies of Kiro were started from, this one or any other.
    pub running: Vec<PathBuf>,
    /// Layout of the database on this computer, if there is one.
    pub schema: Option<i64>,
    /// There is a desktop shortcut.
    pub desktop: bool,
}

pub fn read_state() -> State {
    let key = windows_registry::CURRENT_USER.open(APP_KEY).ok();
    let value = |name| key.as_ref().and_then(|k| k.get_string(name).ok());
    let installed = match (value("DisplayVersion"), value("InstallLocation")) {
        // The folder may have been deleted by hand.
        (Some(version), Some(dir)) if Path::new(&dir).join(EXE).is_file() => {
            Some(Installed { version, dir: PathBuf::from(dir) })
        }
        _ => None,
    };
    let running = win::running(EXE);
    // Unreadable database is treated as too new: an older Kiro must not risk it.
    let schema = data_dirs().map_or(Ok(None), |(data, _)| kiro_core::Store::schema_of(&data.join("kiro.db")));
    let schema = schema.unwrap_or(Some(i64::MAX));
    let desktop = win::desktop().is_some_and(|d| d.join(SHORTCUT).is_file());
    State { installed, running, schema, desktop }
}

/// What running this setup means for what is installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    Install,
    Update(String),
    Reinstall,
    /// Back to this older version.
    Downgrade(String),
    /// Installed is newer, and its database is too new for this version.
    TooNew(String),
}

pub fn plan(st: &State) -> Plan {
    let Some(i) = &st.installed else { return Plan::Install };
    match compare(&i.version, version()) {
        Ordering::Less => Plan::Update(i.version.clone()),
        Ordering::Equal => Plan::Reinstall,
        Ordering::Greater if st.schema.is_some_and(|s| s > schema()) => Plan::TooNew(i.version.clone()),
        Ordering::Greater => Plan::Downgrade(i.version.clone()),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Choices {
    pub desktop: bool,
    pub launch: bool,
}

// ---- helpers ------------------------------------------------------------------------------------

/// %LOCALAPPDATA%\Kiro\data and \cache, as Kiro finds them.
fn data_dirs() -> Option<(PathBuf, PathBuf)> {
    let d = directories::ProjectDirs::from("dev", "simdrom", "Kiro")?;
    Some((d.data_local_dir().to_owned(), d.cache_dir().to_owned()))
}

fn default_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    Ok(Path::new(&base).join("Programs").join("Kiro"))
}

fn io(what: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| tf("Could not write {0}: {1}", &[&what.display().to_string(), &e.to_string()])
}

fn unpack(packed: &[u8]) -> Result<Vec<u8>, String> {
    miniz_oxide::inflate::decompress_to_vec_zlib(packed).map_err(|e| format!("damaged setup: {e:?}"))
}

/// Asks the running Kiro to quit via its single-instance socket (`system.rs` in the app).
fn ask_to_quit() {
    let path = std::env::temp_dir().join("kiro-single-instance.sock");
    let Ok(name) = path.to_fs_name::<GenericFilePath>() else {
        return;
    };
    if let Ok(mut stream) = Stream::connect(name) {
        let _ = writeln!(stream, "quit");
        let _ = stream.flush();
    }
}

/// Closes Kiro and waits until it is gone. `only` limits it to the copy in that folder.
fn close_kiro(only: Option<&Path>, log: &Log) -> Result<(), String> {
    let open = || -> Vec<PathBuf> {
        win::running(EXE)
            .into_iter()
            .filter(|p| only.is_none_or(|d| p.parent().is_some_and(|q| same_file(q, d))))
            .collect()
    };
    let mut left = open();
    if left.is_empty() {
        return Ok(());
    }
    for p in &left {
        log.add(format!("Closing {}", p.display()));
    }
    let end = Instant::now() + Duration::from_secs(10);
    while !left.is_empty() {
        if Instant::now() >= end {
            return Err(tf(
                "Kiro is still open from {0}. Close it and try again.",
                &[&left[0].display().to_string()],
            ));
        }
        ask_to_quit();
        std::thread::sleep(Duration::from_millis(300));
        left = open();
    }
    Ok(())
}

/// Writes next to the old file and checks it before replacing it, so a failed write never
/// leaves a broken program.
fn replace(path: &Path, bytes: &[u8], log: &Log) -> Result<(), String> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let temp = path.with_file_name(format!("{name}.new"));
    std::fs::write(&temp, bytes).map_err(io(&temp))?;
    if std::fs::read(&temp).map_err(io(&temp))? != bytes {
        let _ = std::fs::remove_file(&temp);
        return Err(tf("Could not write {0}: {1}", &[&temp.display().to_string(), "the copy differs"]));
    }
    std::fs::rename(&temp, path).map_err(io(path))?;
    log.add(format!("Wrote {}", path.display()));
    Ok(())
}

/// Retries deletion briefly in case a closing process or antivirus still holds a handle.
fn remove(path: &Path, log: &Log) -> Result<(), String> {
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        match std::fs::remove_file(path) {
            Ok(()) => {
                log.add(format!("Removed {}", path.display()));
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied && Instant::now() < end => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => {
                return Err(tf("Could not remove {0}: {1}", &[&path.display().to_string(), &e.to_string()]));
            }
        }
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Does this command start the Kiro in `exe`?
pub fn points_to(command: &str, exe: &Path) -> bool {
    command.to_lowercase().contains(&exe.to_string_lossy().to_lowercase())
}

fn register(dir: &Path, log: &Log) -> Result<(), String> {
    fn reg(e: impl std::fmt::Display) -> String {
        format!("Settings > Apps: {e}")
    }
    let hive = windows_registry::CURRENT_USER;
    let _ = hive.remove_tree(APP_KEY);
    let key = hive.create(APP_KEY).map_err(reg)?;
    let (exe, setup) = (dir.join(EXE), dir.join(SETUP));
    let size: u64 =
        [&exe, &setup, &dir.join(LICENCES)].iter().filter_map(|p| p.metadata().ok()).map(|m| m.len()).sum();
    for (name, value) in [
        ("DisplayName", "Kiro".to_owned()),
        ("DisplayVersion", version().to_owned()),
        ("Publisher", "Simdrom".to_owned()),
        ("URLInfoAbout", "https://github.com/Simdrom/kiro".to_owned()),
        ("HelpLink", "https://github.com/Simdrom/kiro/issues".to_owned()),
        ("URLUpdateInfo", "https://github.com/Simdrom/kiro/releases/latest".to_owned()),
        ("DisplayIcon", exe.display().to_string()),
        ("InstallLocation", dir.display().to_string()),
        ("UninstallString", format!("\"{}\" /uninstall", setup.display())),
        ("QuietUninstallString", format!("\"{}\" /uninstall /S", setup.display())),
    ] {
        key.set_string(name, value).map_err(reg)?;
    }
    for (name, value) in
        [("NoModify", 1), ("NoRepair", 1), ("EstimatedSize", u32::try_from(size / 1024).unwrap_or(0))]
    {
        key.set_u32(name, value).map_err(reg)?;
    }
    log.add(format!("Listed in Settings > Apps as Kiro {}", version()));
    Ok(())
}

// ---- install ------------------------------------------------------------------------------------

/// Installs, updates, reinstalls or goes back to this version. Data and settings live elsewhere
/// and are never touched.
pub fn install(st: &State, c: Choices, log: &Log) -> Result<(), String> {
    if PROGRAM.is_empty() {
        return Err(t("This setup was built without Kiro inside."));
    }
    log.add(format!("Kiro {}: {:?}", version(), plan(st)));
    let dir = match &st.installed {
        Some(i) => i.dir.clone(),
        None => default_dir()?,
    };
    let exe = dir.join(EXE);
    std::fs::create_dir_all(&dir).map_err(io(&dir))?;
    log.step(1, t("Closing Kiro…"));
    close_kiro(None, log)?;
    log.step(2, t("Installing files…"));
    replace(&exe, &unpack(PROGRAM)?, log)?;
    replace(&dir.join(LICENCES), &unpack(LICENCES_Z)?, log)?;
    // Uninstall in Settings runs this copy.
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let setup = dir.join(SETUP);
    if !same_file(&me, &setup) {
        replace(&setup, &std::fs::read(&me).map_err(io(&me))?, log)?;
    }
    log.step(3, t("Creating shortcuts…"));
    if let Some(programs) = win::programs() {
        win::shortcut(&programs.join(SHORTCUT), &exe).map_err(|e| format!("Start menu: {e}"))?;
        log.add("Start menu shortcut");
    }
    if let Some(desktop) = win::desktop() {
        let lnk = desktop.join(SHORTCUT);
        if c.desktop {
            win::shortcut(&lnk, &exe).map_err(|e| format!("Desktop: {e}"))?;
            log.add("Desktop shortcut");
        } else {
            remove(&lnk, log)?;
        }
    }
    log.step(4, t("Finishing up…"));
    register(&dir, log)?;
    if c.launch {
        log.step(5, t("Opening Kiro…"));
        launch(&exe, log);
    }
    Ok(())
}

pub fn launch(exe: &Path, log: &Log) {
    match Command::new(exe).spawn() {
        Ok(_) => log.add("Started Kiro"),
        Err(e) => log.add(format!("Could not start Kiro: {e}")),
    }
}

// ---- uninstall ----------------------------------------------------------------------------------

static LEFT_BEHIND: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Closes Kiro and removes the program, its shortcuts and its entries. Data stays unless `purge`.
pub fn uninstall(st: &State, purge: bool, log: &Log) -> Result<(), String> {
    let dir = match &st.installed {
        Some(i) => i.dir.clone(),
        None => default_dir()?,
    };
    log.add(format!("Uninstalling from {}", dir.display()));
    let exe = dir.join(EXE);
    close_kiro(Some(&dir), log)?;
    let hive = windows_registry::CURRENT_USER;
    if let Ok(run) = hive.options().read().write().open(RUN)
        && run.get_string("Kiro").is_ok_and(|c| points_to(&c, &exe))
    {
        let _ = run.remove_value("Kiro");
        log.add("No longer starts with Windows");
    }
    for lnk in [win::programs(), win::desktop()].into_iter().flatten() {
        remove(&lnk.join(SHORTCUT), log)?;
    }
    for f in [EXE, LICENCES] {
        remove(&dir.join(f), log)?;
        remove(&dir.join(format!("{f}.new")), log)?;
    }
    let _ = hive.remove_tree(APP_KEY);
    log.add("Removed from Settings > Apps");
    let setup = dir.join(SETUP);
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    if same_file(&me, &setup) {
        *LEFT_BEHIND.lock().unwrap_or_else(|e| e.into_inner()) = Some(dir.clone());
    } else {
        remove(&setup, log)?;
        let _ = std::fs::remove_dir(&dir);
    }
    if purge {
        forget(log)?;
    }
    Ok(())
}

fn forget(log: &Log) -> Result<(), String> {
    if let Some((data, cache)) = data_dirs() {
        for d in [&data, &cache] {
            match std::fs::remove_dir_all(d) {
                Ok(()) => log.add(format!("Removed {}", d.display())),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(tf("Could not remove {0}: {1}", &[&d.display().to_string(), &e.to_string()]));
                }
            }
        }
        if let Some(parent) = data.parent() {
            let _ = std::fs::remove_dir(parent);
        }
    }
    Ok(())
}

/// Removes the copy in the install folder once this setup has exited.
pub fn finish() {
    let Some(dir) = LEFT_BEHIND.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let setup = dir.join(SETUP);
    let script = format!(
        "/d /c ping -n 4 127.0.0.1 >nul & del /f /q \"{}\" & rmdir \"{}\"",
        setup.display(),
        dir.display()
    );
    win::run_hidden("cmd.exe", &script);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(compare("0.2.0", "0.12.0"), Ordering::Less);
        assert_eq!(compare("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(compare("1.0.0", "1.0.0"), Ordering::Equal);
        assert_eq!(compare("odd", "0.1.0"), Ordering::Less);
    }

    fn state(installed: Option<&str>, schema: Option<i64>) -> State {
        State {
            installed: installed.map(|v| Installed { version: v.into(), dir: PathBuf::new() }),
            schema,
            ..State::default()
        }
    }

    #[test]
    fn plans_follow_the_installed_version() {
        let this = version();
        assert_eq!(plan(&state(None, None)), Plan::Install);
        assert_eq!(plan(&state(Some("0.0.1"), Some(1))), Plan::Update("0.0.1".into()));
        assert_eq!(plan(&state(Some(this), Some(schema()))), Plan::Reinstall);
        assert_eq!(plan(&state(Some("999.0.0"), Some(schema()))), Plan::Downgrade("999.0.0".into()));
        assert_eq!(plan(&state(Some("999.0.0"), None)), Plan::Downgrade("999.0.0".into()));
        assert_eq!(plan(&state(Some("999.0.0"), Some(schema() + 1))), Plan::TooNew("999.0.0".into()));
    }

    #[test]
    fn entries_of_another_copy_do_not_match() {
        let exe = Path::new(r"C:\Users\a\AppData\Local\Programs\Kiro\kiro.exe");
        assert!(points_to(r#""C:\users\A\AppData\Local\Programs\Kiro\kiro.exe" --hidden"#, exe));
        assert!(!points_to(r#""C:\Other\kiro.exe" --hidden"#, exe));
    }

    #[test]
    fn finds_where_programs_run_from() {
        let me = std::env::current_exe().unwrap();
        let name = me.file_name().unwrap().to_string_lossy().into_owned();
        assert!(win::running(&name).iter().any(|p| same_file(p, &me)));
        assert!(win::running("no-such-program.exe").is_empty());
    }

    #[test]
    fn replacing_checks_the_copy() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("kiro.exe");
        std::fs::write(&p, b"old").unwrap();
        replace(&p, b"new", &Log::default()).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"new");
        assert!(!dir.path().join("kiro.exe.new").exists());
    }
}

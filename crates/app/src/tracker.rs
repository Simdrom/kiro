//! Ultra-lightweight background process tracker for Kiro.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use kiro_core::detect::classify_process;
use kiro_core::{CustomRule, DetectedGame, Launcher};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::format::now_unix;

/// A game currently running on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveGame {
    pub exe_name: String,
    pub exe_path: String,
    pub title: String,
    pub launcher: Launcher,
    pub category: String,
    pub started_at: i64,
}

/// Messages sent from the background tracker thread to the UI thread.
#[derive(Debug, Clone)]
pub enum TrackerEvent {
    /// Current set of actively running detected games.
    Active(Vec<ActiveGame>),
    /// A game session finished (or was flushed on shutdown).
    SessionEnded { detected: DetectedGame, started_at: i64, ended_at: i64 },
}

/// Control messages sent from the UI thread to the background tracker thread.
#[derive(Debug, Clone)]
pub enum TrackerCmd {
    Config {
        poll_interval_secs: u64,
        min_session_secs: i64,
        paused: bool,
        auto_detect_launchers: bool,
        ignored_exes: Vec<String>,
        custom_rules: Vec<CustomRule>,
    },
    ScanNow,
    Stop,
}

pub struct TrackerConfig {
    pub poll_interval_secs: u64,
    pub min_session_secs: i64,
    pub paused: bool,
    pub auto_detect_launchers: bool,
    pub ignored_exes: Vec<String>,
    pub custom_rules: Vec<CustomRule>,
}

pub struct TrackerHandle {
    cmd_tx: Sender<TrackerCmd>,
    join: Option<JoinHandle<()>>,
}

impl TrackerHandle {
    pub fn spawn(initial: TrackerConfig, event_tx: Sender<TrackerEvent>, ctx: eframe::egui::Context) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let join = thread::Builder::new()
            .name("kiro-tracker".into())
            .spawn(move || run_loop(initial, cmd_rx, event_tx, ctx))
            .ok();
        Self { cmd_tx, join }
    }

    pub fn update_config(&self, cfg: TrackerConfig) {
        let _ = self.cmd_tx.send(TrackerCmd::Config {
            poll_interval_secs: cfg.poll_interval_secs,
            min_session_secs: cfg.min_session_secs,
            paused: cfg.paused,
            auto_detect_launchers: cfg.auto_detect_launchers,
            ignored_exes: cfg.ignored_exes,
            custom_rules: cfg.custom_rules,
        });
    }

    pub fn scan_now(&self) {
        let _ = self.cmd_tx.send(TrackerCmd::ScanNow);
    }

    pub fn stop(&mut self) {
        let _ = self.cmd_tx.send(TrackerCmd::Stop);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for TrackerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_loop(
    mut cfg: TrackerConfig,
    cmd_rx: Receiver<TrackerCmd>,
    event_tx: Sender<TrackerEvent>,
    ctx: eframe::egui::Context,
) {
    let mut sys = System::new();
    let refresh_kind = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);
    let mut active: HashMap<String, ActiveGame> = HashMap::new();

    // Perform an initial scan quickly so already-running games show up right away.
    scan_once(&mut sys, refresh_kind, &cfg, &mut active, &event_tx, &ctx);

    loop {
        let wait = Duration::from_secs(cfg.poll_interval_secs.clamp(2, 60));
        match cmd_rx.recv_timeout(wait) {
            Ok(TrackerCmd::Stop) | Err(RecvTimeoutError::Disconnected) => {
                flush_all(&mut active, cfg.min_session_secs, &event_tx);
                break;
            }
            Ok(TrackerCmd::ScanNow) => {
                scan_once(&mut sys, refresh_kind, &cfg, &mut active, &event_tx, &ctx);
            }
            Ok(TrackerCmd::Config {
                poll_interval_secs,
                min_session_secs,
                paused,
                auto_detect_launchers,
                ignored_exes,
                custom_rules,
            }) => {
                let was_paused = cfg.paused;
                cfg.poll_interval_secs = poll_interval_secs;
                cfg.min_session_secs = min_session_secs;
                cfg.paused = paused;
                cfg.auto_detect_launchers = auto_detect_launchers;
                cfg.ignored_exes = ignored_exes;
                cfg.custom_rules = custom_rules;
                if paused && !was_paused {
                    flush_all(&mut active, cfg.min_session_secs, &event_tx);
                    let _ = event_tx.send(TrackerEvent::Active(Vec::new()));
                    ctx.request_repaint();
                } else if !paused {
                    scan_once(&mut sys, refresh_kind, &cfg, &mut active, &event_tx, &ctx);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if !cfg.paused {
                    scan_once(&mut sys, refresh_kind, &cfg, &mut active, &event_tx, &ctx);
                }
            }
        }
    }
}

fn scan_once(
    sys: &mut System,
    refresh_kind: ProcessRefreshKind,
    cfg: &TrackerConfig,
    active: &mut HashMap<String, ActiveGame>,
    event_tx: &Sender<TrackerEvent>,
    ctx: &eframe::egui::Context,
) {
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh_kind);
    let now = now_unix();
    let mut seen: HashSet<String> = HashSet::new();
    let mut changed = false;

    for proc_info in sys.processes().values() {
        let exe_path = proc_info.exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let exe_name = proc_info.name().to_string_lossy().into_owned();
        if let Some(detected) = classify_process(
            &exe_name,
            &exe_path,
            &cfg.custom_rules,
            &cfg.ignored_exes,
            cfg.auto_detect_launchers,
        ) {
            seen.insert(detected.exe_name.clone());
            active.entry(detected.exe_name.clone()).or_insert_with(|| {
                changed = true;
                ActiveGame {
                    exe_name: detected.exe_name,
                    exe_path: detected.exe_path,
                    title: detected.title,
                    launcher: detected.launcher,
                    category: detected.category,
                    started_at: now,
                }
            });
        }
    }

    let ended_keys: Vec<String> = active.keys().filter(|k| !seen.contains(*k)).cloned().collect();
    for key in ended_keys {
        if let Some(g) = active.remove(&key) {
            changed = true;
            if now - g.started_at >= cfg.min_session_secs {
                let _ = event_tx.send(TrackerEvent::SessionEnded {
                    detected: DetectedGame {
                        exe_name: g.exe_name,
                        exe_path: g.exe_path,
                        title: g.title,
                        launcher: g.launcher,
                        category: g.category,
                    },
                    started_at: g.started_at,
                    ended_at: now,
                });
            }
        }
    }

    if changed {
        let mut list: Vec<ActiveGame> = active.values().cloned().collect();
        list.sort_by_key(|a| a.title.to_ascii_lowercase());
        let _ = event_tx.send(TrackerEvent::Active(list));
        ctx.request_repaint();
    }
}

fn flush_all(
    active: &mut HashMap<String, ActiveGame>,
    min_session_secs: i64,
    event_tx: &Sender<TrackerEvent>,
) {
    let now = now_unix();
    for (_, g) in active.drain() {
        if now - g.started_at >= min_session_secs {
            let _ = event_tx.send(TrackerEvent::SessionEnded {
                detected: DetectedGame {
                    exe_name: g.exe_name,
                    exe_path: g.exe_path,
                    title: g.title,
                    launcher: g.launcher,
                    category: g.category,
                },
                started_at: g.started_at,
                ended_at: now,
            });
        }
    }
}

//! Single-instance guard and Windows system tray integration.

use std::io::{BufRead, BufReader, Write};
use std::sync::mpsc::Sender;

use interprocess::local_socket::{GenericFilePath, ListenerOptions, Stream, ToFsName, prelude::*};

use crate::i18n::t;

pub const APP_ID: &str = "dev.simdrom.kiro";
#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const RUN_VALUE: &str = "Kiro";

/// Whether launching automatically at sign-in is supported on this platform.
pub fn autostart_supported() -> bool {
    cfg!(windows)
}

/// Format the command string stored in the Windows `Run` key.
#[cfg(windows)]
fn format_run_command(exe: &std::path::Path, hidden: bool) -> String {
    if hidden { format!("\"{}\" --hidden", exe.display()) } else { format!("\"{}\"", exe.display()) }
}

/// Returns `true` if Windows is configured to launch this Kiro executable at sign-in.
pub fn is_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        let Ok(exe) = std::env::current_exe() else { return false };
        let Ok(key) = windows_registry::CURRENT_USER.open(RUN_KEY) else { return false };
        let Ok(cmd) = key.get_string(RUN_VALUE) else { return false };
        cmd.to_lowercase().contains(&exe.to_string_lossy().to_lowercase())
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Enable or disable launching this Kiro executable automatically when signing in to Windows.
pub fn set_autostart(enabled: bool, hidden: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let hive = windows_registry::CURRENT_USER;
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let key = hive.create(RUN_KEY).map_err(|e| e.to_string())?;
            key.set_string(RUN_VALUE, format_run_command(&exe, hidden)).map_err(|e| e.to_string())?;
        } else if let Ok(key) = hive.options().read().write().open(RUN_KEY)
            && key.get_string(RUN_VALUE).is_ok()
        {
            key.remove_value(RUN_VALUE).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (enabled, hidden);
        Err("Autostart is only supported on Windows.".to_owned())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SysEvent {
    ShowWindow,
    TogglePause,
    Quit,
}

fn socket_path() -> std::path::PathBuf {
    std::env::temp_dir().join("kiro-single-instance.sock")
}

/// If another instance is already running, ask it to show its window and return `true`.
pub fn forward_show() -> bool {
    let path = socket_path();
    let Ok(name) = path.to_fs_name::<GenericFilePath>() else {
        return false;
    };
    let Ok(mut stream) = Stream::connect(name) else {
        return false;
    };
    let _ = writeln!(stream, "show");
    let _ = stream.flush();
    true
}

/// Listen for second-instance launches and forward `SysEvent::ShowWindow`.
pub fn listen_single_instance(tx: Sender<SysEvent>, ctx: eframe::egui::Context) {
    let path = socket_path();
    let _ = std::fs::remove_file(&path);
    let Ok(name) = path.to_fs_name::<GenericFilePath>() else {
        return;
    };
    let Ok(listener) = ListenerOptions::new().name(name).create_sync() else {
        return;
    };
    let _ = std::thread::Builder::new().name("kiro-ipc".into()).spawn(move || {
        for conn in listener.incoming().flatten() {
            let mut reader = BufReader::new(conn);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() {
                let event = if line.trim().eq_ignore_ascii_case("quit") {
                    SysEvent::Quit
                } else {
                    SysEvent::ShowWindow
                };
                let _ = tx.send(event);
                ctx.request_repaint();
            }
        }
    });
}

#[cfg(windows)]
pub struct Tray {
    _tray: tray_icon::TrayIcon,
    status_item: muda::MenuItem,
    pause_item: muda::MenuItem,
    show_id: muda::MenuId,
    pause_id: muda::MenuId,
    quit_id: muda::MenuId,
}

#[cfg(windows)]
impl Tray {
    pub fn new(
        icon_data: &eframe::egui::IconData,
        tx: Sender<SysEvent>,
        ctx: eframe::egui::Context,
    ) -> Option<Self> {
        let menu = muda::Menu::new();
        let status_item = muda::MenuItem::new(t("Kiro 記録 · Idle"), false, None);
        let show_item = muda::MenuItem::new(t("Open Kiro"), true, None);
        let pause_item = muda::MenuItem::new(t("Pause tracking"), true, None);
        let quit_item = muda::MenuItem::new(t("Quit"), true, None);

        let show_id = show_item.id().clone();
        let pause_id = pause_item.id().clone();
        let quit_id = quit_item.id().clone();

        let _ = menu.append(&status_item);
        let _ = menu.append(&muda::PredefinedMenuItem::separator());
        let _ = menu.append(&show_item);
        let _ = menu.append(&pause_item);
        let _ = menu.append(&muda::PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let tray_icon =
            tray_icon::Icon::from_rgba(icon_data.rgba.clone(), icon_data.width, icon_data.height).ok()?;
        let tray = tray_icon::TrayIconBuilder::new()
            .with_tooltip("Kiro 記録 — Game Time Tracker")
            .with_icon(tray_icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .ok()?;

        // Forward tray menu clicks into our event channel.
        let show_id_c = show_id.clone();
        let pause_id_c = pause_id.clone();
        let quit_id_c = quit_id.clone();
        let tx_m = tx.clone();
        let ctx_m = ctx.clone();
        muda::MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |ev: muda::MenuEvent| {
            let msg = if ev.id == show_id_c {
                Some(SysEvent::ShowWindow)
            } else if ev.id == pause_id_c {
                Some(SysEvent::TogglePause)
            } else if ev.id == quit_id_c {
                Some(SysEvent::Quit)
            } else {
                None
            };
            if let Some(m) = msg {
                let _ = tx_m.send(m);
                ctx_m.request_repaint();
            }
        })));

        // Double-click or left-click tray icon to show window.
        tray_icon::TrayIconEvent::set_event_handler(Some(move |ev: tray_icon::TrayIconEvent| {
            if matches!(
                ev,
                tray_icon::TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                } | tray_icon::TrayIconEvent::DoubleClick { button: tray_icon::MouseButton::Left, .. }
            ) {
                let _ = tx.send(SysEvent::ShowWindow);
                ctx.request_repaint();
            }
        }));

        Some(Self { _tray: tray, status_item, pause_item, show_id, pause_id, quit_id })
    }

    pub fn set_status(&self, text: &str, paused: bool) {
        self.status_item.set_text(text);
        self.pause_item.set_text(if paused { t("Resume tracking") } else { t("Pause tracking") });
        let _ = self._tray.set_tooltip(Some(text));
    }

    #[allow(dead_code)]
    pub fn ids(&self) -> (&muda::MenuId, &muda::MenuId, &muda::MenuId) {
        (&self.show_id, &self.pause_id, &self.quit_id)
    }
}

#[cfg(not(windows))]
pub struct Tray;

#[cfg(not(windows))]
impl Tray {
    pub fn new(
        _icon_data: &eframe::egui::IconData,
        _tx: Sender<SysEvent>,
        _ctx: eframe::egui::Context,
    ) -> Option<Self> {
        None
    }

    pub fn set_status(&self, _text: &str, _paused: bool) {}
}

#[cfg(all(test, windows))]
mod tests {
    use super::format_run_command;
    use std::path::Path;

    #[test]
    fn formats_run_command_with_and_without_hidden_flag() {
        let exe = Path::new(r"C:\Users\Test\AppData\Local\Programs\Kiro\kiro.exe");
        assert_eq!(format_run_command(exe, false), r#""C:\Users\Test\AppData\Local\Programs\Kiro\kiro.exe""#);
        assert_eq!(
            format_run_command(exe, true),
            r#""C:\Users\Test\AppData\Local\Programs\Kiro\kiro.exe" --hidden"#
        );
    }
}

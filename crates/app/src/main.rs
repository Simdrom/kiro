#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod exe_icon;
mod format;
mod i18n;
mod icon;
mod icons;
mod system;
mod theme;
mod tracker;
mod ui;
mod updates;
mod widgets;

use std::sync::mpsc;

use eframe::egui;
use kiro_core::Store;

type AnyError = Box<dyn std::error::Error + Send + Sync>;

fn main() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn"));
    tracing_subscriber::fmt().with_env_filter(filter).with_writer(std::io::stderr).init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let hidden = args.iter().any(|a| a == "--hidden");

    if system::forward_show() {
        return;
    }

    if let Err(e) = run(hidden) {
        tracing::error!("{e}");
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Kiro")
            .set_description(e.to_string())
            .show();
        std::process::exit(1);
    }
}

fn run(hidden: bool) -> Result<(), AnyError> {
    let dirs = directories::ProjectDirs::from("", "", "Kiro").ok_or("no home directory")?;
    let data = dirs.data_local_dir().to_owned();
    std::fs::create_dir_all(&data)?;
    let store = Store::open(&data.join("kiro.db"))?;
    let s = store.settings()?;
    i18n::set(&s.language);
    let start_hidden = hidden || s.start_hidden;
    let icon_data = icon::render(s.icon, 128);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Kiro 記録")
            .with_app_id(system::APP_ID)
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size(app::min_size())
            .with_visible(!start_hidden)
            .with_icon(icon_data.clone()),
        persist_window: true,
        persistence_path: Some(data.join("window.ron")),
        ..Default::default()
    };

    eframe::run_native(
        "Kiro",
        options,
        Box::new(move |cc| {
            let (sys_tx, sys_rx) = mpsc::channel();
            system::listen_single_instance(sys_tx.clone(), cc.egui_ctx.clone());
            let tray = system::Tray::new(&icon_data, sys_tx, cc.egui_ctx.clone());
            Ok(Box::new(app::App::new(&cc.egui_ctx, store, sys_rx, tray, start_hidden)))
        }),
    )
    .map_err(|e| e.to_string().into())
}

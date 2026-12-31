//! Main application state, sidebar/bottom navigation, Ctrl+K palette, toasts and frame routing.

use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, CursorIcon, Frame, Layout, Margin, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2,
};
use kiro_core::{CustomRule, Game, GameFilter, Launcher, Session, SessionFilter, Settings, Store};

use crate::exe_icon::IconCache;
use crate::i18n::{t, tf};
use crate::system::{SysEvent, Tray};
use crate::theme::{self, Palette, blend};
use crate::tracker::{ActiveGame, TrackerConfig, TrackerEvent, TrackerHandle};
use crate::{format, icon, icons, system, ui, updates, widgets};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Dashboard,
    Library,
    Sessions,
    Analytics,
    Settings,
    Detail(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryLayout {
    Cards,
    Table,
}

pub struct App {
    pub store: Store,
    pub settings: Settings,
    pub p: Palette,
    pub route: Route,
    pub games: Vec<Game>,
    pub sessions: Vec<Session>,
    pub custom_rules: Vec<CustomRule>,
    pub active: Vec<ActiveGame>,
    pub icon_cache: IconCache,
    pub tracker: TrackerHandle,
    tracker_rx: Receiver<TrackerEvent>,
    sys_rx: Receiver<SysEvent>,
    tray: Option<Tray>,
    quitting: bool,

    // UI state
    pub dash_days: usize,
    pub lib_layout: LibraryLayout,
    pub filter: GameFilter,
    pub session_filter: SessionFilter,
    pub palette_open: bool,
    pub palette_query: String,
    pub manual_minutes: u32,

    // Inline forms
    pub show_add_game: bool,
    pub new_game_title: String,
    pub new_game_exe: String,
    pub new_game_cat: String,
    pub new_game_launcher: Launcher,
    pub new_ignored_exe: String,
    pub rule_exe: String,
    pub rule_title: String,
    pub rule_cat: String,
    pub rule_launcher: Launcher,

    toast: Option<(String, Instant)>,
    last_system_dark: bool,

    // Updates
    pub update: Option<updates::Release>,
    pub update_checking: bool,
    pub update_result: Option<bool>,
    pub installable: bool,
    pub installing: bool,
    pub install_error: Option<String>,
    update_rx: Option<Receiver<Result<updates::Release, String>>>,
    install_rx: Option<Receiver<Result<std::path::PathBuf, String>>>,
}

pub fn min_size() -> Vec2 {
    vec2(640.0, 480.0)
}

impl App {
    pub fn new(
        ctx: &egui::Context,
        store: Store,
        sys_rx: Receiver<SysEvent>,
        tray: Option<Tray>,
        _hidden: bool,
    ) -> Self {
        theme::install_fonts(ctx);
        let settings = store.settings().unwrap_or_default();
        let system_dark = ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(true);
        let p = Palette::from_settings(&settings, system_dark);
        theme::apply(ctx, &p, settings.animations);

        let games = store.list_games().unwrap_or_default();
        let sessions = store.list_sessions(5000).unwrap_or_default();
        let custom_rules = store.list_custom_rules().unwrap_or_default();

        let (tracker_tx, tracker_rx) = mpsc::channel();
        let tracker = TrackerHandle::spawn(
            TrackerConfig {
                poll_interval_secs: settings.poll_interval_secs,
                min_session_secs: settings.min_session_secs,
                paused: settings.tracking_paused,
                auto_detect_launchers: settings.auto_detect_launchers,
                ignored_exes: settings.ignored_exes.clone(),
                custom_rules: custom_rules.clone(),
            },
            tracker_tx,
            ctx.clone(),
        );

        let app = Self {
            store,
            settings,
            p,
            route: Route::Dashboard,
            games,
            sessions,
            custom_rules,
            active: Vec::new(),
            icon_cache: IconCache::default(),
            tracker,
            tracker_rx,
            sys_rx,
            tray,
            quitting: false,
            dash_days: 30,
            lib_layout: LibraryLayout::Cards,
            filter: GameFilter::new(),
            session_filter: SessionFilter::default(),
            palette_open: false,
            palette_query: String::new(),
            manual_minutes: 30,
            show_add_game: false,
            new_game_title: String::new(),
            new_game_exe: String::new(),
            new_game_cat: String::new(),
            new_game_launcher: Launcher::Standalone,
            new_ignored_exe: String::new(),
            rule_exe: String::new(),
            rule_title: String::new(),
            rule_cat: String::new(),
            rule_launcher: Launcher::Standalone,
            toast: None,
            last_system_dark: system_dark,
            update: None,
            update_checking: false,
            update_result: None,
            installable: updates::is_installed(),
            installing: false,
            install_error: None,
            update_rx: None,
            install_rx: None,
        };
        app.sync_tray();
        let mut app = app;
        let now = format::now_unix();
        if app.settings.check_updates && now.saturating_sub(app.settings.last_update_check) >= 86_400 {
            app.check_updates(ctx);
        }
        app
    }

    pub fn reload(&mut self) {
        self.games = self.store.list_games().unwrap_or_default();
        self.sessions = self.store.list_sessions(5000).unwrap_or_default();
        self.custom_rules = self.store.list_custom_rules().unwrap_or_default();
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now() + Duration::from_secs(3)));
    }

    fn sync_tray(&self) {
        if let Some(ref tray) = self.tray {
            let status = if self.settings.tracking_paused {
                t("Kiro 記録 · Paused").to_owned()
            } else if let Some(first) = self.active.first() {
                tf("Playing: {}", &[&first.title])
            } else {
                t("Kiro 記録 · Idle").to_owned()
            };
            tray.set_status(&status, self.settings.tracking_paused);
        }
    }

    fn push_tracker_config(&self) {
        self.tracker.update_config(TrackerConfig {
            poll_interval_secs: self.settings.poll_interval_secs,
            min_session_secs: self.settings.min_session_secs,
            paused: self.settings.tracking_paused,
            auto_detect_launchers: self.settings.auto_detect_launchers,
            ignored_exes: self.settings.ignored_exes.clone(),
            custom_rules: self.custom_rules.clone(),
        });
    }

    pub fn toggle_pause(&mut self) {
        self.settings.tracking_paused = !self.settings.tracking_paused;
        let _ = self.store.save_settings(&self.settings);
        self.push_tracker_config();
        self.sync_tray();
        let msg = if self.settings.tracking_paused { "Tracking paused" } else { "Tracking resumed" };
        self.toast(msg);
    }

    pub fn apply_settings(&mut self, next: Settings, icon_changed: bool, ctx: &egui::Context) {
        let start_hidden_changed = self.settings.start_hidden != next.start_hidden;
        self.settings = next;
        crate::i18n::set(&self.settings.language);
        let _ = self.store.save_settings(&self.settings);
        if start_hidden_changed && system::is_autostart_enabled() {
            let _ = system::set_autostart(true, self.settings.start_hidden);
        }
        let sys_dark = ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(self.last_system_dark);
        self.p = Palette::from_settings(&self.settings, sys_dark);
        theme::apply(ctx, &self.p, self.settings.animations);
        if icon_changed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(
                icon::render(self.settings.icon, 128).into(),
            )));
        }
        self.push_tracker_config();
        self.sync_tray();
    }

    pub fn save_game(&mut self, g: Game) {
        if let Err(e) = self.store.update_game(&g) {
            self.toast(format!("Save failed: {e}"));
        } else {
            self.reload();
        }
    }

    pub fn delete_game(&mut self, id: i64) {
        if let Err(e) = self.store.delete_game(id) {
            self.toast(format!("Delete failed: {e}"));
        } else {
            self.reload();
            self.toast("Game deleted");
        }
    }

    pub fn record_manual_session(&mut self, game_id: i64, started_at: i64, ended_at: i64) {
        if let Err(e) = self.store.record_session(game_id, started_at, ended_at) {
            self.toast(format!("Failed to add session: {e}"));
        } else {
            self.reload();
            self.toast("Session added");
        }
    }

    pub fn delete_session(&mut self, id: i64) {
        if let Err(e) = self.store.delete_session(id) {
            self.toast(format!("Delete failed: {e}"));
        } else {
            self.reload();
            self.toast("Session deleted");
        }
    }

    pub fn add_manual_game(&mut self) {
        let title = self.new_game_title.trim().to_owned();
        let exe = self.new_game_exe.trim().to_ascii_lowercase();
        if title.is_empty() || exe.is_empty() {
            self.toast("Enter both a title and executable name");
            return;
        }
        let now = format::now_unix();
        match self.store.upsert_game(&exe, "", &title, self.new_game_launcher, self.new_game_cat.trim(), now)
        {
            Ok(_) => {
                self.new_game_title.clear();
                self.new_game_exe.clear();
                self.new_game_cat.clear();
                self.show_add_game = false;
                self.reload();
                self.toast(format!("Added {title}"));
            }
            Err(e) => self.toast(format!("Error: {e}")),
        }
    }

    pub fn add_custom_rule(&mut self) {
        let exe = self.rule_exe.trim().to_ascii_lowercase();
        let title = self.rule_title.trim().to_owned();
        if exe.is_empty() || title.is_empty() {
            self.toast("Enter both an executable and display title");
            return;
        }
        if let Err(e) = self.store.save_custom_rule(&exe, &title, self.rule_launcher, self.rule_cat.trim()) {
            self.toast(format!("Error: {e}"));
            return;
        }
        self.rule_exe.clear();
        self.rule_title.clear();
        self.rule_cat.clear();
        self.reload();
        self.push_tracker_config();
        self.toast(format!("Rule added for {exe}"));
    }

    pub fn delete_custom_rule(&mut self, id: i64) {
        if self.store.delete_custom_rule(id).is_ok() {
            self.reload();
            self.push_tracker_config();
            self.toast("Rule removed");
        }
    }

    pub fn export_json(&mut self) {
        if let Some(path) =
            rfd::FileDialog::new().add_filter("JSON", &["json"]).set_file_name("kiro-backup.json").save_file()
        {
            match self.store.export_json(&path, format::now_unix()) {
                Ok(()) => self.toast("Exported JSON backup"),
                Err(e) => self.toast(format!("Export failed: {e}")),
            }
        }
    }

    pub fn import_json(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
            match self.store.import_json(&path) {
                Ok((g, s)) => {
                    self.reload();
                    self.push_tracker_config();
                    self.toast(format!("Imported {g} games and {s} sessions"));
                }
                Err(e) => self.toast(format!("Import failed: {e}")),
            }
        }
    }

    pub fn export_games_csv(&mut self) {
        if let Some(path) =
            rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name("kiro-games.csv").save_file()
        {
            match self.store.export_games_csv(&path) {
                Ok(()) => self.toast("Exported games CSV"),
                Err(e) => self.toast(format!("Export failed: {e}")),
            }
        }
    }

    pub fn export_sessions_csv(&mut self) {
        if let Some(path) =
            rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name("kiro-sessions.csv").save_file()
        {
            match self.store.export_sessions_csv(&path) {
                Ok(()) => self.toast("Exported sessions CSV"),
                Err(e) => self.toast(format!("Export failed: {e}")),
            }
        }
    }

    pub fn check_updates(&mut self, ctx: &egui::Context) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        self.update_result = None;
        self.install_error = None;
        let (tx, rx) = mpsc::channel();
        let ctx_c = ctx.clone();
        std::thread::spawn(move || {
            let res = updates::check_latest();
            let _ = tx.send(res);
            ctx_c.request_repaint();
        });
        self.update_rx = Some(rx);
    }

    pub fn install_update(&mut self, ctx: &egui::Context) {
        let Some(r) = self.update.clone() else { return };
        if self.installing || !self.installable || !r.installable() {
            return;
        }
        self.installing = true;
        self.install_error = None;
        let (tx, rx) = mpsc::channel();
        let ctx_c = ctx.clone();
        std::thread::spawn(move || {
            let res = updates::download_setup(&r);
            let _ = tx.send(res);
            ctx_c.request_repaint();
        });
        self.install_rx = Some(rx);
    }

    pub fn skip_update(&mut self, version: String) {
        self.settings.skipped_version = version;
        self.update = None;
        let _ = self.store.save_settings(&self.settings);
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.update_rx
            && let Ok(res) = rx.try_recv()
        {
            self.update_rx = None;
            self.update_checking = false;
            self.settings.last_update_check = format::now_unix();
            let _ = self.store.save_settings(&self.settings);
            match res {
                Ok(r) => {
                    let newer = updates::compare(&r.version, env!("CARGO_PKG_VERSION"))
                        == std::cmp::Ordering::Greater;
                    if newer && r.version != self.settings.skipped_version {
                        self.update = Some(r);
                        self.update_result = None;
                    } else {
                        self.update = None;
                        self.update_result = Some(true);
                    }
                }
                Err(e) => {
                    tracing::warn!("update check failed: {e}");
                    self.update_result = Some(false);
                }
            }
        }

        if let Some(rx) = &self.install_rx
            && let Ok(res) = rx.try_recv()
        {
            self.install_rx = None;
            self.installing = false;
            match res {
                Ok(path) => match updates::launch_setup(&path) {
                    Ok(()) => {
                        self.quitting = true;
                        self.tracker.stop();
                        self.drain_tracker_only();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Err(e) => self.install_error = Some(e),
                },
                Err(e) => self.install_error = Some(e),
            }
        }

        while let Ok(ev) = self.tracker_rx.try_recv() {
            match ev {
                TrackerEvent::Active(list) => {
                    self.active = list;
                    self.sync_tray();
                }
                TrackerEvent::SessionEnded { detected, started_at, ended_at } => {
                    if let Ok(gid) = self.store.upsert_game(
                        &detected.exe_name,
                        &detected.exe_path,
                        &detected.title,
                        detected.launcher,
                        &detected.category,
                        started_at,
                    ) {
                        let _ = self.store.record_session(gid, started_at, ended_at);
                        self.reload();
                    }
                }
            }
        }

        while let Ok(ev) = self.sys_rx.try_recv() {
            match ev {
                SysEvent::ShowWindow => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                SysEvent::TogglePause => self.toggle_pause(),
                SysEvent::Quit => {
                    self.quitting = true;
                    self.tracker.stop();
                    self.drain_tracker_only();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn drain_tracker_only(&mut self) {
        while let Ok(ev) = self.tracker_rx.try_recv() {
            if let TrackerEvent::SessionEnded { detected, started_at, ended_at } = ev
                && let Ok(gid) = self.store.upsert_game(
                    &detected.exe_name,
                    &detected.exe_path,
                    &detected.title,
                    detected.launcher,
                    &detected.category,
                    started_at,
                )
            {
                let _ = self.store.record_session(gid, started_at, ended_at);
            }
        }
    }

    fn draw_sidebar(&mut self, ui: &mut Ui) {
        let p = self.p;
        Frame::new().fill(p.sidebar).inner_margin(Margin::symmetric(12, 16)).show(ui, |ui| {
            ui.set_width(188.0);
            ui.set_height(ui.available_height());

            // Brand header matching Kuro's style.
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("記").font(theme::bold(24.0)).color(p.tint));
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Kiro").font(theme::bold(17.0)).color(p.text));
                    ui.label(egui::RichText::new("記録 · kiroku").size(11.0).color(p.faint));
                });
            });
            ui.add_space(18.0);

            let items = [
                (Route::Dashboard, icons::HOUSE, t("Dashboard")),
                (Route::Library, icons::GAME_CONTROLLER, t("Library")),
                (Route::Sessions, icons::CLOCK_COUNTER_CLOCKWISE, t("Sessions")),
                (Route::Analytics, icons::CHART_BAR, t("Analytics")),
                (Route::Settings, icons::GEAR, t("Settings")),
            ];

            for (r, ico, lbl) in items {
                let active = self.route == r || matches!((self.route, r), (Route::Detail(_), Route::Library));
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
                let pt = ui.painter();
                if active {
                    pt.rect_filled(rect, p.round(9), p.tint_soft());
                } else if resp.hovered() {
                    pt.rect_filled(rect, p.round(9), p.hover);
                }
                let color = if active { p.tint } else { p.dim };
                pt.text(
                    pos2(rect.left() + 14.0, rect.center().y),
                    Align2::CENTER_CENTER,
                    ico,
                    theme::icon(18.0),
                    color,
                );
                pt.text(
                    pos2(rect.left() + 34.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    lbl,
                    if active { theme::semibold(13.5) } else { theme::regular(13.5) },
                    if active { p.text } else { p.dim },
                );
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.route = r;
                }
                ui.add_space(2.0);
            }

            // Bottom live status / shortcut hint.
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                if ui
                    .add(
                        egui::Label::new(
                            egui::RichText::new("Ctrl+K  Command palette").size(11.5).color(p.faint),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    self.palette_open = true;
                }
                ui.add_space(6.0);
                let (dot_color, text) = if self.settings.tracking_paused {
                    (p.orange, "Tracking paused")
                } else if !self.active.is_empty() {
                    (p.green, "Game running")
                } else {
                    (p.tint, "Active in background")
                };
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, dot_color);
                    ui.label(egui::RichText::new(text).size(11.5).color(p.dim));
                });
            });
        });
    }

    fn draw_palette(&mut self, ctx: &egui::Context) {
        if !self.palette_open {
            return;
        }
        let p = self.p;
        egui::Window::new("Command Palette")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
            .fixed_size(vec2(460.0, 320.0))
            .frame(
                Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.line))
                    .corner_radius(p.round(14))
                    .inner_margin(Margin::same(14)),
            )
            .show(ctx, |ui| {
                let r = widgets::search_field(ui, &p, &mut self.palette_query, "Jump to a screen or game…");
                r.request_focus();
                ui.add_space(8.0);
                let q = self.palette_query.trim().to_ascii_lowercase();

                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    let nav = [
                        ("Dashboard", Route::Dashboard),
                        ("Library", Route::Library),
                        ("Sessions", Route::Sessions),
                        ("Analytics", Route::Analytics),
                        ("Settings", Route::Settings),
                    ];
                    for (lbl, rt) in nav {
                        if !q.is_empty() && !lbl.to_ascii_lowercase().contains(&q) {
                            continue;
                        }
                        if ui.selectable_label(false, format!("Go to {lbl}")).clicked() {
                            self.route = rt;
                            self.palette_open = false;
                            self.palette_query.clear();
                        }
                    }
                    let games = self.games.clone();
                    for g in games.iter().filter(|g| !g.hidden) {
                        if !q.is_empty() && !g.title.to_ascii_lowercase().contains(&q) {
                            continue;
                        }
                        if ui
                            .selectable_label(
                                false,
                                format!("{}  ({})", g.title, format::duration(g.total_secs)),
                            )
                            .clicked()
                        {
                            self.route = Route::Detail(g.id);
                            self.palette_open = false;
                            self.palette_query.clear();
                        }
                    }
                });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.drain_events(&ctx);

        // Close-to-tray interception.
        if ctx.input(|i| i.viewport().close_requested())
            && !self.quitting
            && self.settings.close_to_tray
            && self.tray.is_some()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        // Ctrl+K / Escape shortcuts.
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::K)) {
            self.palette_open = !self.palette_open;
            self.palette_query.clear();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.palette_open = false;
        }

        // Track system theme changes dynamically when Theme::System is active.
        if let Some(sys) = ctx.system_theme() {
            let dark = sys == egui::Theme::Dark;
            if dark != self.last_system_dark {
                self.last_system_dark = dark;
                if self.settings.theme == kiro_core::Theme::System {
                    self.p = Palette::from_settings(&self.settings, dark);
                    theme::apply(&ctx, &self.p, self.settings.animations);
                }
            }
        }

        let p = self.p;
        let area = ui.available_rect_before_wrap();
        let narrow = area.width() < 700.0;

        if !narrow {
            egui::Panel::left("kiro_sidebar")
                .exact_size(212.0)
                .resizable(false)
                .frame(Frame::new().fill(p.sidebar))
                .show(ui, |ui| self.draw_sidebar(ui));
        } else {
            egui::Panel::bottom("kiro_bottom_bar")
                .frame(Frame::new().fill(p.sidebar).inner_margin(Margin::symmetric(8, 6)))
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        let items = [
                            (Route::Dashboard, icons::HOUSE, "Home"),
                            (Route::Library, icons::GAME_CONTROLLER, "Library"),
                            (Route::Sessions, icons::CLOCK_COUNTER_CLOCKWISE, "Sessions"),
                            (Route::Analytics, icons::CHART_BAR, "Charts"),
                            (Route::Settings, icons::GEAR, "Settings"),
                        ];
                        for (r, ico, lbl) in items {
                            let active = self.route == r;
                            if widgets::button(ui, &p, ico, lbl, active).clicked() {
                                self.route = r;
                            }
                        }
                    });
                });
        }

        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.bg).inner_margin(Margin {
                left: ui::CONTENT_PAD_X,
                right: 0,
                top: 16,
                bottom: 0,
            }))
            .show(ui, |ui| match self.route {
                Route::Dashboard => ui::dashboard::show(self, ui),
                Route::Library => ui::library::show(self, ui),
                Route::Sessions => ui::sessions::show(self, ui),
                Route::Analytics => ui::analytics::show(self, ui),
                Route::Settings => ui::settings::show(self, ui),
                Route::Detail(id) => ui::detail::show(self, ui, id),
            });

        self.draw_palette(&ctx);

        // Toast pill at the bottom center.
        if let Some((ref msg, until)) = self.toast {
            if Instant::now() < until {
                let pt =
                    ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("toast")));
                let g = pt.layout_no_wrap(msg.clone(), theme::semibold(13.0), p.text);
                let pad = vec2(16.0, 9.0);
                let size = g.size() + pad * 2.0;
                let rect = Rect::from_center_size(pos2(area.center().x, area.bottom() - 36.0), size);
                pt.rect_filled(rect, p.round(10), blend(p.raised, p.card, 0.2));
                pt.rect_stroke(rect, p.round(10), Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
                pt.galley(rect.min + pad, g, p.text);
                ctx.request_repaint_after(Duration::from_millis(250));
            } else {
                self.toast = None;
            }
        }
    }

    fn on_exit(&mut self) {
        self.tracker.stop();
        self.drain_tracker_only();
    }
}

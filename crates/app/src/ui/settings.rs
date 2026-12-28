//! Settings screen: Kuro-style grouped cards for Appearance, Tracking, Rules, Data & About.

use eframe::egui::{self, Ui};
use kiro_core::{AppIcon, Corners, Density, Launcher, Theme, Tint};

use crate::app::App;
use crate::widgets::{self, card, fact, note, section, separator};
use crate::{format, icons};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    super::header(app, ui, "Settings", |_, _| {});

    super::scroll(ui, "settings", |ui| {
        ui.set_max_width(ui.available_width().min(740.0));
        let mut s = app.settings.clone();
        let mut changed = false;
        let mut icon_changed = false;

        // Appearance (matching Kuro!)
        section(ui, &p, "Appearance");
        card(ui, &p, |ui| {
            changed |= widgets::select_row(ui, &p, icons::PALETTE, "Theme", &mut s.theme, &Theme::ALL, |t| {
                t.label().to_owned()
            });
            separator(ui, &p);
            changed |=
                widgets::select_row(ui, &p, icons::SPARKLE, "Accent color", &mut s.tint, &Tint::ALL, |t| {
                    t.label().to_owned()
                });
            separator(ui, &p);
            changed |=
                widgets::select_row(ui, &p, icons::SLIDERS, "Density", &mut s.density, &Density::ALL, |d| {
                    d.label().to_owned()
                });
            separator(ui, &p);
            changed |= widgets::select_row(
                ui,
                &p,
                icons::APP_WINDOW,
                "Corners",
                &mut s.corners,
                &Corners::ALL,
                |c| c.label().to_owned(),
            );
            separator(ui, &p);
            if widgets::select_row(ui, &p, icons::RECORD, "App icon", &mut s.icon, &AppIcon::ALL, |i| {
                i.label().to_owned()
            }) {
                changed = true;
                icon_changed = true;
            }
            separator(ui, &p);
            changed |= widgets::toggle_row(ui, &p, icons::EYE, "Higher contrast", &mut s.high_contrast);
            separator(ui, &p);
            changed |= widgets::toggle_row(ui, &p, icons::SPARKLE, "Animations", &mut s.animations);
            separator(ui, &p);
            changed |= widgets::toggle_row(ui, &p, icons::CLOCK, "Use 24-hour clock", &mut s.clock_24h);
        });

        // Background tracking
        section(ui, &p, "Background tracking");
        card(ui, &p, |ui| {
            changed |= widgets::toggle_row(ui, &p, icons::PAUSE, "Pause tracking", &mut s.tracking_paused);
            separator(ui, &p);
            changed |= widgets::toggle_row(
                ui,
                &p,
                icons::MONITOR_PLAY,
                "Auto-detect games in launcher libraries",
                &mut s.auto_detect_launchers,
            );
            separator(ui, &p);
            changed |= widgets::toggle_row(
                ui,
                &p,
                icons::APP_WINDOW,
                "Keep running in system tray when closed",
                &mut s.close_to_tray,
            );
            separator(ui, &p);
            changed |=
                widgets::toggle_row(ui, &p, icons::EYE_SLASH, "Start minimized to tray", &mut s.start_hidden);
            separator(ui, &p);
            changed |= widgets::row(ui, &p, icons::ARROWS_CLOCKWISE, "Scan interval (seconds)", |ui| {
                ui.add(egui::Slider::new(&mut s.poll_interval_secs, 2..=60)).changed()
            });
            separator(ui, &p);
            changed |= widgets::row(ui, &p, icons::CLOCK, "Minimum session length (seconds)", |ui| {
                ui.add(egui::Slider::new(&mut s.min_session_secs, 10..=300)).changed()
            });
        });
        note(
            ui,
            &p,
            "Kiro only checks executable names and paths every few seconds — no window hooks, no overlays, minimal CPU & RAM.",
        );

        // Ignored executables
        section(ui, &p, "Ignored executables");
        card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.new_ignored_exe)
                        .hint_text("e.g. launcher.exe")
                        .desired_width(220.0),
                );
                if widgets::button(ui, &p, icons::PLUS, "Ignore", false).clicked() {
                    let clean = app.new_ignored_exe.trim().to_ascii_lowercase();
                    if !clean.is_empty() && !s.ignored_exes.contains(&clean) {
                        s.ignored_exes.push(clean);
                        app.new_ignored_exe.clear();
                        changed = true;
                    }
                }
            });
            if !s.ignored_exes.is_empty() {
                separator(ui, &p);
                let mut remove_idx = None;
                for (i, exe) in s.ignored_exes.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(exe);
                        if widgets::icon_button_colored(ui, &p, icons::X, "Remove", p.red, false).clicked() {
                            remove_idx = Some(i);
                        }
                    });
                }
                if let Some(i) = remove_idx {
                    s.ignored_exes.remove(i);
                    changed = true;
                }
            }
        });

        // Custom detection rules
        section(ui, &p, "Custom game rules");
        card(ui, &p, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.rule_exe)
                        .hint_text("exe (e.g. game.exe)")
                        .desired_width(150.0),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.rule_title)
                        .hint_text("Display title")
                        .desired_width(150.0),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.rule_cat).hint_text("Category").desired_width(110.0),
                );
                egui::ComboBox::from_id_salt("rule_launcher")
                    .selected_text(app.rule_launcher.label())
                    .show_ui(ui, |ui| {
                        for l in Launcher::ALL {
                            ui.selectable_value(&mut app.rule_launcher, l, l.label());
                        }
                    });
                if widgets::button(ui, &p, icons::PLUS, "Add rule", false).clicked() {
                    app.add_custom_rule();
                }
            });
            let rules = app.custom_rules.clone();
            if !rules.is_empty() {
                separator(ui, &p);
                for (i, r) in rules.iter().enumerate() {
                    if i > 0 {
                        separator(ui, &p);
                    }
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&r.title).strong());
                        ui.label(
                            egui::RichText::new(format!("{} · {}", r.exe_name, r.launcher.label()))
                                .size(12.0)
                                .color(p.dim),
                        );
                        if widgets::icon_button_colored(ui, &p, icons::TRASH, "Remove rule", p.red, false)
                            .clicked()
                        {
                            app.delete_custom_rule(r.id);
                        }
                    });
                }
            }
        });

        // Data export / import
        section(ui, &p, "Data & backup");
        card(ui, &p, |ui| {
            fact(ui, &p, "Database size", &format::bytes(app.store.db_size_bytes()));
            separator(ui, &p);
            ui.horizontal_wrapped(|ui| {
                if widgets::button(ui, &p, icons::DOWNLOAD_SIMPLE, "Export JSON backup", true).clicked() {
                    app.export_json();
                }
                if widgets::button(ui, &p, icons::UPLOAD_SIMPLE, "Import JSON backup", false).clicked() {
                    app.import_json();
                }
                if widgets::button(ui, &p, icons::DOWNLOAD_SIMPLE, "Export games CSV", false).clicked() {
                    app.export_games_csv();
                }
                if widgets::button(ui, &p, icons::DOWNLOAD_SIMPLE, "Export sessions CSV", false).clicked() {
                    app.export_sessions_csv();
                }
            });
        });

        // About
        section(ui, &p, "About");
        card(ui, &p, |ui| {
            fact(ui, &p, "Application", "Kiro 記録 (kiroku)");
            separator(ui, &p);
            fact(ui, &p, "Version", env!("CARGO_PKG_VERSION"));
            separator(ui, &p);
            fact(ui, &p, "Design", "Sister app to Kuro 黒");
            separator(ui, &p);
            fact(ui, &p, "License", "MIT OR Apache-2.0");
        });

        if changed {
            app.apply_settings(s, icon_changed, ui.ctx());
        }
    });
}

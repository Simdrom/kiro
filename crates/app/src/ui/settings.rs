//! Settings screen: Kuro-style grouped cards for Appearance, Tracking, Rules, Data & About.

use eframe::egui::{self, Ui};
use kiro_core::{AppIcon, Corners, Density, Launcher, Theme, Tint};

use crate::app::App;
use crate::i18n::{self, t, tf};
use crate::widgets::{self, card, fact, note, section, separator};
use crate::{format, icons, system, updates};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    super::header(app, ui, t("Settings"), |_, _| {});

    super::scroll(ui, "settings", |ui| {
        ui.set_max_width(ui.available_width().min(740.0));
        let mut s = app.settings.clone();
        let mut changed = false;
        let mut icon_changed = false;

        // Appearance (matching Kuro!)
        section(ui, &p, t("Appearance"));
        card(ui, &p, |ui| {
            changed |= widgets::row(ui, &p, icons::INFO, t("Language"), |ui| {
                let current_name =
                    i18n::LANGUAGES.iter().find(|l| l.code == s.language).map_or(t("System"), |l| l.name);
                let mut picked = false;
                egui::ComboBox::from_id_salt("kiro_language").selected_text(current_name).show_ui(ui, |ui| {
                    if ui.selectable_value(&mut s.language, String::new(), t("System")).changed() {
                        picked = true;
                    }
                    for l in &i18n::LANGUAGES {
                        if ui.selectable_value(&mut s.language, l.code.to_owned(), l.name).changed() {
                            picked = true;
                        }
                    }
                });
                picked
            });
            separator(ui, &p);
            changed |=
                widgets::select_row(ui, &p, icons::PALETTE, t("Theme"), &mut s.theme, &Theme::ALL, |t| {
                    t.label().to_owned()
                });
            separator(ui, &p);
            changed |= widgets::select_row(
                ui,
                &p,
                icons::SPARKLE,
                t("Accent color"),
                &mut s.tint,
                &Tint::ALL,
                |t| t.label().to_owned(),
            );
            separator(ui, &p);
            changed |= widgets::select_row(
                ui,
                &p,
                icons::SLIDERS,
                t("Density"),
                &mut s.density,
                &Density::ALL,
                |d| d.label().to_owned(),
            );
            separator(ui, &p);
            changed |= widgets::select_row(
                ui,
                &p,
                icons::APP_WINDOW,
                t("Corners"),
                &mut s.corners,
                &Corners::ALL,
                |c| c.label().to_owned(),
            );
            separator(ui, &p);
            if widgets::select_row(ui, &p, icons::RECORD, t("App icon"), &mut s.icon, &AppIcon::ALL, |i| {
                i.label().to_owned()
            }) {
                changed = true;
                icon_changed = true;
            }
            separator(ui, &p);
            changed |= widgets::toggle_row(ui, &p, icons::EYE, t("Higher contrast"), &mut s.high_contrast);
            separator(ui, &p);
            changed |= widgets::toggle_row(ui, &p, icons::SPARKLE, t("Animations"), &mut s.animations);
            separator(ui, &p);
            changed |= widgets::toggle_row(ui, &p, icons::CLOCK, t("Use 24-hour clock"), &mut s.clock_24h);
        });

        // Background tracking
        section(ui, &p, t("Background tracking"));
        card(ui, &p, |ui| {
            changed |= widgets::toggle_row(ui, &p, icons::PAUSE, t("Pause tracking"), &mut s.tracking_paused);
            separator(ui, &p);
            changed |= widgets::toggle_row(
                ui,
                &p,
                icons::MONITOR_PLAY,
                t("Auto-detect games in launcher libraries"),
                &mut s.auto_detect_launchers,
            );
            separator(ui, &p);
            changed |= widgets::toggle_row(
                ui,
                &p,
                icons::APP_WINDOW,
                t("Keep running in system tray when closed"),
                &mut s.close_to_tray,
            );
            if system::autostart_supported() {
                separator(ui, &p);
                let mut autostart = system::is_autostart_enabled();
                if widgets::toggle_row(ui, &p, icons::PLAY, t("Start with Windows"), &mut autostart)
                    && let Err(e) = system::set_autostart(autostart, s.start_hidden)
                {
                    app.toast(e);
                }
            }
            separator(ui, &p);
            changed |= widgets::toggle_row(
                ui,
                &p,
                icons::EYE_SLASH,
                t("Start minimized to tray"),
                &mut s.start_hidden,
            );
            separator(ui, &p);
            changed |= widgets::row(ui, &p, icons::ARROWS_CLOCKWISE, t("Scan interval (seconds)"), |ui| {
                ui.add(egui::Slider::new(&mut s.poll_interval_secs, 2..=60)).changed()
            });
            separator(ui, &p);
            changed |= widgets::row(ui, &p, icons::CLOCK, t("Minimum session length (seconds)"), |ui| {
                ui.add(egui::Slider::new(&mut s.min_session_secs, 10..=300)).changed()
            });
        });
        note(
            ui,
            &p,
            t(
                "Kiro only checks executable names and paths every few seconds — no window hooks, no overlays, minimal CPU & RAM.",
            ),
        );

        // Ignored executables
        section(ui, &p, t("Ignored executables"));
        card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.new_ignored_exe)
                        .hint_text(t("e.g. launcher.exe"))
                        .desired_width(220.0),
                );
                if widgets::button(ui, &p, icons::PLUS, t("Ignore"), false).clicked() {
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
                        if widgets::icon_button_colored(ui, &p, icons::X, t("Remove"), p.red, false).clicked()
                        {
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
        section(ui, &p, t("Custom game rules"));
        card(ui, &p, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.rule_exe)
                        .hint_text(t("exe (e.g. game.exe)"))
                        .desired_width(150.0),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.rule_title)
                        .hint_text(t("Display title"))
                        .desired_width(150.0),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.rule_cat)
                        .hint_text(t("Category"))
                        .desired_width(110.0),
                );
                egui::ComboBox::from_id_salt("rule_launcher")
                    .selected_text(app.rule_launcher.label())
                    .show_ui(ui, |ui| {
                        for l in Launcher::ALL {
                            ui.selectable_value(&mut app.rule_launcher, l, l.label());
                        }
                    });
                if widgets::button(ui, &p, icons::PLUS, t("Add rule"), false).clicked() {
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
                        if widgets::icon_button_colored(ui, &p, icons::TRASH, t("Remove rule"), p.red, false)
                            .clicked()
                        {
                            app.delete_custom_rule(r.id);
                        }
                    });
                }
            }
        });

        // Data export / import
        section(ui, &p, t("Data & backup"));
        card(ui, &p, |ui| {
            fact(ui, &p, t("Database size"), &format::bytes(app.store.db_size_bytes()));
            separator(ui, &p);
            ui.horizontal_wrapped(|ui| {
                if widgets::button(ui, &p, icons::DOWNLOAD_SIMPLE, t("Export JSON backup"), true).clicked() {
                    app.export_json();
                }
                if widgets::button(ui, &p, icons::UPLOAD_SIMPLE, t("Import JSON backup"), false).clicked() {
                    app.import_json();
                }
                if widgets::button(ui, &p, icons::DOWNLOAD_SIMPLE, t("Export games CSV"), false).clicked() {
                    app.export_games_csv();
                }
                if widgets::button(ui, &p, icons::DOWNLOAD_SIMPLE, t("Export sessions CSV"), false).clicked()
                {
                    app.export_sessions_csv();
                }
            });
        });

        // About & Updates (matching Kuro!)
        section(ui, &p, t("About"));
        card(ui, &p, |ui| {
            fact(ui, &p, t("Application"), "Kiro 記録 (kiroku)");
            separator(ui, &p);
            let version = if cfg!(debug_assertions) {
                format!("{} (DEBUG)", env!("CARGO_PKG_VERSION"))
            } else {
                env!("CARGO_PKG_VERSION").to_owned()
            };
            widgets::row(ui, &p, icons::INFO, t("Version"), |ui| {
                let label = if app.update_checking { t("Checking…") } else { t("Check for updates") };
                let b = ui.add_enabled_ui(!app.update_checking, |ui| {
                    widgets::button(ui, &p, icons::ARROWS_CLOCKWISE, label, false)
                });
                if b.inner.clicked() {
                    app.check_updates(ui.ctx());
                }
                ui.label(egui::RichText::new(version).color(p.dim));
            });
            separator(ui, &p);
            widgets::row(ui, &p, icons::ARROW_SQUARE_OUT, t("Website"), |ui| {
                if widgets::button(ui, &p, icons::ARROW_SQUARE_OUT, t("Open"), false).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(updates::WEBSITE));
                }
            });
            separator(ui, &p);
            changed |= widgets::toggle_row(
                ui,
                &p,
                icons::ARROWS_CLOCKWISE,
                t("Check for new versions"),
                &mut s.check_updates,
            );
            if let Some(u) = app.update.clone() {
                separator(ui, &p);
                let install = app.installable && u.installable();
                widgets::row(ui, &p, icons::SPARKLE, &tf("Kiro {} is available", &[&u.version]), |ui| {
                    if install {
                        let label = if app.installing { t("Downloading…") } else { t("Install now") };
                        let b = ui.add_enabled_ui(!app.installing, |ui| {
                            widgets::button(ui, &p, icons::DOWNLOAD_SIMPLE, label, true)
                        });
                        if b.inner.clicked() {
                            app.install_update(ui.ctx());
                        }
                    }
                    if widgets::button(ui, &p, icons::ARROW_SQUARE_OUT, t("Download"), !install).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(&u.url));
                    }
                    if widgets::button(ui, &p, "", t("Skip this version"), false).clicked() {
                        app.skip_update(u.version.clone());
                    }
                });
            }
            separator(ui, &p);
            fact(ui, &p, t("Design"), "Sister app to Kuro 黒");
            separator(ui, &p);
            fact(ui, &p, t("License"), "MIT OR Apache-2.0");
        });
        match app.update_result {
            Some(true) => note(ui, &p, t("Kiro is up to date.")),
            Some(false) => note(ui, &p, t("Could not check for new versions. Try again later.")),
            None => {}
        }
        if let Some(e) = app.update.as_ref().and(app.install_error.as_ref()) {
            note(ui, &p, &tf("The update could not be installed: {}", &[e]));
        } else if app.update.as_ref().is_some_and(|u| app.installable && u.installable()) {
            note(ui, &p, t("Kiro closes, updates and opens again by itself."));
        }
        note(
            ui,
            &p,
            t(
                "Kiro asks GitHub about once a day whether a newer version is out. Nothing about you or your data is sent.",
            ),
        );

        if changed {
            app.apply_settings(s, icon_changed, ui.ctx());
        }
    });
}

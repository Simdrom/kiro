//! Game detail view: hero banner, stats, 14-day chart, editable metadata and session history.

use eframe::egui::{self, Align, Align2, Layout, Ui, vec2};
use kiro_core::{CustomRule, Game, GameStatus, Launcher, stats};

use crate::app::{App, Route};
use crate::theme::{self, blend};
use crate::widgets::{self, card, fact, kpi_card, section, separator};
use crate::{format, icons};

const PRESET_CATEGORIES: &[&str] = &[
    "Action",
    "Adventure",
    "Card / Board",
    "Co-op",
    "Fighting",
    "FPS",
    "Horror",
    "Indie",
    "MMORPG",
    "MOBA",
    "Platformer",
    "Puzzle",
    "Racing",
    "Roguelike",
    "RPG",
    "Sandbox",
    "Shooter",
    "Simulation",
    "Sports",
    "Strategy",
    "Survival",
];

fn category_options(games: &[Game], rules: &[CustomRule]) -> Vec<String> {
    let mut opts: Vec<String> = Vec::new();
    let mut push_unique = |raw: &str| {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && !opts.iter().any(|existing| existing.eq_ignore_ascii_case(trimmed)) {
            opts.push(trimmed.to_owned());
        }
    };
    for cat in PRESET_CATEGORIES {
        push_unique(cat);
    }
    for g in games {
        push_unique(&g.category);
    }
    for r in rules {
        push_unique(&r.category);
    }
    opts.sort_by_key(|a| a.to_ascii_lowercase());
    opts
}

fn category_picker(
    ui: &mut Ui,
    game_id: i64,
    games: &[Game],
    rules: &[CustomRule],
    value: &mut String,
) -> bool {
    let mut changed = false;
    let current = value.trim().to_owned();
    let selected_label = if current.is_empty() { "Uncategorized" } else { current.as_str() };
    let options = category_options(games, rules);

    egui::ComboBox::from_id_salt(("det_category", game_id))
        .selected_text(selected_label)
        .height(360.0)
        .width(150.0)
        .show_ui(ui, |ui| {
            if ui.selectable_label(current.is_empty(), "Uncategorized").clicked() && !current.is_empty() {
                value.clear();
                changed = true;
            }
            ui.separator();
            for opt in options {
                let is_selected = current.eq_ignore_ascii_case(&opt);
                if ui.selectable_label(is_selected, &opt).clicked() && current != opt {
                    *value = opt;
                    changed = true;
                }
            }
        });

    let draft_id = egui::Id::unique(("det_category_draft", game_id));
    let mut draft = ui.data_mut(|d| d.get_temp::<String>(draft_id).unwrap_or_default());
    let resp = ui.add(egui::TextEdit::singleline(&mut draft).hint_text("Custom…").desired_width(120.0));
    let commit = resp.lost_focus() && !draft.trim().is_empty();
    if commit {
        let trimmed = draft.trim().to_owned();
        if value.trim() != trimmed {
            *value = trimmed;
            changed = true;
        }
        draft.clear();
    }
    ui.data_mut(|d| {
        if draft.is_empty() {
            d.remove::<String>(draft_id);
        } else {
            d.insert_temp(draft_id, draft);
        }
    });

    changed
}

pub fn show(app: &mut App, ui: &mut Ui, game_id: i64) {
    let p = app.p;
    let now = format::now_unix();
    let Some(game) = app.games.iter().find(|g| g.id == game_id).cloned() else {
        app.route = Route::Library;
        return;
    };

    super::header(app, ui, &game.title, |app, ui| {
        if widgets::button(ui, &p, icons::CARET_LEFT, "Library", false).clicked() {
            app.route = Route::Library;
        }
        let pin_lbl = if game.pinned { "Unpin" } else { "Pin" };
        if widgets::button(ui, &p, icons::PUSH_PIN, pin_lbl, false).clicked() {
            let mut updated = game.clone();
            updated.pinned = !updated.pinned;
            app.save_game(updated);
        }
        if widgets::button(ui, &p, icons::TRASH, "Delete", false).clicked() {
            app.delete_game(game.id);
            app.route = Route::Library;
        }
    });

    super::scroll(ui, ("detail", game_id), |ui| {
        let is_live = app.active.iter().any(|a| a.exe_name == game.exe_name);

        // Hero stats row (4 across on wide, 2×2 on narrow) using top-aligned equal-width columns.
        let cols = if ui.available_width() >= 700.0 { 4 } else { 2 };
        let gap = 10.0;
        let kpis = [
            (icons::CLOCK, "Total time", format::duration(game.total_secs), game.launcher.label(), p.tint),
            (
                icons::GAME_CONTROLLER,
                "Sessions",
                game.session_count.to_string(),
                if is_live { "Playing now" } else { &game.exe_name },
                if is_live { p.green } else { p.orange },
            ),
            (icons::CHART_BAR, "Average", format::duration(game.avg_session_secs()), "Per session", p.green),
            (
                icons::CALENDAR,
                "Last played",
                format::relative(game.last_played_at, now),
                game.status.label(),
                p.status(game.status),
            ),
        ];
        for (ri, row) in kpis.chunks(cols).enumerate() {
            if ri > 0 {
                ui.add_space(gap);
            }
            ui.columns(cols, |col_uis| {
                for (ci, (ico, lbl, val, sub, color)) in row.iter().enumerate() {
                    kpi_card(&mut col_uis[ci], &p, ico, lbl, val, sub, *color);
                }
            });
        }

        // 14-day playtime chart for this game.
        section(ui, &p, "Last 14 days");
        card(ui, &p, |ui| {
            let series = stats::daily_series(&app.sessions, 14, now, Some(game.id));
            let pts: Vec<(String, i64)> = series.into_iter().map(|d| (d.label, d.secs)).collect();
            super::column_chart(ui, &p, &pts, 160.0, p.status(game.status), 2);
        });

        // Edit metadata.
        section(ui, &p, "Details & editing");
        card(ui, &p, |ui| {
            let mut edited = game.clone();
            let mut changed = false;

            ui.horizontal_wrapped(|ui| {
                ui.add_sized([90.0, 28.0], egui::Label::new("Title"));
                let w = (ui.available_width() - 8.0).clamp(160.0, 320.0);
                if ui.add(egui::TextEdit::singleline(&mut edited.title).desired_width(w)).lost_focus()
                    && edited.title != game.title
                {
                    changed = true;
                }
            });
            separator(ui, &p);
            ui.horizontal_wrapped(|ui| {
                ui.add_sized([90.0, 28.0], egui::Label::new("Status"));
                changed |=
                    widgets::select(ui, "det_status", "Status", &mut edited.status, &GameStatus::ALL, |s| {
                        s.label().to_owned()
                    });
                ui.add_space(12.0);
                ui.label("Launcher");
                changed |= widgets::select(
                    ui,
                    "det_launcher",
                    "Launcher",
                    &mut edited.launcher,
                    &Launcher::ALL,
                    |l| l.label().to_owned(),
                );
            });
            separator(ui, &p);
            ui.horizontal_wrapped(|ui| {
                ui.add_sized([90.0, 28.0], egui::Label::new("Category"));
                changed |= category_picker(ui, game_id, &app.games, &app.custom_rules, &mut edited.category);
                ui.add_space(12.0);
                ui.label("Score");
                let mut sc = edited.score.unwrap_or(0);
                if ui.add(egui::Slider::new(&mut sc, 0..=10).text("/10")).changed() {
                    edited.score = if sc == 0 { None } else { Some(sc) };
                    changed = true;
                }
            });
            separator(ui, &p);
            fact(ui, &p, "Executable", &game.exe_name);
            if !game.exe_path.is_empty() {
                fact(ui, &p, "Path", &game.exe_path);
            }
            separator(ui, &p);
            changed |= widgets::toggle_row(
                ui,
                &p,
                icons::EYE_SLASH,
                "Hide from main library & charts",
                &mut edited.hidden,
            );
            separator(ui, &p);
            ui.label(egui::RichText::new("Notes").size(12.5).color(p.dim));
            if ui
                .add(
                    egui::TextEdit::multiline(&mut edited.notes)
                        .desired_rows(3)
                        .desired_width((ui.available_width() - 4.0).max(120.0)),
                )
                .lost_focus()
                && edited.notes != game.notes
            {
                changed = true;
            }

            if changed {
                app.save_game(edited);
            }
        });

        // Quick manual session logger.
        section(ui, &p, "Log session manually");
        card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                ui.label("Minutes:");
                ui.add(egui::Slider::new(&mut app.manual_minutes, 1..=600));
                if widgets::button(ui, &p, icons::PLUS, "Add session", true).clicked() {
                    let secs = i64::from(app.manual_minutes) * 60;
                    app.record_manual_session(game.id, now - secs, now);
                }
            });
        });

        // Sessions list for this game.
        let mine: Vec<_> = app.sessions.iter().filter(|s| s.game_id == game.id).cloned().collect();
        section(ui, &p, &format!("Sessions ({})", mine.len()));
        card(ui, &p, |ui| {
            if mine.is_empty() {
                widgets::empty(ui, &p, icons::CLOCK, "No sessions recorded yet");
                return;
            }
            for (i, s) in mine.iter().take(50).enumerate() {
                if i > 0 {
                    separator(ui, &p);
                }
                ui.horizontal(|ui| {
                    ui.set_min_height(32.0);
                    ui.label(
                        egui::RichText::new(format::datetime(s.started_at, app.settings.clock_24h))
                            .size(13.0)
                            .color(p.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::icon_button_colored(ui, &p, icons::TRASH, "Delete session", p.red, false)
                            .clicked()
                        {
                            app.delete_session(s.id);
                        }
                        let dur = format::duration(s.duration_secs);
                        let (pill_rect, _) = ui.allocate_exact_size(vec2(72.0, 22.0), egui::Sense::hover());
                        ui.painter().rect_filled(pill_rect, p.round(6), blend(p.card, p.tint, 0.16));
                        ui.painter().text(
                            pill_rect.center(),
                            Align2::CENTER_CENTER,
                            dur,
                            theme::semibold(12.0),
                            p.tint,
                        );
                    });
                });
            }
        });
    });
}

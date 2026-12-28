//! Dashboard screen: live tracking banner, KPIs, daily chart, top games and recent sessions.

use eframe::egui::{self, Align, Align2, CursorIcon, Frame, Layout, Margin, Sense, Ui, vec2};
use kiro_core::stats;

use crate::app::{App, Route};
use crate::theme::{self, blend};
use crate::widgets::{self, card, kpi_card, section, separator};
use crate::{format, icons};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    let now = format::now_unix();
    let paused = app.settings.tracking_paused;

    super::header(app, ui, "Dashboard", |app, ui| {
        if widgets::button(ui, &p, icons::ARROWS_CLOCKWISE, "Scan now", false).clicked() {
            app.tracker.scan_now();
            app.toast("Scanning running processes…");
        }
        let (lbl, ico) = if paused { ("Resume", icons::PLAY) } else { ("Pause", icons::PAUSE) };
        if widgets::button(ui, &p, ico, lbl, paused).clicked() {
            app.toggle_pause();
        }
    });

    let ov = stats::compute_overview(&app.games, &app.sessions, now);

    super::scroll(ui, "dashboard", |ui| {
        // Live tracking status banner.
        if !app.active.is_empty() {
            for a in app.active.clone() {
                Frame::new()
                    .fill(blend(p.card, p.green, if p.dark { 0.16 } else { 0.1 }))
                    .corner_radius(p.round(12))
                    .inner_margin(Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (dot, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                            ui.painter().circle_filled(dot.center(), 5.0, p.green);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("Now playing · {}", a.title))
                                        .font(theme::semibold(14.5))
                                        .color(p.text),
                                );
                                ui.label(
                                    egui::RichText::new(format!("{} · {}", a.launcher.label(), a.exe_name))
                                        .size(12.0)
                                        .color(p.dim),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    egui::RichText::new(format::timer(now - a.started_at))
                                        .font(theme::bold(20.0))
                                        .color(p.green),
                                );
                            });
                        });
                    });
                ui.add_space(8.0);
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        } else {
            Frame::new()
                .fill(p.card)
                .corner_radius(p.round(12))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let color = if paused { p.orange } else { p.tint };
                        ui.label(
                            egui::RichText::new(if paused { icons::PAUSE } else { icons::RECORD })
                                .font(theme::icon_fill(14.0))
                                .color(color),
                        );
                        let msg = if paused {
                            "Tracking paused — games will not be recorded until resumed."
                        } else {
                            "Running quietly in the background — waiting for a game to launch."
                        };
                        ui.label(egui::RichText::new(msg).size(13.0).color(p.dim));
                    });
                });
            ui.add_space(10.0);
        }

        // KPI grid (4 across on wide, 2×2 on narrow) using top-aligned equal-width columns.
        let cols = if ui.available_width() >= 760.0 { 4 } else { 2 };
        let gap = 10.0;
        let kpis = [
            (
                icons::CLOCK,
                "Total playtime",
                format::duration(ov.total_secs),
                format!("{} games tracked", ov.total_games),
                p.tint,
            ),
            (
                icons::CALENDAR,
                "Last 7 days",
                format::duration(ov.week_secs),
                format!("Today: {}", format::duration(ov.today_secs)),
                p.green,
            ),
            (
                icons::GAME_CONTROLLER,
                "Sessions",
                ov.total_sessions.to_string(),
                format!("Avg: {}", format::duration(ov.avg_session_secs)),
                p.orange,
            ),
            (
                icons::FLAME,
                "Current streak",
                format!("{}d", ov.current_streak_days),
                format!("Best: {}d", ov.best_streak_days),
                p.red,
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

        // Daily playtime chart.
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Daily playtime").font(theme::semibold(13.0)).color(p.dim));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut days = app.dash_days;
                if widgets::segmented(ui, &p, &mut days, &[(7, "7d"), (30, "30d"), (90, "90d")]) {
                    app.dash_days = days;
                }
            });
        });
        ui.add_space(4.0);
        card(ui, &p, |ui| {
            let series = stats::daily_series(&app.sessions, app.dash_days, now, None);
            let pts: Vec<(String, i64)> = series.into_iter().map(|d| (d.label, d.secs)).collect();
            let step = match app.dash_days {
                7 => 1,
                30 => 5,
                _ => 15,
            };
            super::column_chart(ui, &p, &pts, 190.0, p.tint, step);
        });

        // Two-column bottom section: Top games + Recent sessions.
        let wide = ui.available_width() >= 760.0;
        if wide {
            ui.add_space(6.0);
            ui.columns(2, |cols| {
                top_games(app, &mut cols[0]);
                recent_sessions(app, &mut cols[1], now);
            });
        } else {
            top_games(app, ui);
            recent_sessions(app, ui, now);
        }
    });
}

fn top_games(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    section(ui, &p, "Top games");
    card(ui, &p, |ui| {
        let mut sorted: Vec<_> = app.games.iter().filter(|g| !g.hidden).cloned().collect();
        sorted.sort_by_key(|a| std::cmp::Reverse(a.total_secs));
        if sorted.is_empty() {
            widgets::empty(ui, &p, icons::GAME_CONTROLLER, "No games recorded yet");
            return;
        }
        let max_secs = sorted.first().map_or(1, |g| g.total_secs).max(1) as f32;
        for (i, g) in sorted.iter().take(6).enumerate() {
            if i > 0 {
                separator(ui, &p);
            }
            let r = ui
                .allocate_response(vec2(ui.available_width(), 34.0), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let pt = ui.painter();
            let rect = r.rect;
            if r.hovered() {
                pt.rect_filled(rect.expand2(vec2(4.0, 0.0)), p.round(6), p.hover);
            }
            let c = rect.center().y;
            let name_w = (rect.width() * 0.42).clamp(90.0, 180.0);
            let val_w = 72.0;
            let l = widgets::galley(ui, &g.title, theme::semibold(13.0), p.text, name_w - 8.0, 1);
            let v =
                widgets::galley(ui, &format::duration(g.total_secs), theme::regular(12.0), p.dim, val_w, 1);
            pt.galley(egui::pos2(rect.left(), c - l.size().y / 2.0), l, p.text);
            pt.galley(egui::pos2(rect.right() - v.size().x, c - v.size().y / 2.0), v, p.dim);
            let track = egui::Rect::from_min_max(
                egui::pos2(rect.left() + name_w, c - 4.0),
                egui::pos2((rect.right() - val_w - 8.0).max(rect.left() + name_w + 10.0), c + 4.0),
            );
            widgets::bar(pt, track, g.total_secs as f32 / max_secs, p.series(i), p.line);
            if r.clicked() {
                app.route = Route::Detail(g.id);
            }
        }
    });
}

fn recent_sessions(app: &mut App, ui: &mut Ui, now: i64) {
    let p = app.p;
    section(ui, &p, "Recent sessions");
    card(ui, &p, |ui| {
        if app.sessions.is_empty() {
            widgets::empty(ui, &p, icons::CLOCK_COUNTER_CLOCKWISE, "No sessions recorded yet");
            return;
        }
        for (i, s) in app.sessions.iter().take(6).enumerate() {
            if i > 0 {
                separator(ui, &p);
            }
            let r = ui
                .allocate_response(vec2(ui.available_width(), 34.0), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let rect = r.rect;
            let pt = ui.painter();
            if r.hovered() {
                pt.rect_filled(rect.expand2(vec2(4.0, 0.0)), p.round(6), p.hover);
            }
            let c = rect.center().y;
            let title_g =
                widgets::galley(ui, &s.game_title, theme::regular(13.0), p.text, rect.width() * 0.48, 1);
            pt.galley(egui::pos2(rect.left(), c - title_g.size().y / 2.0), title_g, p.text);
            let right = format!(
                "{} · {}",
                format::duration(s.duration_secs),
                format::relative(Some(s.ended_at), now)
            );
            pt.text(egui::pos2(rect.right(), c), Align2::RIGHT_CENTER, right, theme::regular(12.0), p.dim);
            if r.clicked() {
                app.route = Route::Detail(s.game_id);
            }
        }
    });
}

//! Deep visual analytics: weekday/hour charts, 7×24 heatmap, donut breakdown, histogram & shares.

use eframe::egui::Ui;
use kiro_core::stats;

use crate::app::App;
use crate::widgets::{self, card, fact, section, separator};
use crate::{format, icons};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    let now = format::now_unix();

    super::header(app, ui, "Analytics", |_, _| {});

    let ov = stats::compute_overview(&app.games, &app.sessions, now);

    super::scroll(ui, "analytics", |ui| {
        if app.sessions.is_empty() && app.games.is_empty() {
            widgets::empty(
                ui,
                &p,
                icons::CHART_BAR,
                "Nothing to analyze yet — play a game to start tracking",
            );
            return;
        }

        // Overview facts card.
        section(ui, &p, "Summary");
        card(ui, &p, |ui| {
            fact(ui, &p, "Total playtime", &format::duration(ov.total_secs));
            separator(ui, &p);
            fact(ui, &p, "Last 30 days", &format::duration(ov.month_secs));
            separator(ui, &p);
            fact(
                ui,
                &p,
                "Games tracked / Completed",
                &format!("{} / {}", ov.total_games, ov.completed_games),
            );
            separator(ui, &p);
            fact(ui, &p, "Average session", &format::duration(ov.avg_session_secs));
            if ov.longest_session_secs > 0 {
                separator(ui, &p);
                fact(
                    ui,
                    &p,
                    "Longest session",
                    &format!("{} ({})", format::duration(ov.longest_session_secs), ov.longest_session_game),
                );
            }
            if let Some(avg) = ov.avg_score {
                separator(ui, &p);
                fact(ui, &p, "Average score", &format!("{avg:.2} / 10"));
            }
        });

        // 7 × 24 activity heatmap.
        section(ui, &p, "Activity heatmap (day × hour)");
        card(ui, &p, |ui| {
            let grid = stats::weekday_hour_heatmap(&app.sessions);
            super::heatmap_7x24(ui, &p, &grid);
        });

        // Weekday & Hourly charts side by side on wide screens.
        let wide = ui.available_width() >= 760.0;
        let wd = stats::weekday_totals(&app.sessions);
        const WD_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let wd_pts: Vec<(String, i64)> =
            wd.iter().enumerate().map(|(i, &v)| (WD_NAMES[i].to_owned(), v)).collect();

        let hr = stats::hourly_totals(&app.sessions);
        let hr_pts: Vec<(String, i64)> =
            hr.iter().enumerate().map(|(i, &v)| (format!("{i:02}"), v)).collect();

        if wide {
            ui.columns(2, |cols| {
                section(&mut cols[0], &p, "By day of week");
                card(&mut cols[0], &p, |ui| super::column_chart(ui, &p, &wd_pts, 165.0, p.tint, 1));

                section(&mut cols[1], &p, "By hour of day");
                card(&mut cols[1], &p, |ui| super::column_chart(ui, &p, &hr_pts, 165.0, p.green, 3));
            });
        } else {
            section(ui, &p, "By day of week");
            card(ui, &p, |ui| super::column_chart(ui, &p, &wd_pts, 165.0, p.tint, 1));

            section(ui, &p, "By hour of day");
            card(ui, &p, |ui| super::column_chart(ui, &p, &hr_pts, 165.0, p.green, 3));
        }

        // Session length histogram.
        section(ui, &p, "Session length distribution");
        card(ui, &p, |ui| {
            let hist = stats::session_histogram(&app.sessions);
            let max_c = hist.counts.iter().copied().max().unwrap_or(1).max(1) as f32;
            for (i, (lbl, &cnt)) in hist.labels.iter().zip(hist.counts.iter()).enumerate() {
                if i > 0 {
                    separator(ui, &p);
                }
                widgets::bar_row(ui, &p, lbl, cnt as f32, max_c, &format!("{cnt} sessions"), p.orange);
            }
        });

        // Launcher donut + Category shares.
        let launchers = stats::shares_by_launcher(&app.games);
        if !launchers.is_empty() {
            section(ui, &p, "By launcher");
            card(ui, &p, |ui| {
                let slices: Vec<_> = launchers
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (s.name.clone(), s.secs, p.series(i)))
                    .collect();
                super::donut_chart(ui, &p, &slices, 160.0);
            });
        }

        let categories = stats::shares_by_category(&app.games);
        if !categories.is_empty() {
            section(ui, &p, "By category");
            card(ui, &p, |ui| {
                let most = categories.first().map_or(1, |c| c.secs).max(1) as f32;
                for (i, c) in categories.iter().take(10).enumerate() {
                    if i > 0 {
                        separator(ui, &p);
                    }
                    widgets::bar_row(
                        ui,
                        &p,
                        &c.name,
                        c.secs as f32,
                        most,
                        &format!("{} · {}", format::duration(c.secs), c.count),
                        p.series(i),
                    );
                }
            });
        }

        let statuses = stats::shares_by_status(&app.games);
        if !statuses.is_empty() {
            section(ui, &p, "By status");
            card(ui, &p, |ui| {
                let most = statuses.first().map_or(1, |c| c.secs).max(1) as f32;
                for (i, s) in statuses.iter().enumerate() {
                    if i > 0 {
                        separator(ui, &p);
                    }
                    widgets::bar_row(
                        ui,
                        &p,
                        &s.name,
                        s.secs as f32,
                        most,
                        &format!("{} · {}", format::duration(s.secs), s.count),
                        p.series(i),
                    );
                }
            });
        }
    });
}

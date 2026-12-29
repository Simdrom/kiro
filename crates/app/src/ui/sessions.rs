//! Full filterable session history table with CSV/JSON export.

use eframe::egui::{self, Align2, CursorIcon, Sense, Ui, pos2, vec2};
use kiro_core::{Launcher, Period};

use crate::app::{App, Route};
use crate::theme::{self, blend};
use crate::widgets::{self, card, separator};
use crate::{format, icons};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    let now = format::now_unix();

    super::header(app, ui, "Sessions", |app, ui| {
        if widgets::button(ui, &p, icons::DOWNLOAD_SIMPLE, "Export CSV", false).clicked() {
            app.export_sessions_csv();
        }
    });

    let rows: Vec<_> = super::pad_right(ui, |ui| {
        // Filters bar.
        ui.horizontal_wrapped(|ui| {
            widgets::search_field(ui, &p, &mut app.session_filter.query, "Filter by game or launcher…");
            egui::ComboBox::from_id_salt("sess_launcher")
                .selected_text(app.session_filter.launcher.map_or("All launchers", Launcher::label))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.session_filter.launcher, None, "All launchers");
                    for l in Launcher::ALL {
                        ui.selectable_value(&mut app.session_filter.launcher, Some(l), l.label());
                    }
                });
            egui::ComboBox::from_id_salt("sess_period")
                .selected_text(app.session_filter.period.label())
                .show_ui(ui, |ui| {
                    for per in Period::ALL {
                        ui.selectable_value(&mut app.session_filter.period, per, per.label());
                    }
                });
            ui.add(egui::Slider::new(&mut app.session_filter.min_minutes, 0..=180).text("min+"));
        });

        let rows: Vec<_> = app.session_filter.apply(&app.sessions, now).into_iter().cloned().collect();
        let total_secs: i64 = rows.iter().map(|s| s.duration_secs).sum();

        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(format!("{} sessions · {}", rows.len(), format::duration(total_secs)))
                .size(12.5)
                .color(p.dim),
        );
        rows
    });
    ui.add_space(6.0);

    super::scroll(ui, "sessions", |ui| {
        if rows.is_empty() {
            widgets::empty(ui, &p, icons::CLOCK_COUNTER_CLOCKWISE, "No sessions match the current filters");
            return;
        }
        card(ui, &p, |ui| {
            // Exact shared column offsets so header and rows always align pixel-perfectly.
            let full_w = ui.available_width();
            let data_w = (full_w - 40.0).max(200.0);
            let c_game = 0.0;
            let c_launcher = data_w * 0.38;
            let c_started = data_w * 0.54;
            let c_dur = data_w * 0.82;

            // Header row.
            let (h_rect, _) = ui.allocate_exact_size(vec2(full_w, 24.0), Sense::hover());
            let h_pt = ui.painter();
            let hy = h_rect.center().y;
            let hx = h_rect.left();
            for (offset, label) in
                [(c_game, "Game"), (c_launcher, "Launcher"), (c_started, "Started"), (c_dur, "Duration")]
            {
                h_pt.text(pos2(hx + offset, hy), Align2::LEFT_CENTER, label, theme::semibold(12.0), p.dim);
            }
            separator(ui, &p);

            for (i, s) in rows.iter().take(300).enumerate() {
                if i > 0 {
                    separator(ui, &p);
                }
                let mut delete = false;
                let mut open_game = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let (rect, r) = ui.allocate_exact_size(vec2(data_w, 34.0), Sense::click());
                    let pt = ui.painter();
                    if r.hovered() {
                        pt.rect_filled(rect.expand2(vec2(4.0, 0.0)), p.round(6), p.hover);
                    }
                    let y = rect.center().y;
                    let x = rect.left();

                    let g = widgets::galley(
                        ui,
                        &s.game_title,
                        theme::semibold(13.0),
                        p.text,
                        (c_launcher - c_game - 10.0).max(40.0),
                        1,
                    );
                    pt.galley(pos2(x + c_game, y - g.size().y / 2.0), g, p.text);

                    pt.text(
                        pos2(x + c_launcher, y),
                        Align2::LEFT_CENTER,
                        s.launcher.label(),
                        theme::regular(12.5),
                        p.dim,
                    );

                    pt.text(
                        pos2(x + c_started, y),
                        Align2::LEFT_CENTER,
                        format::datetime(s.started_at, app.settings.clock_24h),
                        theme::regular(12.5),
                        p.dim,
                    );

                    widgets::pill(
                        pt,
                        pos2(x + c_dur, y - 10.0),
                        "",
                        &format::duration(s.duration_secs),
                        blend(p.card, p.tint, 0.18),
                        p.tint,
                    );

                    if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        open_game = true;
                    }
                    if widgets::icon_button_colored(ui, &p, icons::TRASH, "Delete", p.red, false).clicked() {
                        delete = true;
                    }
                });
                if open_game {
                    app.route = Route::Detail(s.game_id);
                }
                if delete {
                    app.delete_session(s.id);
                }
            }
        });
    });
}

//! Library screen: search, status chips, launcher/period/sort filters, Cards & Table layouts.

use eframe::egui::{self, Align2, CursorIcon, Frame, Margin, Rect, Sense, Ui, pos2, vec2};
use kiro_core::{Game, GameStatus, Launcher, Period, SortBy};

use crate::app::{App, LibraryLayout, Route};
use crate::exe_icon::IconCache;
use crate::theme::{self, Palette, blend};
use crate::widgets::{self, card, separator};
use crate::{format, icons};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    let now = format::now_unix();

    super::header(app, ui, "Library", |app, ui| {
        if widgets::button(ui, &p, icons::PLUS, "Add game", true).clicked() {
            app.show_add_game = !app.show_add_game;
        }
        let mut layout = app.lib_layout;
        if widgets::segmented(
            ui,
            &p,
            &mut layout,
            &[(LibraryLayout::Cards, "Cards"), (LibraryLayout::Table, "Table")],
        ) {
            app.lib_layout = layout;
        }
    });

    super::pad_right(ui, |ui| {
        // Optional inline "Add game" drawer card.
        if app.show_add_game {
            add_game_card(app, ui);
            ui.add_space(8.0);
        }

        // Status chips bar with counts.
        ui.horizontal_wrapped(|ui| {
            let all_count = app.games.iter().filter(|g| app.filter.include_hidden || !g.hidden).count();
            if widgets::chip(ui, &p, &format!("All  {all_count}"), app.filter.status.is_none()).clicked() {
                app.filter.status = None;
            }
            for st in GameStatus::ALL {
                let cnt = app
                    .games
                    .iter()
                    .filter(|g| (app.filter.include_hidden || !g.hidden) && g.status == st)
                    .count();
                if widgets::chip(ui, &p, &format!("{}  {cnt}", st.label()), app.filter.status == Some(st))
                    .clicked()
                {
                    app.filter.status = if app.filter.status == Some(st) { None } else { Some(st) };
                }
            }
        });

        ui.add_space(6.0);

        // Search + filters row.
        ui.horizontal_wrapped(|ui| {
            widgets::search_field(ui, &p, &mut app.filter.query, "Search title, exe, category…");
            egui::ComboBox::from_id_salt("lib_launcher")
                .selected_text(app.filter.launcher.map_or("All launchers", Launcher::label))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.filter.launcher, None, "All launchers");
                    for l in Launcher::ALL {
                        ui.selectable_value(&mut app.filter.launcher, Some(l), l.label());
                    }
                });
            egui::ComboBox::from_id_salt("lib_period").selected_text(app.filter.period.label()).show_ui(
                ui,
                |ui| {
                    for per in Period::ALL {
                        ui.selectable_value(&mut app.filter.period, per, per.label());
                    }
                },
            );
            egui::ComboBox::from_id_salt("lib_sort").selected_text(app.filter.sort_by.label()).show_ui(
                ui,
                |ui| {
                    for s in SortBy::ALL {
                        ui.selectable_value(&mut app.filter.sort_by, s, s.label());
                    }
                },
            );
            let dir_icon = if app.filter.descending { icons::SORT_DESCENDING } else { icons::SORT_ASCENDING };
            if widgets::icon_button(ui, &p, dir_icon, "Toggle sort direction").clicked() {
                app.filter.descending = !app.filter.descending;
            }
            let hidden_lbl = if app.filter.include_hidden { "Hidden: on" } else { "Hidden: off" };
            if widgets::chip(ui, &p, hidden_lbl, app.filter.include_hidden).clicked() {
                app.filter.include_hidden = !app.filter.include_hidden;
            }
        });
    });

    ui.add_space(8.0);

    let filtered: Vec<Game> = app.filter.apply(&app.games, now).into_iter().cloned().collect();
    let max_secs = filtered.iter().map(|g| g.total_secs).max().unwrap_or(1).max(1) as f32;
    let active_names: Vec<String> = app.active.iter().map(|a| a.exe_name.clone()).collect();

    super::scroll(ui, "library", |ui| {
        if filtered.is_empty() {
            widgets::empty(ui, &p, icons::GAME_CONTROLLER, "No games match the current filters");
            return;
        }
        match app.lib_layout {
            LibraryLayout::Cards => {
                let cols = ((ui.available_width() / 280.0).floor() as usize).clamp(1, 4);
                let gap = 10.0;
                let w = (ui.available_width() - gap * (cols - 1) as f32) / cols as f32;
                for chunk in filtered.chunks(cols) {
                    ui.horizontal(|ui| {
                        for (idx, g) in chunk.iter().enumerate() {
                            if idx > 0 {
                                ui.add_space(gap);
                            }
                            let is_live = active_names.contains(&g.exe_name);
                            let tex = app.icon_cache.get(ui.ctx(), &g.exe_path);
                            if game_card(ui, &p, tex, g, w, max_secs, is_live, now) {
                                app.route = Route::Detail(g.id);
                            }
                        }
                    });
                    ui.add_space(gap);
                }
            }
            LibraryLayout::Table => {
                card(ui, &p, |ui| {
                    // Header row aligned to the exact same column fractions as table_row.
                    let (h_rect, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
                    let h_pt = ui.painter();
                    let w = h_rect.width();
                    let hy = h_rect.center().y;
                    let hx = h_rect.left();
                    for (frac, label) in [
                        (0.0, "Game"),
                        (0.34, "Launcher"),
                        (0.48, "Status"),
                        (0.62, "Playtime"),
                        (0.74, "Sessions"),
                        (0.84, "Last played"),
                    ] {
                        h_pt.text(
                            pos2(hx + w * frac, hy),
                            Align2::LEFT_CENTER,
                            label,
                            theme::semibold(12.0),
                            p.dim,
                        );
                    }
                    separator(ui, &p);
                    for (i, g) in filtered.iter().enumerate() {
                        if i > 0 {
                            separator(ui, &p);
                        }
                        let is_live = active_names.contains(&g.exe_name);
                        if table_row(ui, &p, &mut app.icon_cache, g, is_live, now) {
                            app.route = Route::Detail(g.id);
                        }
                    }
                });
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn game_card(
    ui: &mut Ui,
    p: &Palette,
    tex: Option<&egui::TextureHandle>,
    g: &Game,
    width: f32,
    max_secs: f32,
    is_live: bool,
    now: i64,
) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(width, 118.0), Sense::click());
    let pt = ui.painter();
    let bg = if r.hovered() { p.hover } else { p.card };
    pt.rect_filled(rect, p.round(12), bg);
    if is_live {
        pt.rect_stroke(rect, p.round(12), egui::Stroke::new(1.5, p.green), egui::StrokeKind::Inside);
    }

    // Native high-resolution exe icon, falling back to monogram badge.
    let badge = Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(40.0, 40.0));
    if let Some(tex) = tex {
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        egui::Image::new(tex)
            .uv(uv)
            .fit_to_exact_size(badge.size())
            .corner_radius(p.round(9))
            .paint_at(ui, badge);
    } else {
        let badge_bg = p.status(g.status);
        pt.rect_filled(badge, p.round(10), blend(p.card, badge_bg, if p.dark { 0.28 } else { 0.16 }));
        let initial: String = g.title.chars().take(1).collect::<String>().to_uppercase();
        pt.text(badge.center(), Align2::CENTER_CENTER, initial, theme::bold(18.0), badge_bg);
    }

    // Title & subtitle.
    let tx = badge.right() + 10.0;
    let tw = rect.right() - tx - 14.0;
    widgets::paint_text(ui, pos2(tx, rect.top() + 14.0), &g.title, theme::semibold(14.0), p.text, tw, 1);
    let sub = if g.category.is_empty() {
        g.launcher.label().to_owned()
    } else {
        format!("{} · {}", g.launcher.label(), g.category)
    };
    widgets::paint_text(ui, pos2(tx, rect.top() + 34.0), &sub, theme::regular(12.0), p.dim, tw, 1);

    // Playtime bar.
    let track = Rect::from_min_max(
        pos2(rect.left() + 14.0, rect.top() + 68.0),
        pos2(rect.right() - 14.0, rect.top() + 74.0),
    );
    widgets::bar(pt, track, g.total_secs as f32 / max_secs, p.status(g.status), p.line);

    // Bottom pills.
    let mut px = rect.left() + 14.0;
    let py = rect.bottom() - 32.0;
    if is_live {
        let pr =
            widgets::pill(pt, pos2(px, py), icons::RECORD, "LIVE", blend(p.card, p.green, 0.25), p.green);
        px = pr.right() + 6.0;
    } else if g.pinned {
        let pr = widgets::pill(pt, pos2(px, py), icons::PUSH_PIN, "Pin", p.tint_soft(), p.tint);
        px = pr.right() + 6.0;
    }
    widgets::pill(pt, pos2(px, py), "", &format::duration(g.total_secs), p.raised, p.text);

    if let Some(score) = g.score {
        let text = format!("{score}");
        pt.text(
            pos2(rect.right() - 14.0, py + 10.0),
            Align2::RIGHT_CENTER,
            format!("★ {text}"),
            theme::semibold(12.0),
            p.yellow,
        );
    } else {
        pt.text(
            pos2(rect.right() - 14.0, py + 10.0),
            Align2::RIGHT_CENTER,
            format::relative(g.last_played_at, now),
            theme::regular(11.5),
            p.faint,
        );
    }

    r.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn table_row(
    ui: &mut Ui,
    p: &Palette,
    icons_cache: &mut IconCache,
    g: &Game,
    is_live: bool,
    now: i64,
) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let pt = ui.painter();
    if r.hovered() {
        pt.rect_filled(rect.expand2(vec2(4.0, 0.0)), p.round(6), p.hover);
    }
    let w = rect.width();
    let y = rect.center().y;
    let mut x = rect.left();

    // Small crisp exe icon next to the title.
    let icon_rect = Rect::from_center_size(pos2(x + 12.0, y), vec2(22.0, 22.0));
    if let Some(tex) = icons_cache.get(ui.ctx(), &g.exe_path) {
        egui::Image::new(tex)
            .fit_to_exact_size(icon_rect.size())
            .corner_radius(p.round(5))
            .paint_at(ui, icon_rect);
    } else {
        let badge_bg = p.status(g.status);
        pt.rect_filled(icon_rect, p.round(5), blend(p.card, badge_bg, if p.dark { 0.28 } else { 0.16 }));
        let initial: String = g.title.chars().take(1).collect::<String>().to_uppercase();
        pt.text(icon_rect.center(), Align2::CENTER_CENTER, initial, theme::bold(11.0), badge_bg);
    }
    let title_x = x + 30.0;

    let title_str = if is_live {
        format!("● {}", g.title)
    } else if g.pinned {
        format!("📌 {}", g.title)
    } else {
        g.title.clone()
    };
    let tg = widgets::galley(
        ui,
        &title_str,
        theme::semibold(13.0),
        if is_live { p.green } else { p.text },
        w * 0.34 - 38.0,
        1,
    );
    pt.galley(pos2(title_x, y - tg.size().y / 2.0), tg, p.text);
    x += w * 0.34;

    pt.text(pos2(x, y), Align2::LEFT_CENTER, g.launcher.label(), theme::regular(12.5), p.dim);
    x += w * 0.14;

    widgets::pill(
        pt,
        pos2(x, y - 10.0),
        "",
        g.status.label(),
        blend(p.card, p.status(g.status), 0.2),
        p.status(g.status),
    );
    x += w * 0.14;

    pt.text(pos2(x, y), Align2::LEFT_CENTER, format::duration(g.total_secs), theme::semibold(12.5), p.text);
    x += w * 0.12;

    pt.text(pos2(x, y), Align2::LEFT_CENTER, g.session_count.to_string(), theme::regular(12.5), p.dim);
    x += w * 0.10;

    pt.text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        format::relative(g.last_played_at, now),
        theme::regular(12.0),
        p.faint,
    );

    r.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn add_game_card(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    Frame::new().fill(p.card).corner_radius(p.round(12)).inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.label(egui::RichText::new("Add a game manually").font(theme::semibold(14.0)).color(p.text));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.new_game_title)
                    .hint_text("Title (e.g. Hades II)")
                    .desired_width(180.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut app.new_game_exe)
                    .hint_text("Executable (e.g. hades2.exe)")
                    .desired_width(190.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut app.new_game_cat).hint_text("Category").desired_width(120.0),
            );
            egui::ComboBox::from_id_salt("new_game_launcher")
                .selected_text(app.new_game_launcher.label())
                .show_ui(ui, |ui| {
                    for l in Launcher::ALL {
                        ui.selectable_value(&mut app.new_game_launcher, l, l.label());
                    }
                });
            if widgets::button(ui, &p, icons::CHECK, "Save", true).clicked() {
                app.add_manual_game();
            }
            if widgets::button(ui, &p, icons::X, "Cancel", false).clicked() {
                app.show_add_game = false;
            }
        });
    });
}

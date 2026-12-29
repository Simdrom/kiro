//! Shared UI helpers and modern custom charts built with egui's painter.

pub mod analytics;
pub mod dashboard;
pub mod detail;
pub mod library;
pub mod sessions;
pub mod settings;

use eframe::egui::{self, Align, Align2, Color32, Layout, Rect, Role, Sense, Stroke, Ui, pos2, vec2};

use crate::app::App;
use crate::format;
use crate::theme::{self, Palette, blend};
use crate::widgets;

pub const CONTENT_PAD_X: i8 = 20;

pub fn pad_right<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .inner_margin(egui::Margin { left: 0, right: CONTENT_PAD_X, top: 0, bottom: 0 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn header(app: &mut App, ui: &mut Ui, title: &str, right: impl FnOnce(&mut App, &mut Ui)) {
    let p = app.p;
    pad_right(ui, |ui| {
        ui.horizontal(|ui| {
            ui.set_min_height(40.0);
            widgets::title(ui, &p, title);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| right(app, ui));
        });
    });
    ui.add_space(6.0);
}

pub fn scroll(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, add: impl FnOnce(&mut Ui)) {
    let max_w = (ui.available_width() - f32::from(CONTENT_PAD_X)).max(0.0);
    egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin { left: 0, right: CONTENT_PAD_X, top: 0, bottom: 24 })
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                add(ui);
            });
    });
}

/// Modern vertical column chart with subtle gridlines, rounded bars and hover tooltips.
pub fn column_chart(
    ui: &mut Ui,
    p: &Palette,
    data: &[(String, i64)],
    height: f32,
    accent: Color32,
    show_every: usize,
) {
    let max_val = data.iter().map(|(_, v)| *v).max().unwrap_or(0).max(60);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let pt = ui.painter();

    let (top, bottom) = (rect.top() + 20.0, rect.bottom() - 22.0);
    let plot_h = (bottom - top).max(20.0);

    // Subtle horizontal guide lines at 50% and 100%.
    for frac in [0.0, 0.5, 1.0] {
        let y = bottom - plot_h * frac;
        pt.hline(rect.x_range(), y, Stroke::new(1.0, blend(p.line, p.card, 0.4)));
        if frac > 0.0 {
            let lbl = format::duration((max_val as f32 * frac) as i64);
            pt.text(pos2(rect.left(), y - 2.0), Align2::LEFT_BOTTOM, lbl, theme::regular(10.5), p.faint);
        }
    }

    if data.is_empty() {
        return;
    }

    let left_pad = 40.0;
    let usable_w = (rect.width() - left_pad).max(40.0);
    let slot = usable_w / data.len() as f32;
    let bar_w = (slot * 0.64).clamp(3.0, 38.0);
    let pointer = ui.input(|i| i.pointer.hover_pos());

    let mut hovered: Option<(usize, Rect)> = None;

    for (i, (label, val)) in data.iter().enumerate() {
        let cx = rect.left() + left_pad + slot * (i as f32 + 0.5);
        let frac = (*val as f32 / max_val as f32).clamp(0.0, 1.0);
        let h = if *val > 0 { (plot_h * frac).max(3.0) } else { 2.0 };
        let col = Rect::from_min_max(pos2(cx - bar_w / 2.0, bottom - h), pos2(cx + bar_w / 2.0, bottom));
        let hit = Rect::from_min_max(pos2(cx - slot / 2.0, top), pos2(cx + slot / 2.0, rect.bottom()));
        let is_hover = pointer.is_some_and(|pos| hit.contains(pos));

        let fill = if *val == 0 {
            blend(p.line, p.card, 0.35)
        } else if is_hover {
            blend(accent, Color32::WHITE, 0.16)
        } else if *val == max_val {
            accent
        } else {
            blend(accent, p.card, 0.32)
        };

        pt.rect_filled(col, p.round(4), fill);

        if show_every > 0 && (i % show_every == 0 || i + 1 == data.len()) {
            pt.text(pos2(cx, rect.bottom()), Align2::CENTER_BOTTOM, label, theme::regular(10.5), p.faint);
        }

        if is_hover {
            hovered = Some((i, col));
        }
    }

    if let Some((i, col)) = hovered {
        let (label, val) = &data[i];
        let tip = format!("{label}: {}", format::duration(*val));
        let g = pt.layout_no_wrap(tip, theme::semibold(11.5), p.text);
        let pad = vec2(8.0, 4.0);
        let size = g.size() + pad * 2.0;
        let x = (col.center().x - size.x / 2.0).clamp(rect.left(), (rect.right() - size.x).max(rect.left()));
        let y = (col.top() - size.y - 6.0).max(rect.top() - 4.0);
        let box_rect = Rect::from_min_size(pos2(x, y), size);
        pt.rect_filled(box_rect, p.round(6), p.raised);
        pt.rect_stroke(box_rect, p.round(6), Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
        pt.galley(box_rect.min + pad, g, p.text);
    }
}

/// 7 (Mon–Sun) × 24 (hours) activity heatmap with interactive hover tooltip.
pub fn heatmap_7x24(ui: &mut Ui, p: &Palette, grid: &[[i64; 24]; 7]) {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let max_val = grid.iter().flatten().copied().max().unwrap_or(0).max(60);

    let cell_h = 22.0;
    let gap = 3.0;
    let label_w = 36.0;
    let top_h = 20.0;
    let total_h = top_h + 7.0 * (cell_h + gap);

    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), total_h), Sense::hover());
    let pt = ui.painter();
    let cell_w = ((rect.width() - label_w - 23.0 * gap) / 24.0).max(6.0);
    let pointer = ui.input(|i| i.pointer.hover_pos());

    for hr in (0..24).step_by(3) {
        let x = rect.left() + label_w + hr as f32 * (cell_w + gap) + cell_w / 2.0;
        pt.text(
            pos2(x, rect.top() + 8.0),
            Align2::CENTER_CENTER,
            format!("{hr:02}"),
            theme::regular(10.5),
            p.faint,
        );
    }

    let mut hovered: Option<(usize, usize, Rect)> = None;
    for (d, day_name) in DAYS.iter().enumerate() {
        let y = rect.top() + top_h + d as f32 * (cell_h + gap);
        pt.text(
            pos2(rect.left(), y + cell_h / 2.0),
            Align2::LEFT_CENTER,
            *day_name,
            theme::regular(11.5),
            p.dim,
        );
        for (hr, &val) in grid[d].iter().enumerate() {
            let x = rect.left() + label_w + hr as f32 * (cell_w + gap);
            let cell = Rect::from_min_size(pos2(x, y), vec2(cell_w, cell_h));
            let t = if val <= 0 { 0.0 } else { (val as f32 / max_val as f32).sqrt().clamp(0.18, 1.0) };
            let fill = if val <= 0 { blend(p.raised, p.card, 0.2) } else { blend(p.card, p.tint, t) };
            pt.rect_filled(cell, p.round(4), fill);
            if pointer.is_some_and(|pos| cell.contains(pos)) {
                pt.rect_stroke(cell, p.round(4), Stroke::new(1.5, p.text), egui::StrokeKind::Inside);
                hovered = Some((d, hr, cell));
            }
        }
    }

    if let Some((d, hr, cell)) = hovered {
        let tip = format!("{} {:02}:00 — {}", DAYS[d], hr, format::duration(grid[d][hr]));
        let g = pt.layout_no_wrap(tip, theme::semibold(11.5), p.text);
        let pad = vec2(8.0, 4.0);
        let size = g.size() + pad * 2.0;
        let x = (cell.center().x - size.x / 2.0).clamp(rect.left(), (rect.right() - size.x).max(rect.left()));
        let y = (cell.top() - size.y - 6.0).max(rect.top());
        let box_rect = Rect::from_min_size(pos2(x, y), size);
        pt.rect_filled(box_rect, p.round(6), p.raised);
        pt.rect_stroke(box_rect, p.round(6), Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
        pt.galley(box_rect.min + pad, g, p.text);
    }
}

/// Crisp segmented ring / donut chart with centered total and side legend.
pub fn donut_chart(ui: &mut Ui, p: &Palette, slices: &[(String, i64, Color32)], size: f32) {
    let total: i64 = slices.iter().map(|(_, v, _)| *v).sum();
    ui.horizontal(|ui| {
        let (rect, r) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        widgets::label_a11y(&r, Role::Image, "Distribution chart");
        let pt = ui.painter();
        let center = rect.center();
        let outer = size * 0.46;
        let inner = outer * 0.64;

        if total <= 0 {
            pt.circle_stroke(center, (outer + inner) / 2.0, Stroke::new(outer - inner, p.line));
        } else {
            let mut angle = -std::f32::consts::FRAC_PI_2;
            for (_, val, color) in slices {
                if *val <= 0 {
                    continue;
                }
                let sweep = (*val as f32 / total as f32) * std::f32::consts::TAU;
                let steps = ((sweep / 0.08).ceil() as usize).max(3);
                let mut pts = Vec::with_capacity(steps * 2 + 2);
                for s in 0..=steps {
                    let a = angle + sweep * (s as f32 / steps as f32);
                    pts.push(center + vec2(a.cos(), a.sin()) * outer);
                }
                for s in (0..=steps).rev() {
                    let a = angle + sweep * (s as f32 / steps as f32);
                    pts.push(center + vec2(a.cos(), a.sin()) * inner);
                }
                let mut mesh = egui::Mesh::default();
                let n = pts.len() as u32 / 2;
                for pt_pos in &pts {
                    mesh.colored_vertex(*pt_pos, *color);
                }
                for i in 0..n.saturating_sub(1) {
                    let a = i;
                    let b = i + 1;
                    let c = (pts.len() as u32) - 1 - i - 1;
                    let d = (pts.len() as u32) - 1 - i;
                    mesh.add_triangle(a, b, c);
                    mesh.add_triangle(a, c, d);
                }
                pt.add(mesh);
                angle += sweep;
            }
        }

        pt.text(
            center - vec2(0.0, 7.0),
            Align2::CENTER_CENTER,
            format::duration(total),
            theme::bold(17.0),
            p.text,
        );
        pt.text(center + vec2(0.0, 12.0), Align2::CENTER_CENTER, "Total", theme::regular(11.0), p.faint);

        ui.add_space(16.0);
        ui.vertical(|ui| {
            for (name, val, color) in slices.iter().take(6) {
                let pct = if total > 0 { (*val as f32 / total as f32) * 100.0 } else { 0.0 };
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.5, *color);
                    ui.label(egui::RichText::new(name).size(13.0).color(p.text));
                    ui.label(
                        egui::RichText::new(format!("{} · {:.0}%", format::duration(*val), pct))
                            .size(12.0)
                            .color(p.dim),
                    );
                });
            }
        });
    });
}

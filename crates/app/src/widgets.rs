//! Reusable interface pieces — sister widgets to Kuro.
#![allow(dead_code)]

use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Galley, Layout, Margin, Painter,
    Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::icons;
use crate::theme::{self, Palette, blend};

pub fn label_a11y(r: &Response, kind: Role, text: &str) {
    r.widget_info(|| WidgetInfo::labeled(kind, true, text));
}

pub fn focus_ring(ui: &Ui, p: &Palette, r: &Response, radius: u8) {
    if r.has_focus() {
        ui.painter().rect_stroke(
            r.rect.expand(2.0),
            CornerRadius::same(p.rad(radius.saturating_add(2))),
            Stroke::new(2.0, p.tint),
            StrokeKind::Outside,
        );
    }
}

pub fn title(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(egui::RichText::new(text).font(theme::bold(26.0)).color(p.text));
}

pub fn section(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(p.space(12.0));
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        ui.label(egui::RichText::new(text).font(theme::semibold(13.0)).color(p.dim));
    });
    ui.add_space(1.0);
}

pub fn dim(ui: &mut Ui, p: &Palette, text: impl Into<String>) -> Response {
    ui.label(egui::RichText::new(text).size(12.5).color(p.dim))
}

pub fn note(ui: &mut Ui, p: &Palette, text: &str) {
    Frame::new().inner_margin(Margin::symmetric(12, 2)).show(ui, |ui| {
        ui.add(egui::Label::new(egui::RichText::new(text).size(12.0).color(p.faint)).wrap());
    });
}

/// A rounded group card matching Kuro's exact surface style.
pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(p.card)
        .corner_radius(p.round(12))
        .inner_margin(Margin::symmetric(14, p.space(10.0) as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn separator(ui: &mut Ui, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, p.line));
}

/// `icon label ......... right`
pub fn row<R>(ui: &mut Ui, p: &Palette, icon: &str, label: &str, right: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.set_min_height(p.space(32.0));
        if !icon.is_empty() {
            ui.add_sized(
                [22.0, 22.0],
                egui::Label::new(egui::RichText::new(icon).font(theme::icon(18.0)).color(p.tint)),
            );
        }
        let width = (ui.available_width() * 0.62).max(90.0);
        ui.scope(|ui| {
            ui.set_max_width(width);
            ui.add(egui::Label::new(label).wrap());
        });
        ui.with_layout(Layout::right_to_left(Align::Center), right).inner
    })
    .inner
}

/// A read-only fact row.
pub fn fact(ui: &mut Ui, p: &Palette, label: &str, value: &str) {
    // Long values (like Windows exe paths) get their own line so they never stretch the card.
    if value.chars().count() > 36 && ui.available_width() < 620.0 {
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width());
            ui.label(label);
            let v = egui::RichText::new(value).size(12.0).color(p.dim);
            ui.add(egui::Label::new(v).wrap().selectable(true));
        });
        return;
    }
    ui.horizontal(|ui| {
        ui.set_min_height(p.space(28.0));
        ui.label(label);
        let max_val_w = (ui.available_width() - 12.0).max(80.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.set_max_width(max_val_w);
            let v = egui::RichText::new(value).color(p.dim);
            ui.add(egui::Label::new(v).wrap().selectable(true).halign(Align::RIGHT));
        });
    });
}

pub fn toggle(ui: &mut Ui, p: &Palette, on: &mut bool, label: &str) -> Response {
    let (rect, mut r) = ui.allocate_exact_size(vec2(44.0, 26.0), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    let value = *on;
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, value, label));
    let t = ui.ctx().animate_bool(r.id, *on);
    let fill = blend(p.raised, p.green, t);
    ui.painter().rect_filled(rect, p.round(13), fill);
    ui.painter().rect_stroke(
        rect,
        p.round(13),
        Stroke::new(1.0, blend(p.faint, fill, t)),
        StrokeKind::Inside,
    );
    let x = egui::lerp(rect.left() + 13.0..=rect.right() - 13.0, t);
    ui.painter().circle_filled(pos2(x, rect.center().y), 10.5, Color32::WHITE);
    focus_ring(ui, p, &r, 13);
    r.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn toggle_row(ui: &mut Ui, p: &Palette, icon: &str, label: &str, on: &mut bool) -> bool {
    row(ui, p, icon, label, |ui| toggle(ui, p, on, label).changed())
}

pub fn icon_button(ui: &mut Ui, p: &Palette, icon: &str, label: &str) -> Response {
    icon_button_colored(ui, p, icon, label, p.tint, true)
}

pub fn icon_button_colored(
    ui: &mut Ui,
    p: &Palette,
    icon: &str,
    label: &str,
    color: Color32,
    fill: bool,
) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    label_a11y(&r, Role::Button, label);
    let bg = if r.is_pointer_button_down_on() {
        blend(p.tint_soft(), p.tint, 0.2)
    } else if r.hovered() {
        blend(p.tint_soft(), p.tint, 0.1)
    } else if fill {
        p.tint_soft()
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, p.round(9), bg);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, theme::icon(17.0), color);
    focus_ring(ui, p, &r, 9);
    r.on_hover_text(label).on_hover_cursor(CursorIcon::PointingHand)
}

pub fn button(ui: &mut Ui, p: &Palette, icon: &str, label: &str, primary: bool) -> Response {
    let fg = if primary { Color32::WHITE } else { p.tint };
    let text = galley(ui, label, theme::semibold(13.5), fg, f32::INFINITY, 1);
    let w = text.size().x + 26.0 + if icon.is_empty() { 0.0 } else { 23.0 };
    let (rect, r) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    label_a11y(&r, Role::Button, label);
    let base = if primary { p.fill } else { p.tint_soft() };
    let bg = if r.hovered() { blend(base, if primary { Color32::BLACK } else { p.text }, 0.1) } else { base };
    ui.painter().rect_filled(rect, p.round(9), bg);
    let mut x = rect.left() + 13.0;
    if !icon.is_empty() {
        ui.painter().text(pos2(x + 8.0, rect.center().y), Align2::CENTER_CENTER, icon, theme::icon(16.0), fg);
        x += 23.0;
    }
    ui.painter().galley(pos2(x, rect.center().y - text.size().y / 2.0), text, fg);
    focus_ring(ui, p, &r, 9);
    r.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn select<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: &mut T,
    options: &[T],
    name: impl Fn(T) -> String,
) -> bool {
    let before = *value;
    let r = egui::ComboBox::from_id_salt(id).selected_text(name(*value)).height(360.0).width(120.0).show_ui(
        ui,
        |ui| {
            for o in options {
                ui.selectable_value(value, *o, name(*o));
            }
        },
    );
    let shown = format!("{label}: {}", name(*value));
    r.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, &shown));
    before != *value
}

pub fn select_row<T: PartialEq + Copy>(
    ui: &mut Ui,
    p: &Palette,
    icon: &str,
    label: &str,
    value: &mut T,
    options: &[T],
    name: impl Fn(T) -> String,
) -> bool {
    row(ui, p, icon, label, |ui| select(ui, label, label, value, options, name))
}

/// Mutually exclusive choices in one capsule.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    p: &Palette,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    let mut changed = false;
    let max_each = if options.iter().all(|(_, s)| s.len() <= 6) { 64.0 } else { 110.0 };
    let total = (ui.available_width() - 4.0).min(options.len() as f32 * max_each).max(1.0);
    let w = total / options.len().max(1) as f32;
    let (bar, base) = ui.allocate_exact_size(vec2(total, 32.0), Sense::hover());
    ui.painter().rect_filled(bar, p.round(9), p.raised);
    for (i, (v, text)) in options.iter().enumerate() {
        let rect = Rect::from_min_size(bar.min + vec2(w * i as f32, 0.0), vec2(w, 32.0)).shrink(2.0);
        let r = ui.interact(rect, base.id.with(i), Sense::click());
        let on = *value == *v;
        r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, *text));
        if on {
            ui.painter().rect_filled(
                rect,
                p.round(7),
                if p.dark { blend(p.raised, p.text, 0.2) } else { p.card },
            );
        }
        let g = galley(ui, text, theme::semibold(12.5), if on { p.text } else { p.dim }, w - 8.0, 1);
        ui.painter().galley(rect.center() - g.size() / 2.0, g, p.text);
        focus_ring(ui, p, &r, 7);
        if r.on_hover_cursor(CursorIcon::PointingHand).clicked() && !on {
            *value = *v;
            changed = true;
        }
    }
    changed
}

pub fn search_field(ui: &mut Ui, p: &Palette, text: &mut String, hint: &str) -> Response {
    let w = ui.available_width().min(260.0);
    let r = ui.add(
        egui::TextEdit::singleline(text).hint_text(hint).desired_width(w).char_limit(200).margin(Margin {
            left: 30,
            right: 28,
            top: 6,
            bottom: 6,
        }),
    );
    ui.painter().text(
        pos2(r.rect.left() + 16.0, r.rect.center().y),
        Align2::CENTER_CENTER,
        icons::MAGNIFYING_GLASS,
        theme::icon(15.0),
        p.dim,
    );
    if !text.is_empty() {
        let x = Rect::from_center_size(pos2(r.rect.right() - 16.0, r.rect.center().y), Vec2::splat(22.0));
        let clear = ui.interact(x, r.id.with("clear"), Sense::click());
        label_a11y(&clear, Role::Button, "Clear");
        ui.painter().text(x.center(), Align2::CENTER_CENTER, icons::X, theme::icon(13.0), p.dim);
        if clear.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            text.clear();
            r.request_focus();
        }
    }
    r
}

pub fn chip(ui: &mut Ui, p: &Palette, label: &str, active: bool) -> Response {
    let fg = if active { Color32::WHITE } else { p.dim };
    let bg = if active { p.fill } else { p.raised };
    let text = galley(ui, label, theme::semibold(12.5), fg, f32::INFINITY, 1);
    let (rect, r) = ui.allocate_exact_size(vec2(text.size().x + 22.0, 28.0), Sense::click());
    label_a11y(&r, Role::Button, label);
    let fill = if r.hovered() && !active { blend(bg, p.text, 0.08) } else { bg };
    ui.painter().rect_filled(rect, p.round(14), fill);
    ui.painter().galley(rect.center() - text.size() / 2.0, text, fg);
    focus_ring(ui, p, &r, 14);
    r.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn galley(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32, rows: usize) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, width.max(1.0));
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = false;
    ui.ctx().fonts_mut(|f| f.layout_job(job))
}

pub fn paint_text(
    ui: &Ui,
    pos: Pos2,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
    rows: usize,
) -> Vec2 {
    let g = galley(ui, text, font, color, width, rows);
    let size = g.size();
    ui.painter().galley(pos, g, color);
    size
}

/// A filled capsule with optional icon.
pub fn pill(pt: &Painter, pos: Pos2, icon: &str, text: &str, fill: Color32, fg: Color32) -> Rect {
    let g = pt.layout_no_wrap(text.to_owned(), theme::semibold(11.5), fg);
    let iw = if icon.is_empty() { 0.0 } else { 15.0 };
    let rect = Rect::from_min_size(pos, vec2(g.size().x + iw + 14.0, 20.0));
    pt.rect_filled(rect, CornerRadius::same(7), fill);
    if !icon.is_empty() {
        pt.text(
            pos2(rect.left() + 12.0, rect.center().y),
            Align2::CENTER_CENTER,
            icon,
            theme::icon_fill(11.5),
            fg,
        );
    }
    pt.galley(pos2(rect.left() + 7.0 + iw, rect.center().y - g.size().y / 2.0), g, fg);
    rect
}

pub fn bar(pt: &Painter, rect: Rect, fraction: f32, fill: Color32, track: Color32) {
    let r = CornerRadius::same((rect.height() / 2.0) as u8);
    pt.rect_filled(rect, r, track);
    let w = rect.width() * fraction.clamp(0.0, 1.0);
    if w > 0.5 {
        pt.rect_filled(Rect::from_min_size(rect.min, vec2(w, rect.height())), r, fill);
    }
}

pub fn empty(ui: &mut Ui, p: &Palette, icon: &str, text: &str) {
    ui.add_space(40.0);
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new(icon).font(theme::icon(44.0)).color(p.faint));
        ui.add_space(4.0);
        ui.label(egui::RichText::new(text).size(14.0).color(p.dim));
    });
}

/// A compact KPI metric card for the dashboard.
pub fn kpi_card(ui: &mut Ui, p: &Palette, icon: &str, label: &str, value: &str, sub: &str, accent: Color32) {
    Frame::new()
        .fill(p.card)
        .corner_radius(p.round(12))
        .inner_margin(Margin::symmetric(14, p.space(12.0) as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let (box_rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                    ui.painter().rect_filled(box_rect, p.round(8), blend(p.card, accent, 0.18));
                    ui.painter().text(
                        box_rect.center(),
                        Align2::CENTER_CENTER,
                        icon,
                        theme::icon(15.0),
                        accent,
                    );
                    ui.label(egui::RichText::new(label).font(theme::semibold(12.5)).color(p.dim));
                });
                ui.add_space(6.0);
                ui.label(egui::RichText::new(value).font(theme::bold(24.0)).color(p.text));
                if !sub.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(sub).size(11.5).color(p.faint)).truncate());
                }
            });
        });
}

/// A crisp horizontal bar row: `label  ▬▬▬▬▬▬▬▬  value`.
pub fn bar_row(ui: &mut Ui, p: &Palette, label: &str, value: f32, max: f32, text: &str, color: Color32) {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    label_a11y(&r, Role::Label, &format!("{label}: {text}"));
    let c = rect.center().y;
    let name_w = (rect.width() * 0.34).clamp(72.0, 200.0);
    let value_w = 94.0;
    let l = galley(ui, label, theme::regular(13.0), p.text, name_w - 8.0, 1);
    let v = galley(ui, text, theme::regular(12.0), p.dim, value_w, 1);
    let pt = ui.painter();
    pt.galley(pos2(rect.left(), c - l.size().y / 2.0), l, p.text);
    pt.galley(pos2(rect.right() - v.size().x, c - v.size().y / 2.0), v, p.dim);
    let track = Rect::from_min_max(
        pos2(rect.left() + name_w, c - 4.0),
        pos2((rect.right() - value_w - 8.0).max(rect.left() + name_w + 10.0), c + 4.0),
    );
    bar(pt, track, value / max.max(1.0), color, p.line);
}

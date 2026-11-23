//! Виджеты в стиле меню: переключатели, чипы, золотые кнопки, карточки.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Frame, Margin, Response, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::theme::*;

/// Переключатель-«тумблер» с подписью и подсказкой под ней.
pub fn toggle_row(ui: &mut Ui, on: &mut bool, label: &str, hint: &str, enabled: bool) -> Response {
    let height = if hint.is_empty() { 34.0 } else { 46.0 };
    let (rect, mut resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    if enabled && resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let p = ui.painter();
    if resp.hovered() && enabled {
        p.rect_filled(rect, CornerRadius::same(4), RAISED);
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let track = egui::Rect::from_center_size(
        egui::pos2(rect.right() - 28.0, rect.center().y),
        Vec2::new(36.0, 18.0),
    );
    let track_col = lerp_color(BORDER_DIM, GOLD_DARK, t);
    p.rect_filled(track, CornerRadius::same(9), track_col);
    p.rect_stroke(track, CornerRadius::same(9), Stroke::new(1.0, lerp_color(BORDER, GOLD, t)), StrokeKind::Inside);
    let knob_x = egui::lerp(track.left() + 9.0..=track.right() - 9.0, t);
    p.circle_filled(egui::pos2(knob_x, track.center().y), 6.5, lerp_color(MUTED, GOLD_LIGHT, t));

    let text_col = if !enabled { DIM } else if *on { GOLD_LIGHT } else { TEXT };
    let left = rect.left() + 10.0;
    if hint.is_empty() {
        p.text(egui::pos2(left, rect.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(14.0), text_col);
    } else {
        p.text(egui::pos2(left, rect.top() + 14.0), Align2::LEFT_CENTER, label, egui::FontId::proportional(14.0), text_col);
        p.text(egui::pos2(left, rect.top() + 32.0), Align2::LEFT_CENTER, hint, egui::FontId::proportional(11.5), DIM);
    }
    resp
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Чип-фильтр: подсвечивается золотом, когда выбран.
pub fn chip(ui: &mut Ui, selected: bool, text: &str) -> Response {
    let (fill, stroke, color) = if selected {
        (SELECTED, GOLD, GOLD_LIGHT)
    } else {
        (Color32::TRANSPARENT, BORDER, MUTED)
    };
    ui.add(
        egui::Button::new(RichText::new(text).color(color).size(13.0))
            .fill(fill)
            .stroke(Stroke::new(1.0, stroke))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(0.0, 26.0)),
    )
}

/// Главная (золотая) кнопка действия.
pub fn gold_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).font(semibold_font(14.5)).color(ON_GOLD))
            .fill(GOLD)
            .stroke(Stroke::new(1.0, GOLD_LIGHT))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(width, 36.0)),
    )
}

/// Вторичная кнопка с тонкой рамкой.
pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(TEXT))
            .fill(RAISED)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

/// Карточка-секция с заголовком засечным шрифтом.
pub fn card<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(BG)
        .stroke(Stroke::new(1.0, BORDER_DIM))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Без растягивания: иначе многострочные подписи выравниваются по ширине.
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                if !title.is_empty() {
                    ui.label(RichText::new(title).font(heading_font(20.0)).color(GOLD_LIGHT));
                    ornament(ui);
                }
                add(ui)
            })
            .inner
        })
        .inner
}

/// Тонкая золотая линия-разделитель с ромбом посередине.
pub fn ornament(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 10.0), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y;
    let c = rect.center().x.min(rect.left() + 120.0);
    p.line_segment([egui::pos2(rect.left(), y), egui::pos2(c - 6.0, y)], Stroke::new(1.0, GOLD_DARK));
    p.line_segment([egui::pos2(c + 6.0, y), egui::pos2(rect.right(), y)], Stroke::new(1.0, BORDER_DIM));
    let d = 3.5;
    p.add(egui::Shape::convex_polygon(
        vec![egui::pos2(c, y - d), egui::pos2(c + d, y), egui::pos2(c, y + d), egui::pos2(c - d, y)],
        GOLD,
        Stroke::NONE,
    ));
}

/// Подпись слева, значение справа.
pub fn kv(ui: &mut Ui, key: &str, value: impl Into<egui::WidgetText>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(value);
        });
    });
}

/// Маленькая плашка (например, «DLC»).
pub fn badge(ui: &mut Ui, text: &str, color: Color32) {
    // Рисуем вручную: Frame в right_to_left-раскладке растягивается на всю высоту строки.
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(10.5), color);
    let size = galley.size() + Vec2::new(10.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, color.gamma_multiply(0.6)), StrokeKind::Inside);
    p.galley(rect.center() - galley.size() / 2.0, galley, color);
}

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).size(11.0).color(DIM));
}

/// Форматирование чисел с пробелами между разрядами: 1 254 300.
pub fn fmt_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('\u{2009}');
        }
        out.push(ch);
    }
    out
}

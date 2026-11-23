//! Оформление в духе интерфейса Elden Ring: тёмный фон, золотые акценты,
//! засечный шрифт заголовков.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, Visuals,
};

pub const BG: Color32 = Color32::from_rgb(0x0e, 0x0d, 0x0b);
pub const PANEL: Color32 = Color32::from_rgb(0x14, 0x12, 0x0f);
pub const RAISED: Color32 = Color32::from_rgb(0x1b, 0x18, 0x13);
pub const SELECTED: Color32 = Color32::from_rgb(0x24, 0x1e, 0x12);
pub const BORDER: Color32 = Color32::from_rgb(0x3a, 0x32, 0x26);
pub const BORDER_DIM: Color32 = Color32::from_rgb(0x26, 0x22, 0x1b);
pub const GOLD: Color32 = Color32::from_rgb(0xc9, 0xa2, 0x4a);
pub const GOLD_LIGHT: Color32 = Color32::from_rgb(0xe8, 0xc8, 0x76);
pub const GOLD_DARK: Color32 = Color32::from_rgb(0x7a, 0x62, 0x2c);
pub const TEXT: Color32 = Color32::from_rgb(0xd9, 0xcf, 0xb8);
pub const MUTED: Color32 = Color32::from_rgb(0x8f, 0x85, 0x6f);
pub const DIM: Color32 = Color32::from_rgb(0x6a, 0x61, 0x52);
pub const ON_GOLD: Color32 = Color32::from_rgb(0x1a, 0x14, 0x08);
pub const GOOD: Color32 = Color32::from_rgb(0x8f, 0xb0, 0x62);
pub const BAD: Color32 = Color32::from_rgb(0xc2, 0x5b, 0x45);

pub const HEADING: &str = "heading";
pub const SEMIBOLD: &str = "semibold";

pub fn heading_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(HEADING.into()))
}

pub fn semibold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

/// Шрифт залитых иконок (звезда избранного, искра в заголовке).
pub fn fill_icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(crate::icons::FILL.into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    };
    add(&mut fonts, "cormorant", include_bytes!("../assets/fonts/CormorantGaramond-SemiBold.ttf"));
    add(&mut fonts, "inter", include_bytes!("../assets/fonts/Inter-Regular.ttf"));
    add(&mut fonts, "inter-semibold", include_bytes!("../assets/fonts/Inter-SemiBold.ttf"));
    add(&mut fonts, "phosphor", include_bytes!("../assets/fonts/Phosphor.ttf"));
    add(&mut fonts, "phosphor-fill", include_bytes!("../assets/fonts/Phosphor-Fill.ttf"));

    // Иконки Phosphor и встроенные шрифты egui — запасные после основного шрифта.
    let mut fallback = vec!["phosphor".to_string()];
    fallback.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    let chain = |first: &str| {
        let mut v = vec![first.to_string()];
        v.extend(fallback.iter().cloned());
        v
    };
    fonts.families.insert(FontFamily::Proportional, chain("inter"));
    fonts.families.insert(FontFamily::Name(HEADING.into()), chain("cormorant"));
    fonts.families.insert(FontFamily::Name(SEMIBOLD.into()), chain("inter-semibold"));
    fonts.families.insert(FontFamily::Name(crate::icons::FILL.into()), chain("phosphor-fill"));
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(11.5)),
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(14.0)),
            (TextStyle::Heading, heading_font(24.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.slider_width = 180.0;
        style.spacing.window_margin = Margin::same(0);
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
        style.interaction.selectable_labels = false;

        let mut v = Visuals::dark();
        v.override_text_color = Some(TEXT);
        v.panel_fill = PANEL;
        v.window_fill = PANEL;
        v.extreme_bg_color = BG;
        v.faint_bg_color = RAISED;
        v.code_bg_color = RAISED;
        v.hyperlink_color = GOLD_LIGHT;
        v.window_stroke = Stroke::new(1.0, BORDER);
        v.window_corner_radius = CornerRadius::same(6);
        v.menu_corner_radius = CornerRadius::same(4);
        v.selection.bg_fill = SELECTED;
        v.selection.stroke = Stroke::new(1.0, GOLD_LIGHT);
        v.text_cursor.stroke = Stroke::new(1.5, GOLD_LIGHT);

        let r = CornerRadius::same(4);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = PANEL;
        w.noninteractive.weak_bg_fill = PANEL;
        w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_DIM);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        w.noninteractive.corner_radius = r;

        w.inactive.bg_fill = RAISED;
        w.inactive.weak_bg_fill = RAISED;
        w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        w.inactive.corner_radius = r;

        w.hovered.bg_fill = SELECTED;
        w.hovered.weak_bg_fill = SELECTED;
        w.hovered.bg_stroke = Stroke::new(1.0, GOLD_DARK);
        w.hovered.fg_stroke = Stroke::new(1.0, GOLD_LIGHT);
        w.hovered.corner_radius = r;
        w.hovered.expansion = 0.0;

        w.active.bg_fill = SELECTED;
        w.active.weak_bg_fill = SELECTED;
        w.active.bg_stroke = Stroke::new(1.0, GOLD);
        w.active.fg_stroke = Stroke::new(1.0, GOLD_LIGHT);
        w.active.corner_radius = r;
        w.active.expansion = 0.0;

        w.open = w.active;
        style.visuals = v;
    });
}

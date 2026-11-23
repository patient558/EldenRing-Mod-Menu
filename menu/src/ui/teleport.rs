//! Вкладка «Телепорт»: благодати по регионам и сохранённые точки.

use eframe::egui::{self, Align, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Vec2};

use super::widgets::{card, ghost_button, gold_button};
use super::{Shared, ToastKind};
use crate::data::{Grace, GRACES};
use crate::game;
use crate::icons;
use crate::settings::NamedPosition;
use crate::theme::*;

#[derive(Default)]
pub struct TeleportTab {
    search: String,
    new_name: String,
}

impl TeleportTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        ui.columns(2, |cols| {
            // Благодати
            let ui = &mut cols[0];
            card(ui, lang.t("Места благодати", "Sites of Grace"), |ui| {
                Frame::new()
                    .fill(PANEL)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(icons::MAGNIFYING_GLASS).color(DIM));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search)
                                    .hint_text(lang.t("Название или регион…", "Name or region…"))
                                    .frame(Frame::NONE)
                                    .desired_width(ui.available_width()),
                            );
                        });
                    });
                ui.add_space(6.0);
                let needle = self.search.trim().to_lowercase();
                // Группируем по региону, регионы — по алфавиту текущего языка.
                let mut groups: Vec<(&str, Vec<&Grace>)> = Vec::new();
                for g in GRACES.iter().filter(|g| {
                    needle.is_empty()
                        || [&g.ru, &g.en, &g.region_ru, &g.region_en]
                            .iter()
                            .any(|t| t.to_lowercase().contains(&needle))
                }) {
                    match groups.iter_mut().find(|(r, _)| *r == g.region(lang)) {
                        Some((_, list)) => list.push(g),
                        None => groups.push((g.region(lang), vec![g])),
                    }
                }
                groups.sort_by(|a, b| a.0.cmp(b.0));

                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for (region, list) in groups {
                        let header = RichText::new(format!("{region}  ·  {}", list.len()))
                            .font(heading_font(17.0))
                            .color(GOLD);
                        egui::CollapsingHeader::new(header)
                            .id_salt(("region", region))
                            .open(if needle.is_empty() { None } else { Some(true) })
                            .show(ui, |ui| {
                                for g in list {
                                    let resp = ui.add(
                                        egui::Button::new(RichText::new(g.name(lang)).color(TEXT))
                                            .fill(egui::Color32::TRANSPARENT)
                                            .stroke(Stroke::NONE)
                                            .min_size(Vec2::new(ui.available_width(), 26.0)),
                                    );
                                    if resp.on_hover_text(lang.t("Телепорт", "Teleport")).clicked() {
                                        if game::warp_to_grace(g.id) {
                                            s.toast(ToastKind::Ok, format!("{} {}", icons::MAP_PIN, g.name(lang)));
                                        } else {
                                            s.not_in_game();
                                        }
                                    }
                                }
                            });
                    }
                });
            });

            // Сохранённые точки
            let ui = &mut cols[1];
            card(ui, lang.t("Сохранённые точки", "Saved positions"), |ui| {
                ui.label(
                    RichText::new(lang.t(
                        "Мгновенное перемещение в пределах текущей локации. Для дальних переходов используйте благодати.",
                        "Instant move within the current area. Use graces for long-distance travel.",
                    ))
                    .size(12.0)
                    .color(DIM),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_name)
                            .hint_text(lang.t("Название точки", "Position name"))
                            .desired_width(ui.available_width() - 130.0),
                    );
                    if gold_button(ui, lang.t("Сохранить", "Save"), 120.0).clicked() {
                        match game::current_position() {
                            Some(position) => {
                                let n = s.settings.saved_positions.len() + 1;
                                let name = if self.new_name.trim().is_empty() {
                                    format!("{} {n}", lang.t("Точка", "Point"))
                                } else {
                                    self.new_name.trim().to_string()
                                };
                                s.settings.saved_positions.push(NamedPosition { name, position });
                                s.save_settings();
                                self.new_name.clear();
                            },
                            None => s.not_in_game(),
                        }
                    }
                });
                ui.add_space(8.0);
                let mut remove = None;
                for (i, p) in s.settings.saved_positions.iter().enumerate() {
                    Frame::new()
                        .fill(PANEL)
                        .stroke(Stroke::new(1.0, BORDER_DIM))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&p.name).color(TEXT));
                                    let [x, y, z, _, _] = p.position.pos;
                                    ui.label(RichText::new(format!("{x:.0}, {y:.0}, {z:.0}")).size(11.5).color(DIM));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button(icons::TRASH).clicked() {
                                        remove = Some(i);
                                    }
                                    if ghost_button(ui, lang.t("Перейти", "Go")).clicked() && !game::load_position(&p.position) {
                                        remove = None;
                                    }
                                });
                            });
                        });
                    ui.add_space(4.0);
                }
                if let Some(i) = remove {
                    s.settings.saved_positions.remove(i);
                    s.save_settings();
                }
            });
        });
    }
}

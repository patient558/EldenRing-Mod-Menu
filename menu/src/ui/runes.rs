//! Вкладка «Руны»: изменение количества рун и выдача рунных предметов.

use eframe::egui::{self, RichText, Vec2};

use super::widgets::{card, fmt_num, ghost_button, gold_button, section_label};
use super::{Shared, ToastKind};
use crate::data::{rune_value, Category, ITEMS};
use crate::game;
use crate::theme::*;

pub const MAX_RUNES: u32 = 999_999_999;

pub struct RunesTab {
    value: u32,
    item_qty: u32,
}

impl Default for RunesTab {
    fn default() -> Self {
        Self { value: 1_000_000, item_qty: 10 }
    }
}

impl RunesTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            card(ui, lang.t("Руны персонажа", "Character runes"), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(lang.t("Сейчас:", "Current:")).color(MUTED));
                    let text = s.runes.map(|r| fmt_num(r as u64)).unwrap_or_else(|| "—".into());
                    ui.label(RichText::new(text).font(heading_font(30.0)).color(GOLD_LIGHT));
                });
                ui.add_space(8.0);

                section_label(ui, lang.t("Добавить", "Add"));
                ui.horizontal_wrapped(|ui| {
                    for (n, label) in [
                        (10_000u32, "+10 000"),
                        (100_000, "+100 000"),
                        (1_000_000, "+1 000 000"),
                        (10_000_000, "+10 000 000"),
                    ] {
                        if ghost_button(ui, label).clicked() {
                            self.add(s, n);
                        }
                    }
                });
                ui.add_space(8.0);

                section_label(ui, lang.t("Установить точное значение", "Set exact amount"));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut self.value)
                            .range(0..=MAX_RUNES)
                            .speed(1000.0)
                            .custom_formatter(|v, _| fmt_num(v as u64)),
                    );
                    if gold_button(ui, lang.t("Установить", "Set"), 120.0).clicked() {
                        self.set(s, self.value);
                    }
                    if ghost_button(ui, lang.t("Максимум", "Maximum")).clicked() {
                        self.set(s, MAX_RUNES);
                    }
                    if ghost_button(ui, lang.t("Обнулить", "Zero")).clicked() {
                        self.set(s, 0);
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(lang.t(
                        "Руны появляются сразу. Максимум, который хранит игра, — 999 999 999.",
                        "Runes update instantly. The game caps them at 999,999,999.",
                    ))
                    .size(12.0)
                    .color(DIM),
                );
            });

            ui.add_space(12.0);

            card(ui, lang.t("Предметы-руны", "Rune items"), |ui| {
                ui.label(
                    RichText::new(lang.t(
                        "Выдаются в инвентарь; руны начисляются, когда вы используете предмет.",
                        "Go to your inventory; you get the runes when you use the item.",
                    ))
                    .size(12.5)
                    .color(MUTED),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(lang.t("Количество каждого:", "Quantity each:")).color(MUTED));
                    ui.add(egui::DragValue::new(&mut self.item_qty).range(1..=99));
                });
                ui.add_space(6.0);

                let runes: Vec<_> = ITEMS.iter().filter(|it| it.cat == Category::Rune).collect();
                egui::Grid::new("rune_items")
                    .num_columns(3)
                    .spacing(Vec2::new(16.0, 6.0))
                    .striped(false)
                    .show(ui, |ui| {
                        for it in runes {
                            ui.label(RichText::new(it.name(lang)).color(TEXT));
                            match rune_value(it.id & 0x0FFF_FFFF) {
                                Some(v) => ui.label(RichText::new(fmt_num(v as u64)).color(GOLD_LIGHT)),
                                None => ui.label(RichText::new("—").color(DIM)),
                            };
                            if ghost_button(ui, lang.t("Выдать", "Give")).clicked() {
                                match game::give_item(it.id, self.item_qty) {
                                    Ok(()) => s.toast(ToastKind::Ok, format!("{} ×{}", it.name(lang), self.item_qty)),
                                    Err(_) => s.not_in_game(),
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
        });
    }

    fn add(&self, s: &mut Shared, n: u32) {
        let Some(cur) = s.runes else { return s.not_in_game() };
        self.set(s, cur.saturating_add(n).min(MAX_RUNES));
    }

    fn set(&self, s: &mut Shared, value: u32) {
        let lang = s.lang();
        if game::set_runes(value) {
            s.toast(ToastKind::Ok, format!("{} {}", lang.t("Руны:", "Runes:"), fmt_num(value as u64)));
        } else {
            s.not_in_game();
        }
    }
}

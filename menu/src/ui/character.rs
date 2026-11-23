//! Вкладка «Персонаж»: характеристики, сброс к классу, внешность и перерождение.

use eframe::egui::{self, RichText, Vec2};

use super::widgets::{card, fmt_num, ghost_button, gold_button, section_label};
use super::{Shared, ToastKind};
use crate::game::{self, Attributes};
use crate::i18n::{attribute_names, Lang};
use crate::icons;
use crate::theme::*;

/// Стартовые классы: название и атрибуты в порядке игры.
const CLASSES: [(&str, &str, [i32; 8]); 10] = [
    ("Бродяга", "Vagabond", [15, 10, 11, 14, 13, 9, 9, 7]),
    ("Воин", "Warrior", [11, 12, 11, 10, 16, 10, 8, 9]),
    ("Герой", "Hero", [14, 9, 12, 16, 9, 7, 8, 11]),
    ("Бандит", "Bandit", [10, 11, 10, 9, 13, 9, 8, 14]),
    ("Звездочёт", "Astrologer", [9, 15, 9, 8, 12, 16, 7, 9]),
    ("Пророк", "Prophet", [10, 14, 8, 11, 10, 7, 16, 10]),
    ("Самурай", "Samurai", [12, 11, 13, 12, 15, 9, 8, 8]),
    ("Узник", "Prisoner", [11, 12, 11, 11, 14, 14, 6, 9]),
    ("Исповедник", "Confessor", [10, 13, 10, 12, 12, 9, 14, 9]),
    ("Несчастный", "Wretch", [10, 10, 10, 10, 10, 10, 10, 10]),
];

const LARVAL_TEAR: u32 = 0x4000_1FF9;
/// Благодать «Стол утраченной благодати» (Крепость Круглого стола) — рядом зеркало.
const GRACE_ROUNDTABLE: u32 = 11102950;
/// «Великая библиотека Райи Лукарии» — Ренналла, перерождение.
const GRACE_RENNALA: u32 = 14002950;

pub struct CharacterTab {
    edit: [i32; 8],
    /// Значения, которые были в игре при последнем чтении (чтобы не затирать ввод).
    synced: Option<[i32; 8]>,
    class: usize,
    refund: bool,
}

impl Default for CharacterTab {
    fn default() -> Self {
        Self { edit: [10; 8], synced: None, class: 9, refund: true }
    }
}

impl CharacterTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        let current = game::attributes();
        // Подтягиваем значения из игры, если пользователь их не правил.
        if let Some(cur) = current {
            if self.synced != Some(cur.values) {
                if self.synced.is_none() || self.synced == Some(self.edit) {
                    self.edit = cur.values;
                }
                self.synced = Some(cur.values);
            }
        }

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.columns(2, |cols| {
                self.stats_card(&mut cols[0], s, current, lang);
                self.reset_card(&mut cols[1], s, current, lang);
                cols[1].add_space(12.0);
                looks_card(&mut cols[1], s, lang);
            });
        });
    }

    fn stats_card(&mut self, ui: &mut egui::Ui, s: &mut Shared, current: Option<Attributes>, lang: Lang) {
        card(ui, lang.t("Характеристики", "Attributes"), |ui| {
            let names = attribute_names(lang);
            egui::Grid::new("attrs").num_columns(3).spacing(Vec2::new(12.0, 8.0)).show(ui, |ui| {
                for i in 0..8 {
                    ui.label(RichText::new(names[i]).color(TEXT));
                    ui.add(egui::DragValue::new(&mut self.edit[i]).range(1..=99).speed(0.15));
                    let cur = current.map(|c| c.values[i]);
                    match cur {
                        Some(c) if c != self.edit[i] => {
                            ui.label(RichText::new(format!("{c} → {}", self.edit[i])).size(12.0).color(GOLD));
                        },
                        _ => {
                            ui.label("");
                        },
                    }
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
            let new_level = Attributes::level_for(&self.edit);
            ui.horizontal(|ui| {
                ui.label(RichText::new(lang.t("Уровень:", "Level:")).color(MUTED));
                let cur_level = current.map(|c| c.level);
                let text = match cur_level {
                    Some(l) if l != new_level => format!("{l} → {new_level}"),
                    _ => new_level.to_string(),
                };
                ui.label(RichText::new(text).font(heading_font(22.0)).color(GOLD_LIGHT));
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if gold_button(ui, lang.t("Применить", "Apply"), 140.0).clicked() {
                    if game::set_attributes(self.edit) {
                        s.toast(ToastKind::Ok, lang.t("Характеристики изменены", "Attributes updated"));
                    } else {
                        s.not_in_game();
                    }
                }
                if ghost_button(ui, lang.t("Отменить правки", "Revert")).clicked() {
                    if let Some(c) = current {
                        self.edit = c.values;
                    }
                }
                if ghost_button(ui, lang.t("Всё на 99", "All 99")).clicked() {
                    self.edit = [99; 8];
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(lang.t(
                    "Максимальные ОЗ, ОК и выносливость пересчитаются после отдыха у благодати.",
                    "Max HP, FP and stamina refresh after resting at a grace.",
                ))
                .size(12.0)
                .color(DIM),
            );
        });
    }

    fn reset_card(&mut self, ui: &mut egui::Ui, s: &mut Shared, current: Option<Attributes>, lang: Lang) {
        card(ui, lang.t("Сброс характеристик", "Reset attributes"), |ui| {
            section_label(ui, lang.t("Вернуть к стартовому классу", "Back to a starting class"));
            let name = |c: &(&str, &str, [i32; 8])| lang.t(c.0, c.1).to_string();
            egui::ComboBox::from_id_salt("class")
                .selected_text(name(&CLASSES[self.class]))
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for (i, c) in CLASSES.iter().enumerate() {
                        let lvl = Attributes::level_for(&c.2);
                        ui.selectable_value(&mut self.class, i, format!("{} · {}", name(c), lvl));
                    }
                });
            ui.add_space(6.0);
            let target = CLASSES[self.class].2;
            let target_level = Attributes::level_for(&target);
            let refund = current.map(|c| game::levels_cost(target_level, c.level)).unwrap_or(0);
            ui.checkbox(
                &mut self.refund,
                format!("{} ({})", lang.t("Вернуть потраченные руны", "Refund spent runes"), fmt_num(refund)),
            );
            ui.add_space(6.0);
            let w = ui.available_width();
            if gold_button(ui, lang.t("Сбросить", "Reset"), w).clicked() {
                if !game::set_attributes(target) {
                    s.not_in_game();
                    return;
                }
                if self.refund && refund > 0 {
                    let cur = game::runes().unwrap_or(0) as u64;
                    game::set_runes((cur + refund).min(super::runes::MAX_RUNES as u64) as u32);
                }
                self.edit = target;
                s.toast(
                    ToastKind::Ok,
                    format!("{} {}", lang.t("Сброшено до уровня", "Reset to level"), target_level),
                );
            }
        });
    }
}

fn looks_card(ui: &mut egui::Ui, s: &mut Shared, lang: Lang) {
    card(ui, lang.t("Внешность и перерождение", "Appearance and rebirth"), |ui| {
        ui.label(
            RichText::new(lang.t(
                "Внешность меняется у зеркала в Крепости Круглого стола (рядом со Столом утраченной благодати). \
                 Перераспределить очки по-игровому можно у Ренналлы за Слезу личинки.",
                "Change your looks at the mirror in Roundtable Hold (next to the Table of Lost Grace). \
                 Rennala respecs you in-game for a Larval Tear.",
            ))
            .size(12.5)
            .color(MUTED),
        );
        ui.add_space(8.0);
        let pin = icons::MAP_PIN;
        if ghost_button(ui, &format!("{pin}  {}", lang.t("Телепорт к зеркалу", "Teleport to the mirror"))).clicked() {
            warp(s, GRACE_ROUNDTABLE);
        }
        if ghost_button(ui, &format!("{pin}  {}", lang.t("Телепорт к Ренналле", "Teleport to Rennala"))).clicked() {
            warp(s, GRACE_RENNALA);
        }
        if ghost_button(ui, lang.t("Выдать 10 Слёз личинки", "Give 10 Larval Tears")).clicked() {
            match game::give_item(LARVAL_TEAR, 10) {
                Ok(()) => s.toast(ToastKind::Ok, lang.t("Выдано: Слеза личинки ×10", "Given: Larval Tear ×10")),
                Err(_) => s.not_in_game(),
            }
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(lang.t(
                "Ренналла перераспределяет очки только после победы над ней.",
                "Rennala offers rebirth only after you defeat her.",
            ))
            .size(12.0)
            .color(DIM),
        );
    });
}

fn warp(s: &mut Shared, grace: u32) {
    if game::warp_to_grace(grace) {
        let lang = s.lang();
        s.toast(ToastKind::Ok, lang.t("Телепорт…", "Teleporting…"));
    } else {
        s.not_in_game();
    }
}

//! Вкладка «Функции»: полёт, скорость, игровые флаги, быстрые действия.

use eframe::egui::{self, RichText};

use super::widgets::{card, ghost_button, toggle_row};
use super::{Shared, ToastKind};
use crate::flight::key_name;
use crate::game::{self, Flag};
use crate::theme::*;

pub struct FunctionsTab {
    speed: f32,
}

impl Default for FunctionsTab {
    fn default() -> Self {
        Self { speed: 1.0 }
    }
}

impl FunctionsTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.columns(2, |cols| {
                // Полёт
                card(&mut cols[0], lang.t("Полёт", "Flight"), |ui| {
                    let mut on = s.flight.is_enabled();
                    let keys = *s.flight.keys.read();
                    let hint = format!(
                        "{} {} · {} {} · {} {}",
                        key_name(keys.up),
                        lang.t("вверх", "up"),
                        key_name(keys.down),
                        lang.t("вниз", "down"),
                        key_name(keys.toggle),
                        lang.t("вкл/выкл", "toggle"),
                    );
                    if toggle_row(ui, &mut on, lang.t("Режим полёта", "Flight mode"), &hint, true).changed() {
                        if !s.in_game {
                            s.not_in_game();
                        } else {
                            s.flight.set_enabled(on);
                        }
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new(lang.t("Скорость подъёма", "Vertical speed")).color(MUTED));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().slider_width = ui.available_width() - 90.0;
                        let mut v = s.flight.speed();
                        if ui.add(egui::Slider::new(&mut v, 1.0..=60.0).suffix(lang.t(" м/с", " m/s"))).changed() {
                            s.flight.set_speed(v);
                            s.settings.fly_speed = v;
                            s.save_settings();
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(lang.t(
                            "Гравитация и столкновения отключены: двигайтесь как обычно, \
                             высоту меняйте клавишами. Клавиши работают, когда активно окно игры.",
                            "Gravity and collision are off: move as usual and change height with the keys. \
                             Keys work while the game window is focused.",
                        ))
                        .size(12.0)
                        .color(DIM),
                    );
                });
                cols[0].add_space(12.0);

                // Скорость персонажа
                card(&mut cols[0], lang.t("Скорость персонажа", "Character speed"), |ui| {
                    if let Some(cur) = game::player_speed() {
                        let dragging = ui.ctx().input(|i| i.pointer.any_down());
                        if (cur - self.speed).abs() > 0.01 && !dragging {
                            self.speed = cur;
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().slider_width = ui.available_width() - 170.0;
                        if ui.add(egui::Slider::new(&mut self.speed, 0.1..=5.0).suffix("×").step_by(0.05)).changed() {
                            game::set_player_speed(self.speed);
                        }
                        if ghost_button(ui, lang.t("Сброс", "Reset")).clicked() {
                            self.speed = 1.0;
                            game::set_player_speed(1.0);
                        }
                    });
                    ui.label(
                        RichText::new(lang.t(
                            "Ускоряет все анимации персонажа: бег, атаки, перекаты.",
                            "Speeds up every player animation: running, attacks, rolls.",
                        ))
                        .size(12.0)
                        .color(DIM),
                    );
                });
                cols[0].add_space(12.0);

                card(&mut cols[0], lang.t("Быстрые действия", "Quick actions"), |ui| {
                    let label = format!("{}  {}", crate::icons::SIGN_OUT, lang.t("Выйти в главное меню", "Quit to main menu"));
                    if ghost_button(ui, &label).clicked() {
                        if s.in_game {
                            game::quitout();
                        } else {
                            s.not_in_game();
                        }
                    }
                });

                // Флаги
                card(&mut cols[1], lang.t("Персонаж и мир", "Character and world"), |ui| {
                    for f in Flag::ALL {
                        let current = f.get();
                        let mut on = current.unwrap_or(false);
                        let resp = toggle_row(ui, &mut on, lang.flag_name(f), lang.flag_hint(f), current.is_some());
                        if resp.changed() {
                            f.set(on);
                            let sticky = &mut s.settings.sticky_flags;
                            sticky.retain(|&x| x != f);
                            if on {
                                sticky.push(f);
                            }
                            s.save_settings();
                            let msg = format!(
                                "{}: {}",
                                lang.flag_name(f),
                                if on { lang.t("вкл", "on") } else { lang.t("выкл", "off") }
                            );
                            s.toast(ToastKind::Ok, msg);
                        }
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(lang.t(
                            "Включённые флаги запоминаются и восстанавливаются при следующей загрузке персонажа.",
                            "Enabled flags are remembered and restored the next time a character loads.",
                        ))
                        .size(12.0)
                        .color(DIM),
                    );
                });
            });
        });
    }
}

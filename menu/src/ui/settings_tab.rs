//! Вкладка «Настройки»: язык, клавиши полёта, запуск игры.

use eframe::egui::{self, RichText};

use super::widgets::{card, chip, ghost_button, gold_button, kv, toggle_row};
use super::{Shared, ToastKind};
use crate::flight::{key_name, poll_any_key};
use crate::i18n::Lang;
use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Binding {
    Up,
    Down,
    Toggle,
}

#[derive(Default)]
pub struct SettingsTab {
    /// Ждём нажатия клавиши для назначения.
    binding: Option<Binding>,
    /// Клавиши, зажатые в момент начала назначения (их пропускаем).
    held_at_start: Option<u16>,
    /// Папка последнего бэкапа за эту сессию.
    last_backup: Option<std::path::PathBuf>,
}

impl SettingsTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        self.poll_binding(s);

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.columns(2, |cols| {
                card(&mut cols[0], lang.t("Язык", "Language"), |ui| {
                    ui.horizontal(|ui| {
                        for (l, name) in [(Lang::Ru, "Русский"), (Lang::En, "English")] {
                            if chip(ui, s.settings.lang == l, name).clicked() {
                                s.settings.lang = l;
                                s.save_settings();
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(lang.t(
                            "Меняет и интерфейс, и названия предметов.",
                            "Switches both the interface and item names.",
                        ))
                        .size(12.0)
                        .color(DIM),
                    );
                });
                cols[0].add_space(12.0);

                backup_card(&mut cols[0], s, &mut self.last_backup);
                cols[0].add_space(12.0);

                card(&mut cols[0], lang.t("Клавиши полёта", "Flight keys"), |ui| {
                    let keys = *s.flight.keys.read();
                    for (b, ru, en, vk) in [
                        (Binding::Toggle, "Вкл/выкл полёт", "Toggle flight", keys.toggle),
                        (Binding::Up, "Вверх", "Up", keys.up),
                        (Binding::Down, "Вниз", "Down", keys.down),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(lang.t(ru, en)).color(TEXT));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let waiting = self.binding == Some(b);
                                let text = if waiting {
                                    lang.t("Нажмите клавишу…", "Press a key…").to_string()
                                } else {
                                    key_name(vk)
                                };
                                if chip(ui, waiting, &text).clicked() {
                                    self.binding = Some(b);
                                    self.held_at_start = poll_any_key();
                                }
                            });
                        });
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(lang.t("Нажмите на клавишу, чтобы переназначить. Esc — отмена.", "Click a key to rebind it. Esc cancels."))
                            .size(12.0)
                            .color(DIM),
                    );
                });

                card(&mut cols[1], lang.t("Запуск игры", "Game startup"), |ui| {
                    let mut skip = s.settings.skip_intro;
                    if toggle_row(
                        ui,
                        &mut skip,
                        lang.t("Пропускать заставки", "Skip intro logos"),
                        lang.t("Применится при следующем запуске", "Applies on next launch"),
                        true,
                    )
                    .changed()
                    {
                        s.settings.skip_intro = skip;
                        s.save_settings();
                    }
                    let mut top = s.settings.always_on_top;
                    if toggle_row(ui, &mut top, lang.t("Окно поверх игры", "Window always on top"), "", true).changed() {
                        s.settings.always_on_top = top;
                        s.save_settings();
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::WindowLevel(if top {
                            egui::WindowLevel::AlwaysOnTop
                        } else {
                            egui::WindowLevel::Normal
                        }));
                    }
                });
                cols[1].add_space(12.0);

                card(&mut cols[1], lang.t("О меню", "About"), |ui| {
                    kv(ui, lang.t("Версия игры", "Game version"), "1.17 (exe 2.7.x)");
                    kv(ui, lang.t("Предметов в базе", "Items in database"), crate::data::ITEMS.len().to_string());
                    kv(ui, lang.t("Мест благодати", "Sites of Grace"), crate::data::GRACES.len().to_string());
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(lang.t(
                            "Только для одиночной игры. Запускайте eldenring.exe без EasyAntiCheat и не заходите в сеть с меню.",
                            "Single-player only. Launch eldenring.exe without EasyAntiCheat and stay offline while using the menu.",
                        ))
                        .size(12.0)
                        .color(DIM),
                    );
                    ui.add_space(6.0);
                    let label =
                        format!("{}  {}", crate::icons::FOLDER_OPEN, lang.t("Открыть папку настроек", "Open settings folder"));
                    if ghost_button(ui, &label).clicked() {
                        let _ = std::process::Command::new("explorer").arg(&s.dir).spawn();
                    }
                });
            });
        });
    }

}

/// Карточка «Резервная копия сохранений»: копия %APPDATA%\EldenRing на рабочий стол.
fn backup_card(ui: &mut egui::Ui, s: &mut Shared, last: &mut Option<std::path::PathBuf>) {
    let lang = s.lang();
    card(ui, lang.t("Резервная копия сохранений", "Save backup"), |ui| {
        ui.label(
            RichText::new(lang.t(
                "Копирует сейвы в новую папку на рабочем столе. Надёжнее делать в главном меню игры или у благодати.",
                "Copies your saves into a new folder on the Desktop. Safest from the title screen or at a grace.",
            ))
            .size(12.0)
            .color(DIM),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if gold_button(ui, lang.t("Создать бэкап", "Back up now"), 160.0).clicked() {
                match er_backup::create() {
                    Ok(b) => {
                        let name = b.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        log::info!("save backup: {} ({} files, {} bytes)", b.dir.display(), b.files, b.bytes);
                        s.toast(ToastKind::Ok, format!("{} {name}", lang.t("Бэкап на рабочем столе:", "Backup on Desktop:")));
                        *last = Some(b.dir);
                    },
                    Err(e) => {
                        log::error!("save backup failed: {e}");
                        s.toast(ToastKind::Error, format!("{} {e}", lang.t("Бэкап не удался:", "Backup failed:")));
                    },
                }
            }
            if let Some(dir) = last.as_ref() {
                let label = format!("{}  {}", crate::icons::FOLDER_OPEN, lang.t("Открыть", "Open"));
                if ghost_button(ui, &label).clicked() {
                    let _ = std::process::Command::new("explorer").arg(dir).spawn();
                }
            }
        });
        if let Some(dir) = last.as_ref() {
            ui.label(RichText::new(dir.display().to_string()).size(11.5).color(MUTED));
        }
    });
}

impl SettingsTab {
    fn poll_binding(&mut self, s: &mut Shared) {
        let Some(b) = self.binding else { return };
        let pressed = poll_any_key();
        if pressed == self.held_at_start {
            return;
        }
        self.held_at_start = None;
        let Some(vk) = pressed else { return };
        self.binding = None;
        if vk == 0x1B {
            return; // Esc
        }
        let mut keys = s.flight.keys.write();
        match b {
            Binding::Up => {
                keys.up = vk;
                s.settings.fly_up_key = vk;
            },
            Binding::Down => {
                keys.down = vk;
                s.settings.fly_down_key = vk;
            },
            Binding::Toggle => {
                keys.toggle = vk;
                s.settings.fly_toggle_key = vk;
            },
        }
        drop(keys);
        s.save_settings();
    }
}

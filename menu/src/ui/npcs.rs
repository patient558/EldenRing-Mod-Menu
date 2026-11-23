//! Вкладка «NPC»: состояние персонажей и воскрешение убитых.

use eframe::egui::{self, Align, CornerRadius, Frame, Layout, Margin, RichText, Stroke};

use super::widgets::{badge, card, chip, ghost_button, gold_button};
use super::{Shared, ToastKind};
use crate::data::NPCS;
use crate::i18n::Lang;
use crate::icons;
use crate::npc::{self, NpcState, ReviveError};
use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Dead,
    Hostile,
    Dlc,
}

pub struct NpcsTab {
    search: String,
    filter: Filter,
}

impl Default for NpcsTab {
    fn default() -> Self {
        Self { search: String::new(), filter: Filter::All }
    }
}

fn state_label(lang: Lang, s: NpcState) -> (&'static str, egui::Color32) {
    match s {
        NpcState::Alive => (lang.t("Жив", "Alive"), GOOD),
        NpcState::Hostile => (lang.t("Враждебен", "Hostile"), GOLD),
        NpcState::Dead => (lang.t("Мёртв", "Dead"), BAD),
        NpcState::Vanished => (lang.t("Исчез", "Vanished"), BAD),
        NpcState::Unknown => (lang.t("Неизвестно", "Unknown"), DIM),
    }
}

impl NpcsTab {
    pub fn ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        card(ui, lang.t("Воскрешение NPC", "Revive NPCs"), |ui| {
            ui.label(
                RichText::new(lang.t(
                    "Возвращает убитых персонажей. После воскрешения перезагрузите локацию \
                     (телепорт к благодати или выход в меню), чтобы NPC появился на своём месте.",
                    "Brings killed characters back. After reviving, reload the area \
                     (warp to a grace or quit to menu) so the NPC shows up again.",
                ))
                .size(12.5)
                .color(MUTED),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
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
                                    .hint_text(lang.t("Имя или место…", "Name or place…"))
                                    .frame(Frame::NONE)
                                    .desired_width(220.0),
                            );
                        });
                    });
                for (f, ru, en) in [
                    (Filter::All, "Все", "All"),
                    (Filter::Dead, "Мёртвые", "Dead"),
                    (Filter::Hostile, "Враждебные", "Hostile"),
                    (Filter::Dlc, "DLC", "DLC"),
                ] {
                    if chip(ui, self.filter == f, lang.t(ru, en)).clicked() {
                        self.filter = f;
                    }
                }
            });
        });
        ui.add_space(10.0);

        let needle = self.search.trim().to_lowercase();
        let rows: Vec<_> = NPCS
            .iter()
            .map(|n| (n, npc::state(n)))
            .filter(|(n, st)| match self.filter {
                Filter::All => true,
                Filter::Dead => matches!(st, NpcState::Dead | NpcState::Vanished),
                Filter::Hostile => *st == NpcState::Hostile,
                Filter::Dlc => n.dlc,
            })
            .filter(|(n, _)| {
                needle.is_empty()
                    || [&n.ru, &n.en, &n.loc_ru, &n.loc_en].iter().any(|t| t.to_lowercase().contains(&needle))
            })
            .collect();

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if rows.is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(lang.t("Никого не найдено", "Nobody found")).color(DIM));
                });
            }
            for (n, st) in rows {
                Frame::new()
                    .fill(BG)
                    .stroke(Stroke::new(1.0, BORDER_DIM))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let icon = if matches!(st, NpcState::Dead | NpcState::Vanished) {
                                icons::SKULL
                            } else {
                                icons::USER
                            };
                            let (label, color) = state_label(lang, st);
                            ui.label(RichText::new(icon).size(18.0).color(color));
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(n.name(lang)).color(TEXT).size(14.5));
                                    if n.dlc {
                                        badge(ui, "DLC", GOLD_DARK);
                                    }
                                });
                                ui.label(RichText::new(n.location(lang)).size(11.5).color(DIM));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let dead = matches!(st, NpcState::Dead | NpcState::Vanished);
                                let revive_label = lang.t("Воскресить", "Revive");
                                let clicked = if dead {
                                    gold_button(ui, revive_label, 120.0).clicked()
                                } else {
                                    ghost_button(ui, revive_label).clicked()
                                };
                                if clicked {
                                    match npc::revive(n) {
                                        Ok(()) => s.toast(
                                            ToastKind::Ok,
                                            format!(
                                                "{} {}",
                                                n.name(lang),
                                                lang.t("воскрешён — перезагрузите локацию", "revived — reload the area")
                                            ),
                                        ),
                                        Err(e) => s.toast(ToastKind::Error, revive_error(lang, e, n.name(lang))),
                                    }
                                }
                                if st == NpcState::Hostile
                                    && ghost_button(ui, lang.t("Успокоить", "Pacify")).clicked()
                                {
                                    match npc::calm(n) {
                                        Ok(()) => s.toast(
                                            ToastKind::Ok,
                                            format!("{} {}", n.name(lang), lang.t("больше не враждебен", "is no longer hostile")),
                                        ),
                                        Err(e) => s.toast(ToastKind::Error, revive_error(lang, e, n.name(lang))),
                                    }
                                }
                                ui.add_space(8.0);
                                badge(ui, label, color);
                            });
                        });
                    });
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(icons::WARNING).color(DIM));
                ui.label(
                    RichText::new(lang.t(
                        "Воскрешение меняет флаги сохранения. Сделайте копию сейва перед экспериментами с сюжетными NPC.",
                        "Reviving edits save flags. Back up your save before experimenting with quest NPCs.",
                    ))
                    .size(11.5)
                    .color(DIM),
                );
            });
        });
    }
}

fn revive_error(lang: Lang, e: ReviveError, name: &str) -> String {
    match e {
        ReviveError::NotInGame => lang.t("Сначала загрузите персонажа", "Load a character first").into(),
        ReviveError::FlagsUnavailable => lang
            .t("Флаги событий недоступны — подождите окончания загрузки", "Event flags aren't available yet — wait for loading to finish")
            .into(),
        ReviveError::AlreadyAlive => format!("{name}: {}", lang.t("уже жив, воскрешать некого", "already alive, nothing to revive")),
        ReviveError::WriteFailed => lang.t("Не удалось записать флаги", "Couldn't write the flags").into(),
    }
}

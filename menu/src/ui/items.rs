//! Вкладка «Предметы»: поиск, фильтры, список и карточка выдачи.

use eframe::egui::{
    self, Align, Align2, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke,
    Vec2,
};

use super::widgets::{self, badge, chip, gold_button, kv, section_label};
use super::{Shared, ToastKind};
use crate::data::{rune_value, Category, Item, ITEMS};
use crate::game;
use crate::i18n::{self, Lang};
use crate::icons;
use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DlcFilter {
    All,
    Base,
    Dlc,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CatFilter {
    All,
    Favorites,
    Cat(Category),
}

pub struct ItemsTab {
    search: String,
    cat: CatFilter,
    sub: Option<u16>,
    dlc: DlcFilter,
    /// Индексы в ITEMS, прошедшие фильтр.
    filtered: Vec<usize>,
    dirty: bool,
    selected: Option<usize>,
    qty: u32,
    upgrade: u32,
    affinity: u32,
    /// Язык, для которого собран `filtered` (сортировка по имени зависит от языка).
    sorted_for: Option<Lang>,
}

impl Default for ItemsTab {
    fn default() -> Self {
        Self {
            search: String::new(),
            cat: CatFilter::Cat(Category::Weapon),
            sub: None,
            dlc: DlcFilter::All,
            filtered: Vec::new(),
            dirty: true,
            selected: None,
            qty: 1,
            upgrade: 0,
            affinity: 0,
            sorted_for: None,
        }
    }
}

impl ItemsTab {
    fn refilter(&mut self, lang: Lang, favorites: &[u32]) {
        let needle = self.search.trim().to_lowercase();
        let words: Vec<&str> = needle.split_whitespace().collect();
        self.filtered = ITEMS
            .iter()
            .enumerate()
            .filter(|(_, it)| match self.cat {
                CatFilter::All => true,
                CatFilter::Favorites => favorites.contains(&it.id),
                CatFilter::Cat(c) => it.cat == c,
            })
            .filter(|(_, it)| self.sub.is_none_or(|s| it.sub == s))
            .filter(|(_, it)| match self.dlc {
                DlcFilter::All => true,
                DlcFilter::Base => !it.dlc,
                DlcFilter::Dlc => it.dlc,
            })
            .filter(|(_, it)| words.iter().all(|w| it.search.contains(w)))
            .map(|(i, _)| i)
            .collect();
        // Внутри подкатегории — по алфавиту; подкатегории — по коду игры.
        self.filtered.sort_by(|&a, &b| {
            let (a, b) = (&ITEMS[a], &ITEMS[b]);
            (a.cat as u8, a.sub, a.name(lang)).cmp(&(b.cat as u8, b.sub, b.name(lang)))
        });
        self.dirty = false;
        self.sorted_for = Some(lang);
    }

    fn select(&mut self, idx: usize) {
        if self.selected == Some(idx) {
            return;
        }
        let it = &ITEMS[idx];
        self.selected = Some(idx);
        self.qty = it.default_qty();
        self.upgrade = it.max_up;
        self.affinity = 0;
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        if self.dirty || self.sorted_for != Some(lang) {
            self.refilter(lang, &s.settings.favorites);
        }

        let detail_w = 290.0;
        ui.horizontal_top(|ui| {
            let list_w = ui.available_width() - detail_w - 16.0;
            ui.allocate_ui_with_layout(
                Vec2::new(list_w, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| self.list_ui(ui, s),
            );
            ui.add_space(4.0);
            ui.allocate_ui_with_layout(
                Vec2::new(detail_w, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| self.detail_ui(ui, s),
            );
        });
    }

    fn list_ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        ui.set_width(ui.available_width());

        // Поиск
        Frame::new()
            .fill(BG)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(10, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(icons::MAGNIFYING_GLASS).color(DIM));
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text(lang.t("Поиск на русском или английском…", "Search in English or Russian…"))
                            .frame(Frame::NONE)
                            .desired_width(ui.available_width() - 90.0),
                    );
                    if resp.changed() {
                        self.dirty = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !self.search.is_empty() && ui.small_button(icons::X).clicked() {
                            self.search.clear();
                            self.dirty = true;
                        }
                        ui.label(RichText::new(self.filtered.len().to_string()).size(12.0).color(DIM));
                    });
                });
            });
        ui.add_space(8.0);

        // Категории
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            let set = |this: &mut Self, f: CatFilter| {
                if this.cat != f {
                    this.cat = f;
                    this.sub = None;
                    this.dirty = true;
                }
            };
            if chip(ui, self.cat == CatFilter::All, lang.t("Все", "All")).clicked() {
                set(self, CatFilter::All);
            }
            for c in Category::ALL {
                if chip(ui, self.cat == CatFilter::Cat(c), c.name(lang)).clicked() {
                    set(self, CatFilter::Cat(c));
                }
            }
            let fav_label = format!("{} {}", icons::STAR, lang.t("Избранное", "Favorites"));
            if chip(ui, self.cat == CatFilter::Favorites, &fav_label).clicked() {
                set(self, CatFilter::Favorites);
            }
        });
        ui.add_space(6.0);

        // Подкатегория и DLC
        ui.horizontal(|ui| {
            if let CatFilter::Cat(c) = self.cat {
                if c.has_subtypes() {
                    let mut subs: Vec<u16> =
                        ITEMS.iter().filter(|it| it.cat == c).map(|it| it.sub).collect();
                    subs.sort_unstable();
                    subs.dedup();
                    let current = self
                        .sub
                        .map(|v| c.sub_name(lang, v))
                        .unwrap_or(lang.t("Все типы", "All types"));
                    egui::ComboBox::from_id_salt("subtype")
                        .selected_text(current)
                        .width(220.0)
                        .height(420.0)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(self.sub.is_none(), lang.t("Все типы", "All types")).clicked() {
                                self.sub = None;
                                self.dirty = true;
                            }
                            for v in subs {
                                if ui.selectable_label(self.sub == Some(v), c.sub_name(lang, v)).clicked() {
                                    self.sub = Some(v);
                                    self.dirty = true;
                                }
                            }
                        });
                    ui.add_space(8.0);
                }
            }
            for (f, ru, en) in [
                (DlcFilter::All, "Вся игра", "Everything"),
                (DlcFilter::Base, "Без DLC", "Base game"),
                (DlcFilter::Dlc, "Только DLC", "DLC only"),
            ] {
                if chip(ui, self.dlc == f, lang.t(ru, en)).clicked() {
                    self.dlc = f;
                    self.dirty = true;
                }
            }
        });
        ui.add_space(8.0);

        // Список
        Frame::new()
            .fill(BG)
            .stroke(Stroke::new(1.0, BORDER_DIM))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(4))
            .show(ui, |ui| {
                ui.set_min_height(ui.available_height());
                if self.filtered.is_empty() {
                    ui.add_space(40.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(lang.t("Ничего не найдено", "Nothing found")).color(DIM));
                    });
                    return;
                }
                let row_h = 30.0;
                let show_sub = !matches!(self.cat, CatFilter::Cat(c) if !c.has_subtypes());
                ScrollArea::vertical().auto_shrink([false, false]).show_rows(
                    ui,
                    row_h,
                    self.filtered.len(),
                    |ui, range| {
                        let mut clicked = None;
                        for &idx in &self.filtered[range] {
                            let it = &ITEMS[idx];
                            let selected = self.selected == Some(idx);
                            let fav = s.settings.favorites.contains(&it.id);
                            if item_row(ui, it, lang, selected, fav, show_sub, row_h).clicked() {
                                clicked = Some(idx);
                            }
                        }
                        if let Some(idx) = clicked {
                            self.select(idx);
                        }
                    },
                );
            });
    }

    fn detail_ui(&mut self, ui: &mut egui::Ui, s: &mut Shared) {
        let lang = s.lang();
        Frame::new()
            .fill(BG)
            .stroke(Stroke::new(1.0, BORDER_DIM))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(ui.available_height());
                let Some(idx) = self.selected else {
                    ui.add_space(60.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(icons::SWORD).size(38.0).color(BORDER));
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(lang.t("Выберите предмет\nв списке слева", "Pick an item\nfrom the list"))
                                .color(DIM),
                        );
                    });
                    return;
                };
                let it = &ITEMS[idx];

                ui.label(
                    RichText::new(it.name(lang))
                        .font(heading_font(23.0))
                        .color(GOLD_LIGHT),
                );
                let other = match lang {
                    Lang::Ru => &it.en,
                    Lang::En => &it.ru,
                };
                ui.label(RichText::new(other).size(12.0).color(DIM));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let sub = it.cat.sub_name(lang, it.sub);
                    let cat_text = if sub.is_empty() || !it.cat.has_subtypes() {
                        it.cat.name(lang).to_string()
                    } else {
                        format!("{} · {}", it.cat.name(lang), sub)
                    };
                    ui.label(RichText::new(cat_text).size(12.5).color(MUTED));
                    if it.dlc {
                        badge(ui, "DLC", GOLD);
                    }
                });
                widgets::ornament(ui);
                ui.add_space(4.0);

                // Пропитка
                if it.cat == Category::Weapon && it.aff.len() > 1 {
                    section_label(ui, lang.t("Пропитка", "Affinity"));
                    egui::ComboBox::from_id_salt("affinity")
                        .selected_text(i18n::affinity(lang, self.affinity))
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for &a in &it.aff {
                                ui.selectable_value(&mut self.affinity, a, i18n::affinity(lang, a));
                            }
                        });
                    ui.add_space(6.0);
                }

                // Заточка
                if it.max_up > 0 {
                    section_label(ui, lang.t("Уровень улучшения", "Upgrade level"));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().slider_width = ui.available_width() - 56.0;
                        ui.add(egui::Slider::new(&mut self.upgrade, 0..=it.max_up).prefix("+").show_value(true));
                    });
                    ui.add_space(6.0);
                }

                // Количество
                section_label(ui, lang.t("Количество", "Quantity"));
                ui.horizontal(|ui| {
                    let max = it.max_qty();
                    ui.add(egui::DragValue::new(&mut self.qty).range(1..=max).speed(0.3));
                    for n in [1u32, 10, 99] {
                        if n <= max && widgets::ghost_button(ui, &format!("×{n}")).clicked() {
                            self.qty = n;
                        }
                    }
                });

                if it.cat == Category::Rune {
                    if let Some(v) = rune_value(it.id & 0x0FFF_FFFF) {
                        ui.add_space(8.0);
                        kv(ui, lang.t("Рун за штуку", "Runes each"), RichText::new(widgets::fmt_num(v as u64)).color(GOLD_LIGHT));
                        kv(
                            ui,
                            lang.t("Всего при использовании", "Total when used"),
                            RichText::new(widgets::fmt_num(v as u64 * self.qty as u64)).color(GOLD_LIGHT),
                        );
                    }
                }

                ui.add_space(10.0);
                let spawn_id = it.spawn_id(self.affinity, self.upgrade);
                kv(ui, "ID", RichText::new(format!("{spawn_id:08X}")).monospace().color(DIM));

                let desc = it.desc(lang);
                if !desc.is_empty() {
                    ui.add_space(6.0);
                    // Оставляем место под кнопки внизу карточки.
                    let h = (ui.available_height() - 80.0).max(40.0);
                    egui::ScrollArea::vertical().max_height(h).auto_shrink([false, true]).show(ui, |ui| {
                        ui.label(RichText::new(desc).size(12.5).color(MUTED).italics());
                    });
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    let fav = s.settings.favorites.contains(&it.id);
                    let fav_text = if fav {
                        lang.t("В избранном", "Favorited")
                    } else {
                        lang.t("В избранное", "Add to favorites")
                    };
                    let mut job = egui::text::LayoutJob::default();
                    let col = if fav { GOLD_LIGHT } else { MUTED };
                    let star_font = if fav { fill_icon_font(14.0) } else { egui::FontId::proportional(14.0) };
                    job.append(icons::STAR, 0.0, egui::TextFormat::simple(star_font, col));
                    job.append(fav_text, 6.0, egui::TextFormat::simple(egui::FontId::proportional(14.0), col));
                    if ui
                        .add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new(job)
                                .fill(egui::Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        if fav {
                            s.settings.favorites.retain(|&f| f != it.id);
                        } else {
                            s.settings.favorites.push(it.id);
                        }
                        s.save_settings();
                        if self.cat == CatFilter::Favorites {
                            self.dirty = true;
                        }
                    }
                    ui.add_space(4.0);
                    let w = ui.available_width();
                    if gold_button(ui, lang.t("Выдать предмет", "Give item"), w).clicked() {
                        match game::give_item(spawn_id, self.qty) {
                            Ok(()) => s.toast(
                                ToastKind::Ok,
                                format!("{} {} ×{}", lang.t("Выдано:", "Given:"), it.name(lang), self.qty),
                            ),
                            Err(_) => s.not_in_game(),
                        }
                    }
                });
            });
    }
}

fn item_row(
    ui: &mut egui::Ui,
    it: &Item,
    lang: Lang,
    selected: bool,
    fav: bool,
    show_sub: bool,
    h: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(3), SELECTED);
        let bar = egui::Rect::from_min_size(rect.min, Vec2::new(2.0, h));
        p.rect_filled(bar, CornerRadius::ZERO, GOLD);
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(3), RAISED);
    }
    let name_col = if selected { GOLD_LIGHT } else { TEXT };
    let mut x = rect.left() + 12.0;
    if fav {
        p.text(egui::pos2(x, rect.center().y), Align2::LEFT_CENTER, icons::STAR, fill_icon_font(12.0), GOLD);
        x += 16.0;
    }
    let right = if show_sub {
        let sub = it.cat.sub_name(lang, it.sub);
        let sub = if sub.is_empty() { it.cat.name(lang) } else { sub };
        let g = p.layout_no_wrap(sub.to_string(), egui::FontId::proportional(12.0), DIM);
        let w = g.size().x;
        p.galley(egui::pos2(rect.right() - 10.0 - w, rect.center().y - g.size().y / 2.0), g, DIM);
        rect.right() - 20.0 - w
    } else {
        rect.right() - 10.0
    };
    if it.dlc {
        let tag = p.layout_no_wrap("DLC".into(), egui::FontId::proportional(10.0), GOLD_DARK);
        p.galley(egui::pos2(right - tag.size().x, rect.center().y - tag.size().y / 2.0), tag, GOLD_DARK);
    }
    let name = p.layout(
        it.name(lang).to_string(),
        egui::FontId::proportional(14.0),
        name_col,
        (right - x - 34.0).max(40.0),
    );
    let first_row_h = name.rows.first().map(|r| r.height()).unwrap_or(14.0);
    p.with_clip_rect(egui::Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2(right - 30.0, rect.bottom())))
        .galley(egui::pos2(x, rect.center().y - first_row_h / 2.0), name, name_col);
    resp
}

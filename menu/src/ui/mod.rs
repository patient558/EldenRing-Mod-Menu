//! Окно меню: заголовок, навигация, вкладки и строка состояния.

mod character;
mod functions;
mod items;
mod npcs;
mod runes;
mod settings_tab;
mod teleport;

pub use er_style::widgets;

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke,
    Vec2, ViewportCommand,
};

use crate::flight::{self, FlightKeys, FlightState};
use crate::game;
use crate::i18n::Lang;
use crate::icons;
use crate::settings::Settings;
use crate::theme::{self, *};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Items,
    Runes,
    Character,
    Functions,
    Teleport,
    Npcs,
    Settings,
}

impl Tab {
    const ALL: [Tab; 7] = [
        Tab::Items,
        Tab::Runes,
        Tab::Character,
        Tab::Functions,
        Tab::Teleport,
        Tab::Npcs,
        Tab::Settings,
    ];

    fn label(self, lang: Lang) -> &'static str {
        match self {
            Tab::Items => lang.t("Предметы", "Items"),
            Tab::Runes => lang.t("Руны", "Runes"),
            Tab::Character => lang.t("Персонаж", "Character"),
            Tab::Functions => lang.t("Функции", "Features"),
            Tab::Teleport => lang.t("Телепорт", "Teleport"),
            Tab::Npcs => lang.t("NPC", "NPCs"),
            Tab::Settings => lang.t("Настройки", "Settings"),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Tab::Items => icons::SWORD,
            Tab::Runes => icons::COINS,
            Tab::Character => icons::USER,
            Tab::Functions => icons::AIRPLANE_TILT,
            Tab::Teleport => icons::MAP_PIN,
            Tab::Npcs => icons::USERS,
            Tab::Settings => icons::GEAR,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Ok,
    Error,
}

struct Toast {
    text: String,
    kind: ToastKind,
    at: Instant,
}

/// Общее состояние, доступное всем вкладкам.
pub struct Shared {
    pub dir: PathBuf,
    pub settings: Settings,
    pub settings_dirty: bool,
    pub flight: Arc<FlightState>,
    toast: Option<Toast>,
    /// Состояние игры, обновляется раз в кадр.
    pub in_game: bool,
    pub runes: Option<u32>,
}

impl Shared {
    pub fn lang(&self) -> Lang {
        self.settings.lang
    }

    pub fn toast(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.toast = Some(Toast { text: text.into(), kind, at: Instant::now() });
    }

    pub fn save_settings(&mut self) {
        self.settings_dirty = true;
    }

    /// Сообщение об ошибке «персонаж не загружен» на текущем языке.
    pub fn not_in_game(&mut self) {
        let msg = self.lang().t("Сначала загрузите персонажа", "Load a character first");
        self.toast(ToastKind::Error, msg);
    }
}

pub struct App {
    tab: Tab,
    shared: Shared,
    items: items::ItemsTab,
    runes: runes::RunesTab,
    character: character::CharacterTab,
    functions: functions::FunctionsTab,
    teleport: teleport::TeleportTab,
    npcs: npcs::NpcsTab,
    settings_tab: settings_tab::SettingsTab,
    was_in_game: bool,
    last_save: Instant,
}

impl App {
    fn new(cc: &eframe::CreationContext, dir: PathBuf) -> Self {
        theme::install(&cc.egui_ctx);
        let settings = Settings::load(&dir);
        let flight = FlightState::new(
            FlightKeys {
                up: settings.fly_up_key,
                down: settings.fly_down_key,
                toggle: settings.fly_toggle_key,
            },
            settings.fly_speed,
        );
        flight::spawn(flight.clone());
        if settings.always_on_top {
            cc.egui_ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        }
        // В предпросмотре стартовую вкладку можно задать: ER_MENU_TAB=0..5.
        let tab = std::env::var("ER_MENU_TAB")
            .ok()
            .filter(|_| cfg!(feature = "preview"))
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|i| Tab::ALL.get(i).copied())
            .unwrap_or(Tab::Items);
        Self {
            tab,
            shared: Shared {
                dir,
                settings,
                settings_dirty: false,
                flight,
                toast: None,
                in_game: false,
                runes: None,
            },
            items: items::ItemsTab::default(),
            runes: runes::RunesTab::default(),
            character: character::CharacterTab::default(),
            functions: functions::FunctionsTab::default(),
            teleport: teleport::TeleportTab::default(),
            npcs: npcs::NpcsTab::default(),
            settings_tab: settings_tab::SettingsTab::default(),
            was_in_game: false,
            last_save: Instant::now(),
        }
    }

    /// Раз в кадр: читаем состояние игры и восстанавливаем «липкие» флаги.
    fn poll_game(&mut self, ctx: &egui::Context) {
        let s = &mut self.shared;
        s.in_game = game::in_game();
        s.runes = if s.in_game { game::runes() } else { None };
        if s.in_game && !self.was_in_game {
            for f in s.settings.sticky_flags.clone() {
                f.set(true);
            }
        }
        self.was_in_game = s.in_game;
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(false));
        s.flight.menu_focused.store(focused, Ordering::Relaxed);

        if s.settings_dirty && self.last_save.elapsed() > Duration::from_millis(500) {
            s.settings.save(&s.dir);
            s.settings_dirty = false;
            self.last_save = Instant::now();
        }
    }

    fn title_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.shared.lang();
        let bar = ui.max_rect();
        let drag = ui.interact(bar, ui.scope_id().with("drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        ui.horizontal_centered(|ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(icons::SPARKLE).font(fill_icon_font(18.0)).color(GOLD));
            ui.label(
                RichText::new(lang.t("ELDEN RING · МОД-МЕНЮ", "ELDEN RING · MOD MENU"))
                    .font(heading_font(21.0))
                    .color(GOLD_LIGHT),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(6.0);
                // Закрыть окно нельзя (его не открыть заново без перезапуска игры) — только свернуть.
                let close = title_button(ui, icons::X, BAD, false)
                    .on_hover_text(lang.t("Свернуть меню (закрывается вместе с игрой)", "Minimize (closes with the game)"));
                let minimize = title_button(ui, icons::MINUS, GOLD_LIGHT, false);
                if close.clicked() || minimize.clicked() {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                let pinned = self.shared.settings.always_on_top;
                if title_button(ui, icons::PUSH_PIN, GOLD_LIGHT, pinned)
                    .on_hover_text(lang.t("Поверх всех окон", "Always on top"))
                    .clicked()
                {
                    let on = !pinned;
                    self.shared.settings.always_on_top = on;
                    self.shared.save_settings();
                    ui.ctx().send_viewport_cmd(ViewportCommand::WindowLevel(if on {
                        egui::WindowLevel::AlwaysOnTop
                    } else {
                        egui::WindowLevel::Normal
                    }));
                }
                ui.add_space(8.0);
                for l in [Lang::En, Lang::Ru] {
                    let name = if l == Lang::Ru { "RU" } else { "EN" };
                    if widgets::chip(ui, self.shared.settings.lang == l, name).clicked() {
                        self.shared.settings.lang = l;
                        self.shared.save_settings();
                    }
                }
            });
        });
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        let lang = self.shared.lang();
        ui.add_space(10.0);
        for tab in Tab::ALL {
            let selected = self.tab == tab;
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
            if resp.clicked() {
                self.tab = tab;
            }
            let p = ui.painter();
            let t = ui.ctx().animate_bool_with_time(resp.id, selected || resp.hovered(), 0.12);
            if t > 0.0 {
                p.rect_filled(rect, CornerRadius::ZERO, RAISED.gamma_multiply(t));
            }
            if selected {
                let bar = egui::Rect::from_min_size(rect.min, Vec2::new(2.0, rect.height()));
                p.rect_filled(bar, CornerRadius::ZERO, GOLD);
            }
            let color = if selected {
                GOLD_LIGHT
            } else if resp.hovered() {
                TEXT
            } else {
                MUTED
            };
            p.text(
                egui::pos2(rect.left() + 26.0, rect.center().y),
                Align2::CENTER_CENTER,
                tab.icon(),
                egui::FontId::proportional(16.0),
                color,
            );
            p.text(
                egui::pos2(rect.left() + 46.0, rect.center().y),
                Align2::LEFT_CENTER,
                tab.label(lang),
                if selected { semibold_font(14.5) } else { egui::FontId::proportional(14.5) },
                color,
            );
        }

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                ui.label(RichText::new("v0.1 · 1.17").size(11.0).color(DIM));
            });
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.shared.lang();
        ui.horizontal_centered(|ui| {
            ui.add_space(14.0);
            let (dot, text) = if self.shared.in_game {
                (GOOD, lang.t("Подключено · персонаж в игре", "Connected · character loaded"))
            } else if game::game_ready() {
                (GOLD, lang.t("Ожидание загрузки персонажа", "Waiting for a character"))
            } else {
                (DIM, lang.t("Ожидание игры…", "Waiting for the game…"))
            };
            ui.label(RichText::new("●").size(11.0).color(dot));
            ui.label(RichText::new(text).size(12.0).color(MUTED));
            if self.shared.flight.is_enabled() {
                ui.add_space(8.0);
                widgets::badge(ui, lang.t("ПОЛЁТ", "FLYING"), GOLD_LIGHT);
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(14.0);
                if let Some(r) = self.shared.runes {
                    ui.label(
                        RichText::new(widgets::fmt_num(r as u64))
                            .font(semibold_font(13.0))
                            .color(GOLD_LIGHT),
                    );
                    ui.label(RichText::new(lang.t("Руны:", "Runes:")).size(12.0).color(MUTED));
                }
                if let Some(toast) = &self.shared.toast {
                    let age = toast.at.elapsed().as_secs_f32();
                    if age < 4.0 {
                        let alpha = (4.0 - age).min(1.0);
                        let col = match toast.kind {
                            ToastKind::Ok => GOOD,
                            ToastKind::Error => BAD,
                        }
                        .gamma_multiply(alpha);
                        ui.add_space(16.0);
                        ui.label(RichText::new(&toast.text).size(12.5).color(col));
                    }
                }
            });
        });
    }
}

/// Кнопка в заголовке окна; `active` — подсвечена постоянно (например, закреплено).
fn title_button(ui: &mut egui::Ui, text: &str, hover: Color32, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(32.0, 28.0), Sense::click());
    let col = if resp.hovered() || active { hover } else { MUTED };
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(4), RAISED);
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, egui::FontId::proportional(14.0), col);
    resp
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_game(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        egui::Panel::top("title")
            .exact_size(48.0)
            .resizable(false)
            .frame(Frame::new().fill(BG).stroke(Stroke::new(1.0, BORDER)))
            .show(ui, |ui| self.title_bar(ui));

        egui::Panel::bottom("status")
            .exact_size(30.0)
            .resizable(false)
            .frame(Frame::new().fill(BG).stroke(Stroke::new(1.0, BORDER_DIM)))
            .show(ui, |ui| self.status_bar(ui));

        egui::Panel::left("nav")
            .exact_size(178.0)
            .resizable(false)
            .frame(Frame::new().fill(BG).stroke(Stroke::new(1.0, BORDER_DIM)))
            .show(ui, |ui| self.nav(ui));

        egui::CentralPanel::default()
            .frame(Frame::new().fill(PANEL).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                let s = &mut self.shared;
                match self.tab {
                    Tab::Items => self.items.ui(ui, s),
                    Tab::Runes => self.runes.ui(ui, s),
                    Tab::Character => self.character.ui(ui, s),
                    Tab::Functions => self.functions.ui(ui, s),
                    Tab::Teleport => self.teleport.ui(ui, s),
                    Tab::Npcs => self.npcs.ui(ui, s),
                    Tab::Settings => self.settings_tab.ui(ui, s),
                }
            });

        // Значения из игры меняются сами по себе — обновляем окно несколько раз в секунду.
        ctx.request_repaint_after(Duration::from_millis(250));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.shared.settings.save(&self.shared.dir);
    }
}

fn native_options(title: &str) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([1040.0, 680.0])
            .with_min_inner_size([860.0, 560.0])
            .with_decorations(false)
            .with_resizable(true),
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::windows::EventLoopBuilderExtWindows;
            // Окно живёт в потоке DLL, а не в главном потоке игры.
            builder.with_any_thread(true);
        })),
        persist_window: false,
        ..Default::default()
    }
}

pub fn run(dir: PathBuf) {
    let result = eframe::run_native(
        "Elden Ring Mod Menu",
        native_options("Elden Ring Mod Menu"),
        Box::new(move |cc| Ok(Box::new(App::new(cc, dir)))),
    );
    if let Err(e) = result {
        log::error!("menu window failed: {e}");
    }
}

/// Неподдерживаемая версия игры: показываем только сообщение.
pub fn run_unsupported(dir: PathBuf, (a, b, c): (u32, u32, u32)) {
    let lang = Settings::load(&dir).lang;
    let text = match lang {
        Lang::Ru => format!(
            "Версия игры {a}.{b}.{c} не поддерживается.\nМеню работает с exe 2.7.x (патч 1.17)."
        ),
        Lang::En => format!("Game version {a}.{b}.{c} is not supported.\nThe menu needs exe 2.7.x (patch 1.17)."),
    };
    let _ = eframe::run_ui_native(
        "Elden Ring Mod Menu",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([460.0, 140.0]),
            event_loop_builder: native_options("").event_loop_builder,
            ..Default::default()
        },
        move |ui, _| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_space(20.0);
                ui.label(RichText::new(&text).size(15.0));
            });
        },
    );
}

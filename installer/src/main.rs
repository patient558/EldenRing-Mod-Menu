//! Установщик мод-меню Elden Ring: находит игру, кладёт dinput8.dll рядом с
//! eldenring.exe, умеет удалять мод и запускать игру без EasyAntiCheat.

#![windows_subsystem = "windows"]

mod setup;

use std::time::Instant;

use eframe::egui::{self, Align, Align2, Layout, RichText, Sense, Stroke, Vec2, ViewportCommand};
use er_style::icons;
use er_style::theme::{self, *};
use er_style::widgets::{badge, card, chip, ghost_button, gold_button, kv, toggle_row};
use setup::{GameInfo, ModState};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    Ru,
    En,
}

impl Lang {
    fn t<'a>(self, ru: &'a str, en: &'a str) -> &'a str {
        if self == Lang::Ru { ru } else { en }
    }
}

/// steam_appid.txt нужен Steam-версии; по умолчанию включаем, только если игра в библиотеке Steam.
fn wants_steam_appid(g: &GameInfo) -> bool {
    !g.has_steam_appid && g.dir.to_string_lossy().to_lowercase().contains("steamapps")
}

struct Installer {
    lang: Lang,
    game: Option<GameInfo>,
    steam_appid: bool,
    /// Делать бэкап сохранений перед установкой.
    backup_first: bool,
    last_backup: Option<std::path::PathBuf>,
    message: Option<(bool, String, Instant)>,
}

impl Installer {
    fn new(cc: &eframe::CreationContext) -> Self {
        theme::install(&cc.egui_ctx);
        let game = setup::find_game().and_then(|d| GameInfo::inspect(&d));
        let steam_appid = game.as_ref().is_some_and(wants_steam_appid);
        Self { lang: Lang::Ru, game, steam_appid, backup_first: true, last_backup: None, message: None }
    }

    /// Бэкап сохранений на рабочий стол; возвращает false при ошибке.
    fn backup(&mut self) -> bool {
        let lang = self.lang;
        match er_backup::create() {
            Ok(b) => {
                let name = b.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                self.say(true, format!("{} {name}", lang.t("Бэкап на рабочем столе:", "Backup on Desktop:")));
                self.last_backup = Some(b.dir);
                true
            },
            Err(e) => {
                self.say(false, format!("{} {e}", lang.t("Бэкап не удался:", "Backup failed:")));
                false
            },
        }
    }

    fn refresh(&mut self) {
        if let Some(g) = &self.game {
            self.game = GameInfo::inspect(&g.dir);
        }
    }

    fn say(&mut self, ok: bool, text: impl Into<String>) {
        self.message = Some((ok, text.into(), Instant::now()));
    }

    fn pick_folder(&mut self) {
        let lang = self.lang;
        if let Some(dir) = rfd::FileDialog::new()
            .set_title(lang.t("Папка с eldenring.exe", "Folder with eldenring.exe"))
            .pick_folder()
        {
            // Принимаем и корень игры, и папку Game.
            let dir = if dir.join("eldenring.exe").is_file() { dir } else { dir.join("Game") };
            match GameInfo::inspect(&dir) {
                Some(g) => {
                    self.steam_appid = wants_steam_appid(&g);
                    self.game = Some(g);
                },
                None => self.say(false, lang.t("В этой папке нет eldenring.exe", "No eldenring.exe in that folder")),
            }
        }
    }

    fn title_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let drag = ui.interact(ui.max_rect(), ui.scope_id().with("drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        ui.horizontal_centered(|ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(icons::SPARKLE).font(fill_icon_font(18.0)).color(GOLD));
            ui.label(
                RichText::new(lang.t("МОД-МЕНЮ · УСТАНОВКА", "MOD MENU · SETUP"))
                    .font(heading_font(21.0))
                    .color(GOLD_LIGHT),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(6.0);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(32.0, 28.0), Sense::click());
                let col = if resp.hovered() { BAD } else { MUTED };
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, icons::X, egui::FontId::proportional(14.0), col);
                if resp.clicked() {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                }
                ui.add_space(8.0);
                for (l, name) in [(Lang::En, "EN"), (Lang::Ru, "RU")] {
                    if chip(ui, self.lang == l, name).clicked() {
                        self.lang = l;
                    }
                }
            });
        });
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;

        card(ui, lang.t("Папка игры", "Game folder"), |ui| {
            match &self.game {
                Some(g) => {
                    ui.label(RichText::new(g.dir.display().to_string()).color(TEXT));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        match g.version {
                            Some((a, b, c)) => {
                                let ok = g.supported();
                                badge(ui, &format!("exe {a}.{b}.{c}"), if ok { GOOD } else { BAD });
                                ui.label(
                                    RichText::new(if ok {
                                        lang.t("патч 1.17 — поддерживается", "patch 1.17 — supported")
                                    } else {
                                        lang.t("версия не поддерживается: нужен патч 1.17", "unsupported: patch 1.17 required")
                                    })
                                    .size(12.5)
                                    .color(if ok { MUTED } else { BAD }),
                                );
                            },
                            None => {
                                ui.label(RichText::new(lang.t("версия неизвестна", "unknown version")).color(DIM));
                            },
                        }
                    });
                },
                None => {
                    ui.label(
                        RichText::new(lang.t(
                            "Игра не найдена автоматически. Укажите папку, где лежит eldenring.exe.",
                            "Couldn't find the game. Pick the folder that contains eldenring.exe.",
                        ))
                        .color(MUTED),
                    );
                },
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ghost_button(ui, &format!("{}  {}", icons::FOLDER_OPEN, lang.t("Выбрать папку…", "Choose folder…"))).clicked() {
                    self.pick_folder();
                }
                if ghost_button(ui, &format!("{}  {}", icons::MAGNIFYING_GLASS, lang.t("Найти снова", "Search again"))).clicked() {
                    self.game = setup::find_game().and_then(|d| GameInfo::inspect(&d));
                    if self.game.is_none() {
                        self.say(false, lang.t("Игра не найдена", "Game not found"));
                    }
                }
            });
        });
        ui.add_space(12.0);

        let Some(game) = self.game.clone() else { return };

        card(ui, lang.t("Мод-меню", "Mod menu"), |ui| {
            let embedded = setup::embedded_version();
            let (state_text, state_col) = match &game.state {
                ModState::NotInstalled => (lang.t("не установлено", "not installed").to_string(), DIM),
                ModState::Current => (lang.t("установлено, актуальная версия", "installed, up to date").to_string(), GOOD),
                ModState::OtherVersion(v) => (format!("{} v{v}", lang.t("установлена другая версия:", "different version installed:")), GOLD),
                ModState::ForeignDll => (
                    lang.t("в папке чужой dinput8.dll — будет сохранён как dinput8.dll.bak", "a foreign dinput8.dll is present — it will be kept as dinput8.dll.bak")
                        .to_string(),
                    GOLD,
                ),
            };
            kv(ui, lang.t("Состояние", "Status"), RichText::new(state_text).color(state_col));
            kv(
                ui,
                lang.t("Версия в установщике", "Bundled version"),
                RichText::new(embedded.as_deref().map(|v| format!("v{v}")).unwrap_or_else(|| "—".into())).color(MUTED),
            );
            if game.has_backup {
                kv(
                    ui,
                    lang.t("Резервная копия", "Backup"),
                    RichText::new(lang.t("dinput8.dll.bak — вернётся при удалении", "dinput8.dll.bak — restored on uninstall")).color(MUTED),
                );
            }
            ui.add_space(6.0);
            let mut bf = self.backup_first;
            if toggle_row(
                ui,
                &mut bf,
                lang.t("Бэкап сохранений перед установкой", "Back up saves before installing"),
                lang.t("Папка с копией появится на рабочем столе", "A copy folder appears on your Desktop"),
                true,
            )
            .changed()
            {
                self.backup_first = bf;
            }
            if !game.has_steam_appid {
                let mut v = self.steam_appid;
                if toggle_row(
                    ui,
                    &mut v,
                    lang.t("Создать steam_appid.txt", "Create steam_appid.txt"),
                    lang.t("Нужно Steam-версии, чтобы eldenring.exe запускался без лаунчера", "Lets the Steam version start eldenring.exe without the launcher"),
                    true,
                )
                .changed()
                {
                    self.steam_appid = v;
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let label = match game.state {
                    ModState::Current => lang.t("Переустановить", "Reinstall"),
                    ModState::OtherVersion(_) => lang.t("Обновить", "Update"),
                    _ => lang.t("Установить", "Install"),
                };
                if gold_button(ui, label, 170.0).clicked() {
                    if !game.supported() {
                        self.say(false, lang.t("Сначала обновите игру до 1.17", "Update the game to 1.17 first"));
                    } else if self.backup_first && er_backup::saves_dir().is_some() && !self.backup() {
                        // Бэкап не удался — не ставим мод, сообщение уже показано.
                    } else {
                        match setup::install(&game, self.steam_appid) {
                            Ok(()) => {
                                let done = lang.t("Готово! Запустите игру — окно меню откроется само.", "Done! Start the game and the menu window opens by itself.");
                                let text = match &self.message {
                                    // Сохраняем сообщение о бэкапе рядом с итогом установки.
                                    Some((true, prev, _)) if self.backup_first => format!("{done}\n{prev}"),
                                    _ => done.to_string(),
                                };
                                self.say(true, text)
                            },
                            Err(e) => self.say(false, format!("{} {e}", lang.t("Ошибка:", "Error:"))),
                        }
                        self.refresh();
                    }
                }
                let installed = matches!(game.state, ModState::Current | ModState::OtherVersion(_));
                if installed && ghost_button(ui, &format!("{}  {}", icons::TRASH, lang.t("Удалить", "Uninstall"))).clicked() {
                    match setup::uninstall(&game) {
                        Ok(()) => self.say(true, lang.t("Мод удалён", "Mod removed")),
                        Err(e) => self.say(false, format!("{} {e}", lang.t("Ошибка:", "Error:"))),
                    }
                    self.refresh();
                }
                if ghost_button(ui, &format!("{}  {}", icons::PLAY, lang.t("Запустить игру", "Launch game"))).clicked() {
                    match setup::launch(&game) {
                        Ok(()) => self.say(true, lang.t("Игра запускается…", "Starting the game…")),
                        Err(e) => self.say(false, format!("{} {e}", lang.t("Ошибка:", "Error:"))),
                    }
                }
            });
        });
        ui.add_space(12.0);

        card(ui, lang.t("Резервная копия сохранений", "Save backup"), |ui| {
            let saves = er_backup::saves_dir();
            match &saves {
                Some(p) => kv(ui, lang.t("Сохранения", "Saves"), RichText::new(p.display().to_string()).color(MUTED)),
                None => {
                    ui.label(RichText::new(lang.t("Сохранения не найдены (%APPDATA%\\EldenRing)", "Saves not found (%APPDATA%\\EldenRing)")).color(DIM));
                },
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if gold_button(ui, lang.t("Создать бэкап", "Back up now"), 170.0).clicked() {
                    self.backup();
                }
                if let Some(dir) = self.last_backup.clone() {
                    if ghost_button(ui, &format!("{}  {}", icons::FOLDER_OPEN, lang.t("Открыть", "Open"))).clicked() {
                        let _ = std::process::Command::new("explorer").arg(dir).spawn();
                    }
                }
            });
        });
        ui.add_space(12.0);

        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(icons::WARNING).color(DIM));
            ui.label(
                RichText::new(lang.t(
                    "Только для одиночной игры. Запускайте eldenring.exe напрямую (кнопкой выше), а не через лаунчер с EasyAntiCheat, \
                     и не заходите в сеть с модом. Сделайте копию сохранения перед первым запуском.",
                    "Single-player only. Start eldenring.exe directly (button above), not through the EasyAntiCheat launcher, \
                     and stay offline with the mod. Back up your save before the first run.",
                ))
                .size(12.0)
                .color(DIM),
            );
        });

        if let Some((ok, text, at)) = &self.message {
            if at.elapsed().as_secs() < 8 {
                ui.add_space(10.0);
                ui.label(RichText::new(text).color(if *ok { GOOD } else { BAD }));
            }
        }
    }
}

impl eframe::App for Installer {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("title")
            .exact_size(48.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(BG).stroke(Stroke::new(1.0, BORDER)))
            .show(ui, |ui| self.title_bar(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(16)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.body(ui));
            });
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
    }
}

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Elden Ring Mod Menu — Setup")
            .with_inner_size([640.0, 620.0])
            .with_min_inner_size([560.0, 460.0])
            .with_decorations(false),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Elden Ring Mod Menu Setup",
        options,
        Box::new(|cc| Ok(Box::new(Installer::new(cc)))),
    );
}

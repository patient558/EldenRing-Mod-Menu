//! Настройки меню: хранятся в `er_menu.json` рядом с DLL.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::game::{Flag, SavedPosition};
use crate::i18n::Lang;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    /// Пропускать заставки при запуске игры.
    pub skip_intro: bool,
    /// Виртуальные коды клавиш (VK_*) для полёта вверх/вниз.
    pub fly_up_key: u16,
    pub fly_down_key: u16,
    /// Клавиша включения/выключения полёта.
    pub fly_toggle_key: u16,
    /// Метров в секунду при подъёме/спуске.
    pub fly_speed: f32,
    /// Флаги, которые включаются автоматически при загрузке персонажа.
    pub sticky_flags: Vec<Flag>,
    pub saved_positions: Vec<NamedPosition>,
    pub favorites: Vec<u32>,
    pub always_on_top: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NamedPosition {
    pub name: String,
    pub position: SavedPosition,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::Ru,
            skip_intro: true,
            fly_up_key: 0x20,     // Пробел
            fly_down_key: 0xA2,   // Левый Ctrl
            fly_toggle_key: 0x75, // F6
            fly_speed: 8.0,
            sticky_flags: Vec::new(),
            saved_positions: Vec::new(),
            favorites: Vec::new(),
            always_on_top: false,
        }
    }
}

impl Settings {
    fn path(dir: &Path) -> PathBuf {
        dir.join("er_menu.json")
    }

    pub fn load(dir: &Path) -> Self {
        fs::read_to_string(Self::path(dir))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) {
        match serde_json::to_string_pretty(self) {
            Ok(s) => {
                if let Err(e) = fs::write(Self::path(dir), s) {
                    log::warn!("couldn't save settings: {e}");
                }
            },
            Err(e) => log::warn!("couldn't serialize settings: {e}"),
        }
    }
}

pub fn init_logging(dir: &Path) {
    if let Ok(file) = fs::File::create(dir.join("er_menu.log")) {
        let _ = simplelog::WriteLogger::init(
            log::LevelFilter::Info,
            simplelog::Config::default(),
            file,
        );
    }
    std::panic::set_hook(Box::new(|info| log::error!("panic: {info}")));
}

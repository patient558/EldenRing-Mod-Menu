//! Полёт и горячие клавиши, которые работают, пока активно окно игры.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::RwLock;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::game;

/// Общее состояние между окном меню и фоновым потоком.
pub struct FlightState {
    pub enabled: AtomicBool,
    /// Окно меню сейчас в фокусе: тогда клавиши уходят в меню, а не в полёт.
    pub menu_focused: AtomicBool,
    pub keys: RwLock<FlightKeys>,
    /// Скорость, м/с × 100 (атомик, чтобы не брать блокировку каждый кадр).
    speed_centi: AtomicU32,
}

#[derive(Clone, Copy, Debug)]
pub struct FlightKeys {
    pub up: u16,
    pub down: u16,
    pub toggle: u16,
}

impl FlightState {
    pub fn new(keys: FlightKeys, speed: f32) -> Arc<Self> {
        Arc::new(Self {
            enabled: AtomicBool::new(false),
            menu_focused: AtomicBool::new(false),
            keys: RwLock::new(keys),
            speed_centi: AtomicU32::new((speed * 100.) as u32),
        })
    }

    pub fn speed(&self) -> f32 {
        self.speed_centi.load(Ordering::Relaxed) as f32 / 100.
    }

    pub fn set_speed(&self, v: f32) {
        self.speed_centi.store((v.clamp(0.5, 100.) * 100.) as u32, Ordering::Relaxed);
    }

    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
        game::set_noclip(on);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }
}

fn key_down(vk: u16) -> bool {
    vk != 0 && unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000 != 0
}

/// Активно окно нашего процесса (игры), а не меню и не другая программа.
fn game_has_focus(state: &FlightState) -> bool {
    if state.menu_focused.load(Ordering::Relaxed) {
        return false;
    }
    unsafe {
        let hwnd = GetForegroundWindow();
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        pid == GetCurrentProcessId()
    }
}

pub fn spawn(state: Arc<FlightState>) {
    thread::spawn(move || {
        let mut last = Instant::now();
        let mut toggle_was_down = false;
        loop {
            thread::sleep(Duration::from_millis(16));
            let dt = last.elapsed().as_secs_f32().min(0.1);
            last = Instant::now();

            let keys = *state.keys.read();
            let focused = game_has_focus(&state);

            let toggle_down = focused && key_down(keys.toggle);
            if toggle_down && !toggle_was_down && game::in_game() {
                state.set_enabled(!state.is_enabled());
            }
            toggle_was_down = toggle_down;

            if !state.is_enabled() {
                continue;
            }
            if !game::in_game() {
                // Загрузочный экран или выход в меню: игра сбрасывает флаги, выключаем.
                state.enabled.store(false, Ordering::Relaxed);
                continue;
            }
            // Игра может сбросить флаги после загрузки области — держим их включёнными.
            if game::noclip() == Some(false) {
                game::set_noclip(true);
            }
            if focused {
                let step = state.speed() * dt;
                if key_down(keys.up) {
                    game::nudge_vertical(step);
                }
                if key_down(keys.down) {
                    game::nudge_vertical(-step);
                }
            }
        }
    });
}

/// Человекочитаемое имя клавиши для подсказок.
pub fn key_name(vk: u16) -> String {
    match vk {
        0x20 => "Space".into(),
        0x10 | 0xA0 => "Shift".into(),
        0xA1 => "R-Shift".into(),
        0x11 | 0xA2 => "Ctrl".into(),
        0xA3 => "R-Ctrl".into(),
        0x12 | 0xA4 => "Alt".into(),
        0x21 => "PgUp".into(),
        0x22 => "PgDn".into(),
        0x24 => "Home".into(),
        0x23 => "End".into(),
        0x2D => "Insert".into(),
        0x2E => "Delete".into(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x30..=0x39 | 0x41..=0x5A => (vk as u8 as char).to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0 => "—".into(),
        _ => format!("0x{vk:02X}"),
    }
}

/// Первая нажатая сейчас клавиша (для назначения в настройках).
pub fn poll_any_key() -> Option<u16> {
    (0x08u16..=0xFE).find(|&vk| {
        !matches!(vk, 0x10 | 0x11 | 0x12) // общие Shift/Ctrl/Alt — берём левый/правый вариант
            && key_down(vk)
    })
}

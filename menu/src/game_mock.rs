//! Имитация игры для предпросмотра окна (feature "preview").
//! Повторяет публичный интерфейс game.rs.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use parking_lot::Mutex;

static RUNES: AtomicU32 = AtomicU32::new(1_254_300);
static NOCLIP: AtomicBool = AtomicBool::new(false);
static FLAGS: Mutex<Vec<Flag>> = Mutex::new(Vec::new());
static ATTRS: Mutex<[i32; 8]> = Mutex::new([40, 20, 30, 45, 18, 9, 12, 10]);
static SPEED: Mutex<f32> = Mutex::new(1.0);

pub fn in_game() -> bool {
    true
}

pub fn game_ready() -> bool {
    true
}

pub fn give_item(item_id: u32, qty: u32) -> Result<(), &'static str> {
    log::info!("mock give {item_id:08X} x{qty}");
    Ok(())
}

pub fn runes() -> Option<u32> {
    Some(RUNES.load(Ordering::Relaxed))
}

pub fn set_runes(value: u32) -> bool {
    RUNES.store(value, Ordering::Relaxed);
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attributes {
    pub values: [i32; 8],
    pub level: i32,
}

impl Attributes {
    pub fn level_for(values: &[i32; 8]) -> i32 {
        values.iter().sum::<i32>() - 79
    }
}

pub fn attributes() -> Option<Attributes> {
    let v = *ATTRS.lock();
    Some(Attributes { values: v, level: Attributes::level_for(&v) })
}

pub fn set_attributes(values: [i32; 8]) -> bool {
    *ATTRS.lock() = values;
    true
}

pub fn level_up_cost(level: i32) -> u64 {
    let l = (level + 81) as f64;
    let x = ((l - 92.0) * 0.02).max(0.0);
    ((x + 0.1) * l * l).floor() as u64 + 1
}

pub fn levels_cost(from: i32, to: i32) -> u64 {
    (from.max(1)..to.max(1)).map(level_up_cost).sum()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Flag {
    NoDamage,
    NoDeath,
    OneShot,
    InfStamina,
    InfFocus,
    InfFocusAow,
    InfConsumables,
    InfArrows,
    NoHit,
    FreezeEnemies,
    TorrentNoDeath,
    RuneArc,
    ShowAllGraces,
    HideCharacter,
}

impl Flag {
    pub const ALL: [Flag; 14] = [
        Flag::NoDamage,
        Flag::NoDeath,
        Flag::OneShot,
        Flag::InfStamina,
        Flag::InfFocus,
        Flag::InfFocusAow,
        Flag::InfConsumables,
        Flag::InfArrows,
        Flag::NoHit,
        Flag::FreezeEnemies,
        Flag::TorrentNoDeath,
        Flag::RuneArc,
        Flag::ShowAllGraces,
        Flag::HideCharacter,
    ];

    pub fn get(self) -> Option<bool> {
        Some(FLAGS.lock().contains(&self))
    }

    pub fn set(self, on: bool) {
        let mut f = FLAGS.lock();
        f.retain(|&x| x != self);
        if on {
            f.push(self);
        }
    }
}

pub fn set_noclip(on: bool) {
    NOCLIP.store(on, Ordering::Relaxed);
}

pub fn noclip() -> Option<bool> {
    Some(NOCLIP.load(Ordering::Relaxed))
}

pub fn nudge_vertical(_dy: f32) {}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct SavedPosition {
    pub pos: [f32; 5],
    pub map_id: u32,
}

pub fn current_position() -> Option<SavedPosition> {
    Some(SavedPosition { pos: [-120.4, 64.2, 812.9, 0.0, 0.0], map_id: 0x3c2c2400 })
}

pub fn load_position(_saved: &SavedPosition) -> bool {
    true
}

pub fn warp_to_grace(grace_id: u32) -> bool {
    log::info!("mock warp {grace_id}");
    true
}

pub fn player_speed() -> Option<f32> {
    Some(*SPEED.lock())
}

pub fn set_player_speed(v: f32) {
    *SPEED.lock() = v;
}

pub fn quitout() {}

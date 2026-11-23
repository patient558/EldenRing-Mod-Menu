//! Обёртка над libeldenring: всё, что меню читает из игры и пишет в неё.
//!
//! Все функции безопасно возвращают `None`/`Err`, пока персонаж не загружен.

use std::ffi::c_void;

use libeldenring::prelude::*;

/// Персонаж загружен в мир (тот же признак, что использует practice tool).
pub fn in_game() -> bool {
    POINTERS.gravity.get().is_some()
}

/// Главное меню игры уже загружено, и адреса можно читать.
pub fn game_ready() -> bool {
    POINTERS.menu_timer.read().map(|t| t > 0.).unwrap_or(false)
}

// Выдача предметов

#[repr(C)]
struct SpawnRequest {
    one: u32,
    item_id: u32,
    qty: u32,
    durability: i32,
    gem: i32,
}

type SpawnItemFn = extern "system" fn(*const c_void, *mut SpawnRequest, *mut u32, u32);

/// Кладёт предмет в инвентарь через игровую функцию (как при подборе с земли).
/// `item_id` — полный ID с битами категории (0x4000_0000 для расходников и т.д.).
pub fn give_item(item_id: u32, qty: u32) -> Result<(), &'static str> {
    if !in_game() {
        return Err("not_in_game");
    }
    let map_item_man = POINTERS.base_addresses.map_item_man as *const *const c_void;
    unsafe {
        if (*map_item_man).is_null() {
            return Err("not_in_game");
        }
        let spawn: SpawnItemFn = std::mem::transmute(POINTERS.func_item_inject);
        let mut request =
            SpawnRequest { one: 1, item_id, qty: qty.max(1), durability: -1, gem: -1 };
        let mut output = 0u32;
        spawn(*map_item_man, &mut request, &mut output, 0);
    }
    Ok(())
}

// Руны и характеристики

pub fn runes() -> Option<u32> {
    POINTERS.runes.read()
}

pub fn set_runes(value: u32) -> bool {
    in_game() && POINTERS.runes.write(value.min(999_999_999)).is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attributes {
    /// Живучесть, Ум, Стойкость, Сила, Ловкость, Разум, Вера, Таинство.
    pub values: [i32; 8],
    pub level: i32,
}

impl Attributes {
    /// В Elden Ring уровень всегда равен сумме атрибутов минус 79.
    pub fn level_for(values: &[i32; 8]) -> i32 {
        values.iter().sum::<i32>() - 79
    }
}

pub fn attributes() -> Option<Attributes> {
    let s = POINTERS.character_stats.read()?;
    Some(Attributes {
        values: [
            s.vigor,
            s.mind,
            s.endurance,
            s.strength,
            s.dexterity,
            s.intelligence,
            s.faith,
            s.arcane,
        ],
        level: s.level,
    })
}

/// Записывает атрибуты и пересчитанный уровень, не трогая руны.
pub fn set_attributes(values: [i32; 8]) -> bool {
    if !in_game() {
        return false;
    }
    let Some(mut s) = POINTERS.character_stats.read() else { return false };
    let v = values.map(|x| x.clamp(1, 99));
    s.vigor = v[0];
    s.mind = v[1];
    s.endurance = v[2];
    s.strength = v[3];
    s.dexterity = v[4];
    s.intelligence = v[5];
    s.faith = v[6];
    s.arcane = v[7];
    s.level = Attributes::level_for(&v);
    POINTERS.character_stats.write(s).is_some()
}

/// Сколько рун стоит поднять уровень с `level` до `level + 1` (формула игры).
pub fn level_up_cost(level: i32) -> u64 {
    let l = (level + 81) as f64;
    let x = ((l - 92.0) * 0.02).max(0.0);
    ((x + 0.1) * l * l).floor() as u64 + 1
}

/// Суммарная стоимость уровней в диапазоне [from, to).
pub fn levels_cost(from: i32, to: i32) -> u64 {
    (from.max(1)..to.max(1)).map(level_up_cost).sum()
}

// Флаги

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

    fn pointer(self) -> &'static Bitflag<u8> {
        let p = &*POINTERS;
        match self {
            Flag::NoDamage => &p.no_damage,
            Flag::NoDeath => &p.no_dead,
            Flag::OneShot => &p.one_shot,
            Flag::InfStamina => &p.no_stamina_consume,
            Flag::InfFocus => &p.no_fp_consume,
            Flag::InfFocusAow => &p.no_ashes_of_war_fp_consume,
            Flag::InfConsumables => &p.no_goods_consume,
            Flag::InfArrows => &p.no_arrows_consume,
            Flag::NoHit => &p.no_hit,
            Flag::FreezeEnemies => &p.no_update_ai,
            Flag::TorrentNoDeath => &p.torrent_no_dead,
            Flag::RuneArc => &p.runearc,
            Flag::ShowAllGraces => &p.show_all_graces,
            Flag::HideCharacter => &p.show_chr,
        }
    }

    /// Для «скрыть персонажа» игровой бит означает «показывать», поэтому инвертируем.
    fn inverted(self) -> bool {
        matches!(self, Flag::HideCharacter)
    }

    pub fn get(self) -> Option<bool> {
        self.pointer().get().map(|v| v != self.inverted())
    }

    pub fn set(self, on: bool) {
        self.pointer().set(on != self.inverted());
    }
}

// Перемещение

/// Режим полёта: без гравитации и без коллизий.
pub fn set_noclip(on: bool) {
    POINTERS.gravity.set(on);
    POINTERS.collision.set(on);
    POINTERS.torrent_gravity.set(on);
    POINTERS.torrent_collision.set(on);
}

pub fn noclip() -> Option<bool> {
    Some(POINTERS.gravity.get()? && POINTERS.collision.get()?)
}

/// Сдвигает персонажа (и Потока, если он под игроком) по вертикали.
pub fn nudge_vertical(dy: f32) {
    if let Some(y) = POINTERS.chunk_position.y.read() {
        POINTERS.chunk_position.y.write(y + dy);
    }
    if let Some(y) = POINTERS.torrent_chunk_position.y.read() {
        POINTERS.torrent_chunk_position.y.write(y + dy);
    }
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct SavedPosition {
    pub pos: [f32; 5],
    pub map_id: u32,
}

pub fn current_position() -> Option<SavedPosition> {
    let [x, y, z, _, _] = POINTERS.global_position.read()?;
    let [_, _, _, r1, r2] = POINTERS.chunk_position.read()?;
    let map_id = POINTERS.global_position.read_map_id()?;
    Some(SavedPosition { pos: [x, y, z, r1, r2], map_id })
}

/// Телепорт в сохранённую точку (работает в пределах загруженной области карты).
pub fn load_position(saved: &SavedPosition) -> bool {
    let (Some([gx, gy, gz, _, _]), Some([cx, cy, cz, _, _])) =
        (POINTERS.global_position.read(), POINTERS.chunk_position.read())
    else {
        return false;
    };
    let [sx, sy, sz, r1, r2] = saved.pos;
    POINTERS.chunk_position.write([sx - gx + cx, sy - gy + cy, sz - gz + cz, r1, r2]);
    POINTERS.chunk_position.write_map_id(saved.map_id);
    if let Some([tx, ty, tz, _, _]) = POINTERS.torrent_chunk_position.read() {
        POINTERS.torrent_chunk_position.write([sx - gx + tx, sy - gy + ty, sz - gz + tz, r1, r2]);
    }
    true
}

type WarpFn = extern "system" fn(u64, u64, u32);

/// Телепорт к месту благодати (ID в формате practice tool: entity id + 1000).
pub fn warp_to_grace(grace_id: u32) -> bool {
    if !in_game() {
        return false;
    }
    let (Some(a1), Some(a2)) = (POINTERS.warp1.read(), POINTERS.warp2.read()) else {
        return false;
    };
    let warp: WarpFn = unsafe { std::mem::transmute(POINTERS.func_warp) };
    warp(a1, a2, grace_id - 1000);
    true
}

/// Скорость анимаций персонажа (1.0 — обычная).
pub fn player_speed() -> Option<f32> {
    POINTERS.animation_speed.read()
}

pub fn set_player_speed(v: f32) {
    POINTERS.animation_speed.write(v.clamp(0.1, 10.0));
}

/// Мгновенный выход в главное меню с сохранением.
pub fn quitout() {
    POINTERS.quitout.write(1);
}

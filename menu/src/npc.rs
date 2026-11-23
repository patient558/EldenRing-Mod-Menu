//! Воскрешение NPC через флаги событий.
//!
//! У каждого NPC есть блок флагов: base+0 жив, +1 враждебен (можно простить),
//! +2 враждебен навсегда, +3 мёртв. Воскрешение: «жив» = 1, остальные = 0,
//! плюс снимаем флаги «исчез» у NPC из DLC. Игра применит это при загрузке локации.

use crate::data::{Npc, NpcKind};
use crate::{event_flags, game};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcState {
    Alive,
    Hostile,
    Dead,
    /// NPC из DLC исчез после удара (флаг на карте).
    Vanished,
    /// Флаги недоступны (персонаж не загружен) или блок не найден.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviveError {
    NotInGame,
    FlagsUnavailable,
    AlreadyAlive,
    WriteFailed,
}

pub fn state(npc: &Npc) -> NpcState {
    if !game::in_game() {
        return NpcState::Unknown;
    }
    match npc.kind {
        NpcKind::Defeat => match event_flags::get(npc.flag) {
            Some(true) => NpcState::Dead,
            Some(false) => NpcState::Alive,
            None => NpcState::Unknown,
        },
        NpcKind::Block => {
            let f = |i: u32| event_flags::get(npc.flag + i);
            let (Some(_alive), Some(h1), Some(h2), Some(dead)) = (f(0), f(1), f(2), f(3)) else {
                return NpcState::Unknown;
            };
            if dead {
                NpcState::Dead
            } else if npc.vanish.iter().any(|&v| event_flags::get(v) == Some(true)) {
                NpcState::Vanished
            } else if h1 || h2 {
                NpcState::Hostile
            } else {
                NpcState::Alive
            }
        },
    }
}

/// Воскрешает NPC. Ошибка `AlreadyAlive`, если NPC жив и не исчез.
pub fn revive(npc: &Npc) -> Result<(), ReviveError> {
    if !game::in_game() {
        return Err(ReviveError::NotInGame);
    }
    if !event_flags::available() {
        return Err(ReviveError::FlagsUnavailable);
    }
    match state(npc) {
        NpcState::Unknown => return Err(ReviveError::FlagsUnavailable),
        NpcState::Alive | NpcState::Hostile => return Err(ReviveError::AlreadyAlive),
        NpcState::Dead | NpcState::Vanished => {},
    }
    let ok = match npc.kind {
        NpcKind::Defeat => event_flags::set(npc.flag, false),
        NpcKind::Block => {
            let mut ok = event_flags::set(npc.flag, true);
            ok &= event_flags::set(npc.flag + 1, false);
            ok &= event_flags::set(npc.flag + 2, false);
            ok &= event_flags::set(npc.flag + 3, false);
            for &v in &npc.vanish {
                ok &= event_flags::set(v, false);
            }
            ok
        },
    };
    if ok { Ok(()) } else { Err(ReviveError::WriteFailed) }
}

/// Снимает враждебность с живого NPC (как отпущение грехов в Церкви Обетов, но для любого).
pub fn calm(npc: &Npc) -> Result<(), ReviveError> {
    if !game::in_game() {
        return Err(ReviveError::NotInGame);
    }
    if npc.kind != NpcKind::Block || state(npc) != NpcState::Hostile {
        return Err(ReviveError::AlreadyAlive);
    }
    let ok = event_flags::set(npc.flag + 1, false) & event_flags::set(npc.flag + 2, false);
    if ok { Ok(()) } else { Err(ReviveError::WriteFailed) }
}

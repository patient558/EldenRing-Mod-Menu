//! Язык интерфейса. Переводы пишутся прямо в месте использования:
//! `lang.t("Предметы", "Items")`.

use serde::{Deserialize, Serialize};

use crate::game::Flag;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    #[default]
    Ru,
    En,
}

impl Lang {
    pub fn t<'a>(self, ru: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::Ru => ru,
            Lang::En => en,
        }
    }

    pub fn flag_name(self, f: Flag) -> &'static str {
        let (ru, en) = match f {
            Flag::NoDamage => ("Бессмертие (без урона)", "No damage"),
            Flag::NoDeath => ("Не умирать", "No death"),
            Flag::OneShot => ("Убийство с одного удара", "One-shot kills"),
            Flag::InfStamina => ("Бесконечная выносливость", "Infinite stamina"),
            Flag::InfFocus => ("Бесконечные ОК", "Infinite FP"),
            Flag::InfFocusAow => ("ОК на пеплы войны не тратятся", "No FP for Ashes of War"),
            Flag::InfConsumables => ("Бесконечные расходники", "Infinite consumables"),
            Flag::InfArrows => ("Бесконечные стрелы", "Infinite arrows"),
            Flag::NoHit => ("Враги не попадают", "Enemies can't hit"),
            Flag::FreezeEnemies => ("Заморозить ИИ врагов", "Freeze enemy AI"),
            Flag::TorrentNoDeath => ("Поток не умирает", "Torrent can't die"),
            Flag::RuneArc => ("Эффект дуги руны", "Rune Arc active"),
            Flag::ShowAllGraces => ("Все благодати на карте", "Show all graces on map"),
            Flag::HideCharacter => ("Скрыть персонажа", "Hide character"),
        };
        self.t(ru, en)
    }

    pub fn flag_hint(self, f: Flag) -> &'static str {
        let (ru, en) = match f {
            Flag::NoDamage => ("Урон по вам не проходит", "You take no damage"),
            Flag::NoDeath => ("Здоровье не опускается ниже 1", "HP never drops below 1"),
            Flag::OneShot => ("Любой удар убивает врага", "Any hit kills"),
            Flag::FreezeEnemies => ("Враги стоят на месте", "Enemies stand still"),
            Flag::ShowAllGraces => ("Только отображение на карте", "Map display only"),
            _ => ("", ""),
        };
        self.t(ru, en)
    }
}

/// Названия типов оружия по `wep_type` из EquipParamWeapon.
pub fn weapon_type(lang: Lang, wep_type: u16) -> &'static str {
    let (ru, en) = match wep_type {
        1 => ("Кинжалы", "Daggers"),
        3 => ("Прямые мечи", "Straight Swords"),
        5 => ("Двуручные мечи", "Greatswords"),
        7 => ("Огромные мечи", "Colossal Swords"),
        9 => ("Изогнутые мечи", "Curved Swords"),
        11 => ("Изогнутые двуручные мечи", "Curved Greatswords"),
        13 => ("Катаны", "Katanas"),
        14 => ("Парные клинки", "Twinblades"),
        15 => ("Колющие мечи", "Thrusting Swords"),
        16 => ("Тяжёлые колющие мечи", "Heavy Thrusting Swords"),
        17 => ("Топоры", "Axes"),
        19 => ("Двуручные топоры", "Greataxes"),
        21 => ("Молоты", "Hammers"),
        23 => ("Двуручные молоты", "Great Hammers"),
        24 => ("Цепы", "Flails"),
        25 => ("Копья", "Spears"),
        28 => ("Тяжёлые копья", "Great Spears"),
        29 => ("Алебарды", "Halberds"),
        31 => ("Косы", "Reapers"),
        35 => ("Кастеты", "Fists"),
        37 => ("Когти", "Claws"),
        39 => ("Кнуты", "Whips"),
        41 => ("Огромное оружие", "Colossal Weapons"),
        50 => ("Короткие луки", "Light Bows"),
        51 => ("Луки", "Bows"),
        53 => ("Большие луки", "Greatbows"),
        55 => ("Арбалеты", "Crossbows"),
        56 => ("Баллисты", "Ballistae"),
        57 => ("Посохи", "Staves"),
        61 => ("Печати", "Sacred Seals"),
        65 => ("Малые щиты", "Small Shields"),
        67 => ("Средние щиты", "Medium Shields"),
        69 => ("Большие щиты", "Greatshields"),
        81 => ("Стрелы", "Arrows"),
        83 => ("Большие стрелы", "Greatarrows"),
        85 => ("Болты", "Bolts"),
        86 => ("Тяжёлые болты", "Greatbolts"),
        87 => ("Факелы", "Torches"),
        88 => ("Боевые искусства", "Hand-to-Hand Arts"),
        89 => ("Флаконы духов", "Perfume Bottles"),
        90 => ("Колющие щиты", "Thrusting Shields"),
        91 => ("Метательные клинки", "Throwing Blades"),
        92 => ("Мечи с обратным лезвием", "Backhand Blades"),
        93 => ("Лёгкие двуручные мечи", "Light Greatswords"),
        94 => ("Большие катаны", "Great Katanas"),
        95 => ("Звериные когти", "Beast Claws"),
        _ => ("Прочее", "Other"),
    };
    lang.t(ru, en)
}

/// Части брони по `protector_category`.
pub fn armor_part(lang: Lang, part: u16) -> &'static str {
    let (ru, en) = match part {
        0 => ("Шлемы", "Head"),
        1 => ("Доспехи", "Chest"),
        2 => ("Перчатки", "Arms"),
        3 => ("Поножи", "Legs"),
        _ => ("Прочее", "Other"),
    };
    lang.t(ru, en)
}

/// Подтипы расходников и заклинаний по `goods_type` из EquipParamGoods.
pub fn goods_type(lang: Lang, goods_type: u16) -> &'static str {
    let (ru, en) = match goods_type {
        0 => ("Расходуемые", "Consumables"),
        1 => ("Ключевые предметы", "Key Items"),
        2 => ("Материалы для крафта", "Crafting Materials"),
        3 => ("Воспоминания", "Remembrances"),
        5 => ("Чары", "Sorceries"),
        7 => ("Прах духов", "Spirit Ashes"),
        8 => ("Прах духов (особый)", "Spirit Ashes (unique)"),
        9 => ("Фляга чудесного снадобья", "Wondrous Physick"),
        10 => ("Хрустальные слёзы", "Crystal Tears"),
        11 => ("Горшки и флаконы", "Pots and Bottles"),
        12 => ("Письма и записки", "Notes and Letters"),
        14 => ("Улучшение", "Upgrade Materials"),
        15 => ("Великие руны", "Great Runes"),
        16 => ("Молитвы", "Incantations"),
        17 => ("Чары усиления", "Buff Sorceries"),
        18 => ("Молитвы усиления", "Buff Incantations"),
        _ => ("Прочее", "Other"),
    };
    lang.t(ru, en)
}

/// Пропитки оружия: смещение ID и название.
pub fn affinity(lang: Lang, offset: u32) -> &'static str {
    let (ru, en) = match offset {
        0 => ("Обычное", "Standard"),
        100 => ("Тяжёлое", "Heavy"),
        200 => ("Острое", "Keen"),
        300 => ("Качественное", "Quality"),
        400 => ("Огненное", "Fire"),
        500 => ("Пламя искусства", "Flame Art"),
        600 => ("Громовое", "Lightning"),
        700 => ("Священное", "Sacred"),
        800 => ("Магическое", "Magic"),
        900 => ("Ледяное", "Cold"),
        1000 => ("Ядовитое", "Poison"),
        1100 => ("Кровавое", "Blood"),
        1200 => ("Оккультное", "Occult"),
        _ => ("?", "?"),
    };
    lang.t(ru, en)
}

pub fn attribute_names(lang: Lang) -> [&'static str; 8] {
    match lang {
        Lang::Ru => [
            "Живучесть",
            "Ум",
            "Стойкость",
            "Сила",
            "Ловкость",
            "Разум",
            "Вера",
            "Таинство",
        ],
        Lang::En => [
            "Vigor",
            "Mind",
            "Endurance",
            "Strength",
            "Dexterity",
            "Intelligence",
            "Faith",
            "Arcane",
        ],
    }
}

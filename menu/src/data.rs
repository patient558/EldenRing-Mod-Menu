//! Списки предметов и благодатей, извлечённые из файлов игры (tools/extract_names.py).

use once_cell::sync::Lazy;
use serde::Deserialize;

use crate::i18n::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Weapon,
    Armor,
    Talisman,
    Spell,
    Spirit,
    Ash,
    Goods,
    Rune,
}

impl Category {
    pub const ALL: [Category; 8] = [
        Category::Weapon,
        Category::Armor,
        Category::Talisman,
        Category::Spell,
        Category::Spirit,
        Category::Ash,
        Category::Goods,
        Category::Rune,
    ];

    pub fn name(self, lang: Lang) -> &'static str {
        match self {
            Category::Weapon => lang.t("Оружие", "Weapons"),
            Category::Armor => lang.t("Броня", "Armor"),
            Category::Talisman => lang.t("Талисманы", "Talismans"),
            Category::Spell => lang.t("Заклинания", "Spells"),
            Category::Spirit => lang.t("Прах духов", "Spirit Ashes"),
            Category::Ash => lang.t("Пеплы войны", "Ashes of War"),
            Category::Goods => lang.t("Предметы", "Goods"),
            Category::Rune => lang.t("Руны", "Runes"),
        }
    }

    /// Подкатегория осмысленна (иначе фильтр по ней не показываем).
    pub fn has_subtypes(self) -> bool {
        matches!(self, Category::Weapon | Category::Armor | Category::Spell | Category::Goods)
    }

    pub fn sub_name(self, lang: Lang, sub: u16) -> &'static str {
        match self {
            Category::Weapon => crate::i18n::weapon_type(lang, sub),
            Category::Armor => crate::i18n::armor_part(lang, sub),
            Category::Spell | Category::Goods => crate::i18n::goods_type(lang, sub),
            _ => "",
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Item {
    /// Полный ID для выдачи (с битами категории).
    pub id: u32,
    pub ru: String,
    pub en: String,
    pub cat: Category,
    #[serde(default)]
    pub sub: u16,
    #[serde(default)]
    pub dlc: bool,
    /// Максимальная заточка: 25 (обычные камни), 10 (камни мрака), 0 — нельзя.
    #[serde(default)]
    pub max_up: u32,
    /// Доступные пропитки (смещения ID: 0, 100, ... 1200).
    #[serde(default)]
    pub aff: Vec<u32>,
    #[serde(default)]
    pub ammo: bool,
    /// Сколько штук можно держать в инвентаре (для расходников).
    #[serde(default)]
    pub max_num: u32,
    /// Описание из игры.
    #[serde(default)]
    pub desc_ru: String,
    #[serde(default)]
    pub desc_en: String,
    /// Для поиска: оба названия в нижнем регистре.
    #[serde(skip)]
    pub search: String,
}

impl Item {
    pub fn name(&self, lang: Lang) -> &str {
        match lang {
            Lang::Ru => &self.ru,
            Lang::En => &self.en,
        }
    }

    pub fn desc(&self, lang: Lang) -> &str {
        match lang {
            Lang::Ru if !self.desc_ru.is_empty() => &self.desc_ru,
            _ if !self.desc_en.is_empty() => &self.desc_en,
            _ => &self.desc_ru,
        }
    }

    /// Разумное количество по умолчанию при выдаче.
    pub fn default_qty(&self) -> u32 {
        match self.cat {
            Category::Weapon if self.ammo => 99,
            Category::Goods | Category::Rune => self.max_num.clamp(1, 99),
            _ => 1,
        }
    }

    pub fn max_qty(&self) -> u32 {
        match self.cat {
            Category::Weapon if self.ammo => 999,
            Category::Goods | Category::Rune => 999,
            _ => 10,
        }
    }

    /// ID с учётом пропитки и уровня заточки.
    pub fn spawn_id(&self, affinity: u32, upgrade: u32) -> u32 {
        match self.cat {
            Category::Weapon => self.id + affinity + upgrade.min(self.max_up),
            Category::Spirit => self.id + upgrade.min(self.max_up),
            _ => self.id,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Grace {
    pub id: u32,
    pub ru: String,
    pub en: String,
    pub region_ru: String,
    pub region_en: String,
}

impl Grace {
    pub fn name(&self, lang: Lang) -> &str {
        lang.t(&self.ru, &self.en)
    }

    pub fn region(&self, lang: Lang) -> &str {
        lang.t(&self.region_ru, &self.region_en)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NpcKind {
    /// Блок из 4 флагов состояния (жив/враждебен/враждебен навсегда/мёртв).
    Block,
    /// Один флаг «побеждён».
    Defeat,
}

#[derive(Debug, Deserialize)]
pub struct Npc {
    pub en: String,
    pub ru: String,
    pub kind: NpcKind,
    pub flag: u32,
    #[serde(default)]
    pub vanish: Vec<u32>,
    #[serde(default)]
    pub dlc: bool,
    pub loc_en: String,
    pub loc_ru: String,
}

impl Npc {
    pub fn name(&self, lang: Lang) -> &str {
        lang.t(&self.ru, &self.en)
    }

    pub fn location(&self, lang: Lang) -> &str {
        lang.t(&self.loc_ru, &self.loc_en)
    }
}

pub static NPCS: Lazy<Vec<Npc>> =
    Lazy::new(|| serde_json::from_str(include_str!("../../data/npcs.json")).expect("npcs.json"));

pub static ITEMS: Lazy<Vec<Item>> = Lazy::new(|| {
    let mut items: Vec<Item> =
        serde_json::from_str(include_str!("../../data/items.json")).expect("items.json");
    for it in &mut items {
        it.search = format!("{} {}", it.ru.to_lowercase(), it.en.to_lowercase());
    }
    items
});

pub static GRACES: Lazy<Vec<Grace>> = Lazy::new(|| {
    serde_json::from_str(include_str!("../../data/graces.json")).expect("graces.json")
});

/// ID предметов, дающих руны при использовании, с количеством рун.
/// Значения — из описаний предметов в игре.
pub fn rune_value(base_id: u32) -> Option<u32> {
    Some(match base_id {
        2900 => 200,
        2901 => 400,
        2902 => 800,
        2903 => 1_200,
        2904 => 1_600,
        2905 => 2_000,
        2906 => 2_500,
        2907 => 3_000,
        2908 => 3_800,
        2909 => 5_000,
        2910 => 6_250,
        2911 => 7_500,
        2912 => 10_000,
        2913 => 12_500,
        2914 => 15_000,
        2915 => 20_000,
        2916 => 25_000,
        2917 => 30_000,
        2918 => 35_000,
        2919 => 50_000,
        _ => return None,
    })
}

//! Ресурсы, игрушки, зелья, мобы, зоны и виды походов.

use crate::element::Element;
use crate::rng::Rng;

// ---------------------------------------------------------------- ресурсы ---

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Resource {
    Food,
    Water,
    Herb,
    Ore,
    Crystal,
    Essence,
    Core,
}

impl Resource {
    pub const ALL: [Resource; 7] = [
        Resource::Food,
        Resource::Water,
        Resource::Herb,
        Resource::Ore,
        Resource::Crystal,
        Resource::Essence,
        Resource::Core,
    ];

    pub const COUNT: usize = 7;

    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn key(self) -> &'static str {
        match self {
            Resource::Food => "food",
            Resource::Water => "water",
            Resource::Herb => "herb",
            Resource::Ore => "ore",
            Resource::Crystal => "crystal",
            Resource::Essence => "essence",
            Resource::Core => "core",
        }
    }

    pub fn parse(s: &str) -> Option<Resource> {
        Resource::ALL.into_iter().find(|r| r.key() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            Resource::Food => "Еда",
            Resource::Water => "Вода",
            Resource::Herb => "Травы",
            Resource::Ore => "Руда",
            Resource::Crystal => "Кристаллы",
            Resource::Essence => "Эссенция",
            Resource::Core => "Ядра роста",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Resource::Food => "порц.",
            Resource::Water => "фляг",
            Resource::Herb => "пуч.",
            Resource::Ore => "куск.",
            Resource::Crystal => "шт.",
            Resource::Essence => "кап.",
            Resource::Core => "ядр.",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Resource::Food => "●",
            Resource::Water => "◌",
            Resource::Herb => "❦",
            Resource::Ore => "◆",
            Resource::Crystal => "✧",
            Resource::Essence => "✶",
            Resource::Core => "◈",
        }
    }

    /// Базовая цена продажи за единицу.
    pub fn sell_price(self) -> u64 {
        match self {
            Resource::Food => 2,
            Resource::Water => 2,
            Resource::Herb => 7,
            Resource::Ore => 10,
            Resource::Crystal => 30,
            Resource::Essence => 18,
            Resource::Core => 22,
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Resource::Food => "\x1b[38;5;179m",
            Resource::Water => "\x1b[38;5;45m",
            Resource::Herb => "\x1b[38;5;77m",
            Resource::Ore => "\x1b[38;5;145m",
            Resource::Crystal => "\x1b[38;5;177m",
            Resource::Essence => "\x1b[38;5;229m",
            Resource::Core => "\x1b[38;5;141m",
        }
    }
}

// ----------------------------------------------------------------- игрушки ---

pub struct Toy {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub price: u64,
    pub joy: f32,
    pub bond: f32,
    /// Насколько игрушка замедляет падение настроения (в час, суммарно по всем игрушкам).
    pub passive: f32,
}

pub static TOYS: &[Toy] = &[
    Toy {
        id: "ball",
        name: "Мячик",
        desc: "Простой, но вечный источник радости.",
        price: 60,
        joy: 20.0,
        bond: 2.0,
        passive: 0.0,
    },
    Toy {
        id: "rope",
        name: "Канат",
        desc: "Тянуть можно бесконечно.",
        price: 85,
        joy: 22.0,
        bond: 2.0,
        passive: 0.05,
    },
    Toy {
        id: "squeaker",
        name: "Пищалка",
        desc: "Раздражает всех, кроме владельца.",
        price: 130,
        joy: 26.0,
        bond: 3.0,
        passive: 0.05,
    },
    Toy {
        id: "puzzle",
        name: "Кубик-головоломка",
        desc: "Для питомцев с интеллектом выше среднего.",
        price: 210,
        joy: 30.0,
        bond: 4.0,
        passive: 0.12,
    },
    Toy {
        id: "plush",
        name: "Плюшевый друг",
        desc: "С ним не так страшно спать одному.",
        price: 280,
        joy: 24.0,
        bond: 6.0,
        passive: 0.18,
    },
    Toy {
        id: "blanket",
        name: "Тёплый плед",
        desc: "Уют — тоже ресурс.",
        price: 190,
        joy: 15.0,
        bond: 3.0,
        passive: 0.22,
    },
    Toy {
        id: "music",
        name: "Музыкальная шкатулка",
        desc: "Мелодия, под которую засыпают.",
        price: 450,
        joy: 32.0,
        bond: 5.0,
        passive: 0.30,
    },
    Toy {
        id: "mobile",
        name: "Звёздный мобиль",
        desc: "Огромный, блестящий, стоит в углу.",
        price: 620,
        joy: 35.0,
        bond: 6.0,
        passive: 0.38,
    },
    Toy {
        id: "labyrinth",
        name: "Лабиринт",
        desc: "Занимает питомца на весь вечер.",
        price: 840,
        joy: 38.0,
        bond: 8.0,
        passive: 0.34,
    },
];

pub fn toy(id: &str) -> Option<&'static Toy> {
    TOYS.iter().find(|t| t.id == id)
}

// --------------------------------------------------------------- реликвии ---

/// Редкая находка, которую можно надеть на питомца (одна на питомца).
/// Бонусы указаны в процентах к базовым характеристикам.
pub struct Artifact {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub price: u64,
    pub atk: f32,
    pub def: f32,
    pub hp: f32,
    pub spd: f32,
    pub crit: f32,
}

pub static ARTIFACTS: &[Artifact] = &[
    Artifact {
        id: "fang",
        name: "Клык Древнего",
        desc: "Тяжёлый клык, ещё помнящий вкус битвы.",
        price: 1_400,
        atk: 14.0,
        def: 0.0,
        hp: 0.0,
        spd: 6.0,
        crit: 2.0,
    },
    Artifact {
        id: "carapace",
        name: "Каменный панцирь",
        desc: "Толстый, как терпение земли.",
        price: 1_500,
        atk: 0.0,
        def: 20.0,
        hp: 4.0,
        spd: -6.0,
        crit: 0.0,
    },
    Artifact {
        id: "golem_heart",
        name: "Сердце Голема",
        desc: "Бьётся ровно и очень громко.",
        price: 1_600,
        atk: 0.0,
        def: 2.0,
        hp: 18.0,
        spd: 0.0,
        crit: 0.0,
    },
    Artifact {
        id: "wind_feather",
        name: "Перо Ветра",
        desc: "Лёгкое, как обещание свободы.",
        price: 1_500,
        atk: 5.0,
        def: 0.0,
        hp: 0.0,
        spd: 22.0,
        crit: 0.0,
    },
    Artifact {
        id: "storm_eye",
        name: "Око Бури",
        desc: "Смотрит туда, где будет удар.",
        price: 1_800,
        atk: 8.0,
        def: 0.0,
        hp: 0.0,
        spd: 4.0,
        crit: 12.0,
    },
    Artifact {
        id: "light_tear",
        name: "Слеза Света",
        desc: "Тёплая капля, которая не высыхает.",
        price: 1_700,
        atk: 0.0,
        def: 10.0,
        hp: 10.0,
        spd: 0.0,
        crit: 0.0,
    },
    Artifact {
        id: "dark_thorn",
        name: "Шип Тьмы",
        desc: "Даёт силу, но оставляет раны.",
        price: 1_900,
        atk: 20.0,
        def: -8.0,
        hp: 0.0,
        spd: 2.0,
        crit: 6.0,
    },
    Artifact {
        id: "love_crystal",
        name: "Кристалл Любви",
        desc: "Растёт, когда рядом кто-то есть.",
        price: 2_400,
        atk: 8.0,
        def: 8.0,
        hp: 8.0,
        spd: 0.0,
        crit: 0.0,
    },
    Artifact {
        id: "volcano_heart",
        name: "Сердце Вулкана",
        desc: "Ещё тёплое. Бьётся в такт землетрясениям.",
        price: 2_100,
        atk: 12.0,
        def: 4.0,
        hp: 8.0,
        spd: 0.0,
        crit: 0.0,
    },
    Artifact {
        id: "siren_feather",
        name: "Перо Сирены",
        desc: "Если приложить к уху, слышно чужой голос.",
        price: 1_950,
        atk: 4.0,
        def: 0.0,
        hp: 0.0,
        spd: 18.0,
        crit: 4.0,
    },
    Artifact {
        id: "frozen_tear",
        name: "Замёрзшая слеза",
        desc: "Не тает. Говорят, это чья-то последняя зима.",
        price: 2_000,
        atk: 0.0,
        def: 14.0,
        hp: 8.0,
        spd: 0.0,
        crit: 0.0,
    },
    Artifact {
        id: "wolf_fang",
        name: "Клык Волка",
        desc: "Простой, крепкий, честный. Как хорошая драка.",
        price: 1_550,
        atk: 10.0,
        def: 0.0,
        hp: 0.0,
        spd: 10.0,
        crit: 2.0,
    },
    Artifact {
        id: "blood_ruby",
        name: "Кровавый Рубин",
        desc: "Тянет силы из носителя и отдаёт взамен вдвое.",
        price: 2_300,
        atk: 18.0,
        def: 0.0,
        hp: -6.0,
        spd: 2.0,
        crit: 4.0,
    },
    Artifact {
        id: "mirror_shield",
        name: "Зеркальный Щит",
        desc: "Отражает не только удары, но и самоуверенность.",
        price: 2_050,
        atk: 0.0,
        def: 16.0,
        hp: 4.0,
        spd: 4.0,
        crit: 0.0,
    },
    Artifact {
        id: "bell",
        name: "Колокольчик",
        desc: "Звенит перед каждым ударом — и удар получается точнее.",
        price: 1_850,
        atk: 2.0,
        def: 0.0,
        hp: 0.0,
        spd: 10.0,
        crit: 9.0,
    },
    Artifact {
        id: "tree_seed",
        name: "Семя Древа",
        desc: "Прорастает в самой сухой земле. И в самом сухом сердце.",
        price: 2_200,
        atk: 0.0,
        def: 8.0,
        hp: 20.0,
        spd: 0.0,
        crit: 0.0,
    },
    Artifact {
        id: "magnet",
        name: "Магнитный Кристалл",
        desc: "Притягивает металл, удачу и неприятности.",
        price: 1_700,
        atk: 6.0,
        def: 12.0,
        hp: 0.0,
        spd: 0.0,
        crit: 0.0,
    },
    Artifact {
        id: "venom_thorn",
        name: "Ядовитый Шип",
        desc: "Один укол — и враг уже думает не о бое.",
        price: 1_900,
        atk: 12.0,
        def: 0.0,
        hp: 0.0,
        spd: 0.0,
        crit: 8.0,
    },
    Artifact {
        id: "sun_shard",
        name: "Солнечный Осколок",
        desc: "Тёплый даже в полночь.",
        price: 2_250,
        atk: 6.0,
        def: 0.0,
        hp: 12.0,
        spd: 0.0,
        crit: 4.0,
    },
    Artifact {
        id: "moon_medallion",
        name: "Лунный Медальон",
        desc: "В полнолуние работает вдвое лучше.",
        price: 2_100,
        atk: 0.0,
        def: 2.0,
        hp: 0.0,
        spd: 12.0,
        crit: 6.0,
    },
    Artifact {
        id: "road_lantern",
        name: "Дорожный Фонарь",
        desc: "Жестяной фонарь со стеклом: в любой тьме виден путь.",
        price: 2_450,
        atk: 1.0,
        def: 3.0,
        hp: 6.0,
        spd: 11.0,
        crit: 2.0,
    },
    Artifact {
        id: "coil_of_rope",
        name: "Смолёный Канат",
        desc: "Найден в карьере. Держит на любом спуске.",
        price: 1_950,
        atk: 0.0,
        def: 7.0,
        hp: 11.0,
        spd: 0.0,
        crit: 1.0,
    },
];

pub fn artifact(id: &str) -> Option<&'static Artifact> {
    ARTIFACTS.iter().find(|a| a.id == id)
}

pub fn random_artifact(rng: &mut Rng) -> &'static Artifact {
    rng.pick(ARTIFACTS)
}

// ------------------------------------------------------------------ зелья ---

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Potion {
    Medkit,
    Tonic,
    Snack,
    Vigor,
    Incubator,
}

#[derive(Clone, Copy, Debug)]
pub enum PotionEffect {
    Health(f32),
    Joy(f32),
    Satiety(f32),
    Vigor(f32),
    HatchBoost(u64),
}

impl Potion {
    pub const ALL: [Potion; 5] = [
        Potion::Medkit,
        Potion::Tonic,
        Potion::Snack,
        Potion::Vigor,
        Potion::Incubator,
    ];

    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn key(self) -> &'static str {
        match self {
            Potion::Medkit => "medkit",
            Potion::Tonic => "tonic",
            Potion::Snack => "snack",
            Potion::Vigor => "vigor",
            Potion::Incubator => "incubator",
        }
    }

    pub fn parse(s: &str) -> Option<Potion> {
        Potion::ALL.into_iter().find(|p| p.key() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            Potion::Medkit => "Аптечка",
            Potion::Tonic => "Успокоительный отвар",
            Potion::Snack => "Питательный батончик",
            Potion::Vigor => "Эликсир бодрости",
            Potion::Incubator => "Инкубатор-ускоритель",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Potion::Medkit => "+40 здоровья, лечит болезнь.",
            Potion::Tonic => "+35 настроения, немного снимает ненависть.",
            Potion::Snack => "+40 сытости, не требует готовки.",
            Potion::Vigor => "+55 бодрости и немного настроения.",
            Potion::Incubator => "Ускоряет высиживание яйца на 25 минут.",
        }
    }

    pub fn price(self) -> u64 {
        match self {
            Potion::Medkit => 120,
            Potion::Tonic => 90,
            Potion::Snack => 45,
            Potion::Vigor => 100,
            Potion::Incubator => 160,
        }
    }

    pub fn effect(self) -> PotionEffect {
        match self {
            Potion::Medkit => PotionEffect::Health(40.0),
            Potion::Tonic => PotionEffect::Joy(35.0),
            Potion::Snack => PotionEffect::Satiety(40.0),
            Potion::Vigor => PotionEffect::Vigor(55.0),
            Potion::Incubator => PotionEffect::HatchBoost(25 * 60),
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Potion::Medkit => "\x1b[38;5;204m",
            Potion::Tonic => "\x1b[38;5;147m",
            Potion::Snack => "\x1b[38;5;179m",
            Potion::Vigor => "\x1b[38;5;220m",
            Potion::Incubator => "\x1b[38;5;87m",
        }
    }
}

// ---------------------------------------------------------------- походы ---

/// Куда отряд держит путь. Ресурс игрок не выбирает: поход приносит всего
/// понемногу, а маршрут лишь задаёт «уклон» — что именно попадётся чаще.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tilt {
    Larder,
    Springs,
    Herbs,
    Ore,
    Eggs,
    Relics,
}

impl Tilt {
    /// Что маршрут обещает принести чаще обычного.
    pub fn hint(self) -> &'static str {
        match self {
            Tilt::Larder => "продукты",
            Tilt::Springs => "воду и речные находки",
            Tilt::Herbs => "травы и грибы",
            Tilt::Ore => "руду и металл",
            Tilt::Eggs => "яйца",
            Tilt::Relics => "кристаллы, эссенцию и реликвии",
        }
    }
}

pub struct ExpeditionKind {
    pub id: &'static str,
    pub name: &'static str,
    pub element: Element,
    pub desc: &'static str,
    pub tilt: Tilt,
    pub danger: u32,
}

pub static EXPEDITIONS: &[ExpeditionKind] = &[
    ExpeditionKind {
        id: "forage",
        name: "Луговые тропы",
        element: Element::Nature,
        desc: "Ближние луга: безопасно, а продукты сами идут в руки.",
        tilt: Tilt::Larder,
        danger: 5,
    },
    ExpeditionKind {
        id: "spring",
        name: "Речные отмели",
        element: Element::Water,
        desc: "Броды и ручьи — вода и прибрежные находки.",
        tilt: Tilt::Springs,
        danger: 8,
    },
    ExpeditionKind {
        id: "herbalism",
        name: "Лесная чаща",
        element: Element::Nature,
        desc: "Тенистый лес, где растут редкие травы и грибы.",
        tilt: Tilt::Herbs,
        danger: 15,
    },
    ExpeditionKind {
        id: "mining",
        name: "Каменные карьеры",
        element: Element::Earth,
        desc: "Тяжёлая работа под солнцем: руда и блеск металла.",
        tilt: Tilt::Ore,
        danger: 22,
    },
    ExpeditionKind {
        id: "scouting",
        name: "Дальние земли",
        element: Element::Air,
        desc: "Долгая дорога за горизонт. Говорят, там находят яйца.",
        tilt: Tilt::Eggs,
        danger: 30,
    },
    ExpeditionKind {
        id: "ruins",
        name: "Руины Древних",
        element: Element::Psychic,
        desc: "Самые опасные и самые богатые находки.",
        tilt: Tilt::Relics,
        danger: 40,
    },
];

/// Доступные длительности похода и множитель награды.
pub const EXPEDITION_DURATIONS: [(u64, f32, &str); 3] = [
    (15 * 60, 1.0, "15 минут"),
    (60 * 60, 2.4, "1 час"),
    (4 * 60 * 60, 6.0, "4 часа"),
];

pub fn expedition_kind(id: &str) -> Option<&'static ExpeditionKind> {
    EXPEDITIONS.iter().find(|e| e.id == id)
}

/// Цена за яйцо в магазине.
pub fn egg_price(rarity: crate::data::species::Rarity) -> u64 {
    match rarity {
        crate::data::species::Rarity::Common => 1_800,
        crate::data::species::Rarity::Rare => 4_200,
        crate::data::species::Rarity::Epic => 9_000,
        crate::data::species::Rarity::Legendary => 20_000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn resource_roundtrip() {
        for r in Resource::ALL {
            assert_eq!(Resource::parse(r.key()), Some(r));
            assert!(r.sell_price() > 0);
        }
    }

    #[test]
    fn toys_and_potions_unique() {
        let mut ids = HashSet::new();
        for t in TOYS {
            assert!(ids.insert(t.id), "дубликат игрушки {}", t.id);
            assert!(t.price > 0 && t.joy > 0.0);
        }
        for p in Potion::ALL {
            assert_eq!(Potion::parse(p.key()), Some(p));
            assert!(p.price() > 0);
        }
    }

    #[test]
    fn expeditions_have_unique_ids() {
        let mut ids = HashSet::new();
        for e in EXPEDITIONS {
            assert!(ids.insert(e.id));
        }
    }
}

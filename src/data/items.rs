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
}

impl Resource {
    pub const ALL: [Resource; 6] = [
        Resource::Food,
        Resource::Water,
        Resource::Herb,
        Resource::Ore,
        Resource::Crystal,
        Resource::Essence,
    ];

    pub const COUNT: usize = 6;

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

// -------------------------------------------------------------------- бои ---

pub struct Drop {
    pub resource: Resource,
    pub min: u32,
    pub max: u32,
    pub chance: f32,
}

pub struct Mob {
    pub name: &'static str,
    pub element: Element,
    pub level: u32,
    pub hp_mul: f32,
    pub atk_mul: f32,
    pub def_mul: f32,
    pub spd_mul: f32,
    pub exp: u32,
    pub coins: u32,
    pub drops: &'static [Drop],
    /// Шанс выпадения яйца (в процентах) именно за победу над этим мобом.
    pub egg_chance: f32,
}

pub struct Zone {
    pub id: &'static str,
    pub name: &'static str,
    pub element: Element,
    pub req_level: u32,
    pub desc: &'static str,
    pub mobs: &'static [Mob],
    pub boss: Mob,
}

macro_rules! drop {
    ($res:ident, $min:literal, $max:literal, $ch:expr) => {
        Drop {
            resource: Resource::$res,
            min: $min,
            max: $max,
            chance: $ch,
        }
    };
}

macro_rules! mob {
    ($name:literal, $el:ident, $lvl:literal, $hp:literal, $atk:literal, $def:literal, $spd:literal,
     $exp:literal, $coins:literal, [$($d:expr),* $(,)?], $egg:expr) => {
        Mob {
            name: $name,
            element: Element::$el,
            level: $lvl,
            hp_mul: $hp,
            atk_mul: $atk,
            def_mul: $def,
            spd_mul: $spd,
            exp: $exp,
            coins: $coins,
            drops: &[$($d),*],
            egg_chance: $egg,
        }
    };
}

pub static ZONES: &[Zone] = &[
    Zone {
        id: "meadow",
        name: "Луговина новичков",
        element: Element::Nature,
        req_level: 1,
        desc: "Мягкая трава, жуки и первая практика.",
        mobs: &[
            mob!(
                "Травяной жук",
                Nature,
                1,
                1.12,
                0.92,
                0.9,
                1.0,
                12,
                10,
                [drop!(Food, 1, 2, 0.6), drop!(Herb, 1, 1, 0.2)],
                0.0
            ),
            mob!(
                "Полевая мышь",
                Earth,
                2,
                0.98,
                1.03,
                0.7,
                1.3,
                14,
                12,
                [drop!(Food, 1, 2, 0.5)],
                0.0
            ),
            mob!(
                "Слизень",
                Toxic,
                2,
                1.4,
                0.8,
                1.1,
                0.7,
                15,
                11,
                [drop!(Water, 1, 2, 0.4)],
                0.0
            ),
        ],
        boss: mob!(
            "Старый Дуб",
            Nature,
            5,
            2.38,
            1.15,
            1.2,
            0.7,
            80,
            90,
            [drop!(Ore, 1, 2, 0.8), drop!(Herb, 2, 3, 0.7)],
            8.0
        ),
    },
    Zone {
        id: "ash",
        name: "Пепельная пустошь",
        element: Element::Fire,
        req_level: 4,
        desc: "Здесь даже воздух обжигает.",
        mobs: &[
            mob!(
                "Пепельный пёс",
                Fire,
                5,
                1.26,
                1.26,
                0.8,
                1.1,
                26,
                20,
                [drop!(Ore, 1, 2, 0.5), drop!(Food, 1, 1, 0.4)],
                0.0
            ),
            mob!(
                "Угольный краб",
                Fire,
                6,
                1.54,
                1.03,
                1.3,
                0.7,
                28,
                22,
                [drop!(Ore, 2, 3, 0.6)],
                0.0
            ),
            mob!(
                "Дымный дух",
                Air,
                6,
                1.12,
                1.38,
                0.7,
                1.4,
                27,
                21,
                [drop!(Crystal, 1, 1, 0.10)],
                0.0
            ),
        ],
        boss: mob!(
            "Пепельный Титан",
            Fire,
            8,
            2.52,
            1.26,
            1.2,
            0.8,
            160,
            170,
            [drop!(Crystal, 1, 2, 0.6), drop!(Ore, 3, 4, 0.9)],
            10.0
        ),
    },
    Zone {
        id: "creek",
        name: "Ручей Слёз",
        element: Element::Water,
        req_level: 7,
        desc: "Тихая вода и очень голодные рыбы.",
        mobs: &[
            mob!(
                "Зубастая плотва",
                Water,
                8,
                1.12,
                1.26,
                0.8,
                1.2,
                36,
                28,
                [drop!(Food, 2, 3, 0.7), drop!(Water, 2, 2, 0.5)],
                0.0
            ),
            mob!(
                "Речной змей",
                Water,
                9,
                1.4,
                1.15,
                1.0,
                1.1,
                40,
                30,
                [drop!(Water, 3, 4, 0.6)],
                0.0
            ),
            mob!(
                "Мокрый дух",
                Water,
                9,
                1.26,
                1.38,
                1.1,
                1.0,
                38,
                29,
                [drop!(Crystal, 1, 1, 0.12)],
                0.0
            ),
        ],
        boss: mob!(
            "Хозяин Омута",
            Water,
            10,
            2.66,
            1.21,
            1.25,
            0.9,
            220,
            230,
            [drop!(Crystal, 2, 3, 0.7), drop!(Water, 4, 6, 0.9)],
            10.0
        ),
    },
    Zone {
        id: "thunder",
        name: "Громовые скалы",
        element: Element::Electric,
        req_level: 10,
        desc: "Волосы встают дыбом ещё на подходе.",
        mobs: &[
            mob!(
                "Скальный гриф",
                Air,
                11,
                1.26,
                1.38,
                0.9,
                1.3,
                50,
                36,
                [drop!(Food, 2, 3, 0.5), drop!(Ore, 1, 2, 0.4)],
                0.0
            ),
            mob!(
                "Заряженный валун",
                Electric,
                12,
                1.96,
                1.03,
                1.5,
                0.6,
                54,
                40,
                [drop!(Ore, 2, 3, 0.7)],
                0.0
            ),
            mob!(
                "Искровой элементаль",
                Electric,
                12,
                1.4,
                1.49,
                0.8,
                1.4,
                56,
                42,
                [drop!(Crystal, 1, 2, 0.15)],
                0.0
            ),
        ],
        boss: mob!(
            "Громовой Владыка",
            Electric,
            13,
            2.8,
            1.32,
            1.25,
            1.0,
            300,
            320,
            [drop!(Crystal, 2, 4, 0.8), drop!(Ore, 4, 6, 0.9)],
            12.0
        ),
    },
    Zone {
        id: "mines",
        name: "Кристальные шахты",
        element: Element::Earth,
        req_level: 13,
        desc: "Тут пахнет рудой и опасностью.",
        mobs: &[
            mob!(
                "Каменный страж",
                Earth,
                14,
                1.82,
                1.15,
                1.7,
                0.6,
                66,
                46,
                [drop!(Ore, 3, 5, 0.8)],
                0.0
            ),
            mob!(
                "Ржавый бур",
                Metal,
                15,
                1.54,
                1.38,
                1.3,
                0.8,
                70,
                48,
                [drop!(Ore, 2, 4, 0.7), drop!(Crystal, 1, 1, 0.15)],
                0.0
            ),
            mob!(
                "Подземный червь",
                Earth,
                15,
                1.96,
                1.15,
                1.1,
                0.9,
                68,
                47,
                [drop!(Food, 2, 3, 0.5)],
                0.0
            ),
        ],
        boss: mob!(
            "Смотритель Глубин",
            Earth,
            16,
            2.94,
            1.26,
            1.3,
            0.8,
            380,
            400,
            [drop!(Crystal, 3, 5, 0.8), drop!(Ore, 6, 8, 1.0)],
            14.0
        ),
    },
    Zone {
        id: "twilight",
        name: "Сумеречный лес",
        element: Element::Dark,
        req_level: 16,
        desc: "Свет сюда почти не доходит.",
        mobs: &[
            mob!(
                "Теневая кошка",
                Dark,
                17,
                1.26,
                1.49,
                0.9,
                1.4,
                82,
                55,
                [drop!(Herb, 2, 3, 0.5), drop!(Food, 2, 2, 0.4)],
                0.0
            ),
            mob!(
                "Гнилой пень",
                Nature,
                18,
                2.1,
                1.15,
                1.4,
                0.6,
                86,
                57,
                [drop!(Herb, 3, 4, 0.7)],
                0.0
            ),
            mob!(
                "Шёпот в ветвях",
                Psychic,
                18,
                1.4,
                1.38,
                1.0,
                1.2,
                88,
                58,
                [drop!(Crystal, 1, 2, 0.2)],
                0.0
            ),
        ],
        boss: mob!(
            "Хранитель Сумрака",
            Dark,
            19,
            2.8,
            1.38,
            1.25,
            1.0,
            470,
            480,
            [drop!(Crystal, 4, 6, 0.8), drop!(Herb, 4, 7, 1.0)],
            16.0
        ),
    },
    Zone {
        id: "foundry",
        name: "Заводной квартал",
        element: Element::Metal,
        req_level: 19,
        desc: "Шестерёнки размером с дом и пар над головой.",
        mobs: &[
            mob!(
                "Паровой раб",
                Metal,
                20,
                1.96,
                1.26,
                1.6,
                0.7,
                100,
                66,
                [drop!(Ore, 4, 6, 0.8)],
                0.0
            ),
            mob!(
                "Сварочный искр",
                Electric,
                21,
                1.4,
                1.49,
                1.0,
                1.3,
                104,
                68,
                [drop!(Crystal, 1, 2, 0.2)],
                0.0
            ),
            mob!(
                "Кислотный слив",
                Toxic,
                21,
                1.68,
                1.26,
                1.1,
                1.0,
                102,
                67,
                [drop!(Water, 3, 4, 0.6)],
                0.0
            ),
        ],
        boss: mob!(
            "Мастер-Механик",
            Metal,
            22,
            2.94,
            1.32,
            1.3,
            0.9,
            560,
            580,
            [drop!(Crystal, 5, 7, 0.9), drop!(Ore, 8, 11, 1.0)],
            18.0
        ),
    },
    Zone {
        id: "temple",
        name: "Храм Света",
        element: Element::Light,
        req_level: 22,
        desc: "Здесь врут даже собственные глаза.",
        mobs: &[
            mob!(
                "Светлый страж",
                Light,
                23,
                1.68,
                1.38,
                1.4,
                1.0,
                118,
                78,
                [drop!(Crystal, 2, 3, 0.3), drop!(Herb, 3, 4, 0.5)],
                0.0
            ),
            mob!(
                "Пламенный херувим",
                Fire,
                24,
                1.4,
                1.72,
                1.0,
                1.3,
                122,
                80,
                [drop!(Food, 3, 4, 0.5)],
                0.0
            ),
            mob!(
                "Эхо молитвы",
                Psychic,
                24,
                1.54,
                1.49,
                1.1,
                1.1,
                124,
                82,
                [drop!(Crystal, 1, 2, 0.2)],
                0.0
            ),
        ],
        boss: mob!(
            "Аврора, Длань Света",
            Light,
            25,
            3.08,
            1.38,
            1.3,
            1.1,
            660,
            700,
            [drop!(Crystal, 6, 9, 0.9), drop!(Essence, 2, 4, 0.8)],
            20.0
        ),
    },
    Zone {
        id: "swamp",
        name: "Токсичная топь",
        element: Element::Toxic,
        req_level: 26,
        desc: "Дышать можно, но лучше через тряпку.",
        mobs: &[
            mob!(
                "Пузырчатая тварь",
                Toxic,
                27,
                1.96,
                1.38,
                1.2,
                0.9,
                140,
                92,
                [drop!(Water, 3, 5, 0.7), drop!(Herb, 2, 3, 0.4)],
                0.0
            ),
            mob!(
                "Ржавый ихтиандр",
                Water,
                28,
                1.68,
                1.49,
                1.3,
                1.0,
                146,
                95,
                [drop!(Herb, 3, 5, 0.6)],
                0.0
            ),
            mob!(
                "Гнилостный мицелий",
                Nature,
                28,
                2.1,
                1.26,
                1.4,
                0.7,
                148,
                96,
                [drop!(Herb, 4, 6, 0.8)],
                0.0
            ),
        ],
        boss: mob!(
            "Мать Гнили",
            Toxic,
            29,
            3.08,
            1.38,
            1.3,
            1.0,
            780,
            830,
            [drop!(Crystal, 6, 10, 0.9), drop!(Herb, 8, 12, 1.0)],
            22.0
        ),
    },
    Zone {
        id: "rift",
        name: "Разлом Бездны",
        element: Element::Dark,
        req_level: 30,
        desc: "Самое глубокое место мира. Дальше — только звёзды.",
        mobs: &[
            mob!(
                "Пустотный охотник",
                Dark,
                31,
                1.82,
                1.72,
                1.2,
                1.3,
                165,
                105,
                [drop!(Crystal, 2, 4, 0.4)],
                0.0
            ),
            mob!(
                "Сломанный ангел",
                Light,
                33,
                2.1,
                1.61,
                1.4,
                1.1,
                175,
                110,
                [drop!(Crystal, 3, 5, 0.5)],
                0.0
            ),
            mob!(
                "Кошмар-паразит",
                Psychic,
                34,
                1.68,
                1.84,
                1.1,
                1.4,
                180,
                112,
                [drop!(Crystal, 2, 3, 0.4), drop!(Herb, 4, 6, 0.5)],
                0.0
            ),
        ],
        boss: mob!(
            "Бездна, Первый Голод",
            Dark,
            34,
            3.36,
            1.49,
            1.35,
            1.1,
            950,
            1050,
            [drop!(Crystal, 10, 15, 1.0), drop!(Ore, 10, 14, 1.0)],
            28.0
        ),
    },
];

/// Стартовые зоны: стартовый питомец должен иметь возможность хоть где-то драться.
pub fn zone(id: &str) -> Option<&'static Zone> {
    ZONES.iter().find(|z| z.id == id)
}

pub fn zone_index(id: &str) -> Option<usize> {
    ZONES.iter().position(|z| z.id == id)
}

// ---------------------------------------------------------------- походы ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Food,
    Water,
    Herbs,
    Ore,
    Rare,
    Eggs,
}

pub struct ExpeditionKind {
    pub id: &'static str,
    pub name: &'static str,
    pub element: Element,
    pub desc: &'static str,
    pub focus: Focus,
    pub danger: u32,
}

pub static EXPEDITIONS: &[ExpeditionKind] = &[
    ExpeditionKind {
        id: "forage",
        name: "Собирательство",
        element: Element::Nature,
        desc: "Ягоды, коренья, грибы. Спокойный и сытный поход.",
        focus: Focus::Food,
        danger: 5,
    },
    ExpeditionKind {
        id: "spring",
        name: "Водопой",
        element: Element::Water,
        desc: "Чистые ручьи и полные фляги.",
        focus: Focus::Water,
        danger: 8,
    },
    ExpeditionKind {
        id: "herbalism",
        name: "Травничество",
        element: Element::Nature,
        desc: "Редкие травы в чаще леса. Иногда попадаются кристаллы.",
        focus: Focus::Herbs,
        danger: 15,
    },
    ExpeditionKind {
        id: "mining",
        name: "Рудник",
        element: Element::Earth,
        desc: "Тяжёлая работа: руда, металл и немного кристаллов.",
        focus: Focus::Ore,
        danger: 22,
    },
    ExpeditionKind {
        id: "scouting",
        name: "Дальняя разведка",
        element: Element::Air,
        desc: "Долгая дорога за горизонт. Высокий шанс найти яйцо.",
        focus: Focus::Eggs,
        danger: 30,
    },
    ExpeditionKind {
        id: "ruins",
        name: "Руины Древних",
        element: Element::Psychic,
        desc: "Самые опасные и самые богатые находки.",
        focus: Focus::Rare,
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

/// Цена за яйцо в магазине и в гаче.
pub fn egg_price(rarity: crate::data::species::Rarity) -> u64 {
    match rarity {
        crate::data::species::Rarity::Common => 260,
        crate::data::species::Rarity::Rare => 720,
        crate::data::species::Rarity::Epic => 1_800,
        crate::data::species::Rarity::Legendary => 4_600,
    }
}

pub const GACHA_PRICE: u64 = 900;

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
    fn zones_have_valid_content() {
        let mut ids = HashSet::new();
        for z in ZONES {
            assert!(ids.insert(z.id), "дубликат зоны {}", z.id);
            assert!(!z.mobs.is_empty(), "зона {} без мобов", z.id);
            assert!(
                z.boss.level > z.req_level,
                "босс {} слабее требования",
                z.id
            );
            for m in z.mobs {
                assert!(m.level > 0 && m.exp > 0 && m.coins > 0);
            }
        }
    }

    #[test]
    fn zone_levels_are_monotonic() {
        let mut prev = 0;
        for z in ZONES {
            assert!(z.req_level >= prev, "зоны идут не по возрастанию сложности");
            prev = z.req_level;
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

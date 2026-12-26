//! Локации: пятнадцать зон, по десять обычных мобов и два босса в каждой.
//!
//! Обычный босс — гарантированный вызов, редкий босс появляется реже и
//! заметно щедрее по дропу яйца. Яйца вообще выпадают редко, поэтому
//! встреча с редким боссом — событие.

use crate::data::items::Resource;
use crate::element::Element;

/// Что выпадает с мобов и боссов зоны.
pub struct Drop {
    pub resource: Resource,
    pub min: u32,
    pub max: u32,
    pub chance: f32,
}

pub struct Mob {
    pub name: &'static str,
    pub element: Element,
    pub level_offset: u32,
    pub hp_mul: f32,
    pub atk_mul: f32,
    pub def_mul: f32,
    pub spd_mul: f32,
    pub reward_mul: f32,
}

pub struct Boss {
    pub name: &'static str,
    pub element: Element,
    pub level_offset: u32,
    pub hp_mul: f32,
    pub atk_mul: f32,
    pub def_mul: f32,
    pub spd_mul: f32,
    pub reward_mul: f32,
    /// Шанс находки яйца после победы (в процентах).
    pub egg_chance: f32,
}

pub struct Zone {
    pub id: &'static str,
    pub name: &'static str,
    pub element: Element,
    pub req_level: u32,
    pub desc: &'static str,
    pub mobs: &'static [Mob],
    pub boss: Boss,
    pub boss_rare: Boss,
    pub drops: &'static [Drop],
    pub boss_drops: &'static [Drop],
}

macro_rules! mob {
    ($name:literal, $el:ident, $off:literal, $hp:literal, $atk:literal, $def:literal, $spd:literal) => {
        Mob {
            name: $name,
            element: Element::$el,
            level_offset: $off,
            hp_mul: $hp,
            atk_mul: $atk,
            def_mul: $def,
            spd_mul: $spd,
            reward_mul: 1.0,
        }
    };
}

macro_rules! boss {
    ($name:literal, $el:ident, $off:literal, $hp:literal, $atk:literal, $def:literal, $spd:literal,
     $reward:literal, $egg:literal) => {
        Boss {
            name: $name,
            element: Element::$el,
            level_offset: $off,
            hp_mul: $hp,
            atk_mul: $atk,
            def_mul: $def,
            spd_mul: $spd,
            reward_mul: $reward,
            egg_chance: $egg,
        }
    };
}

macro_rules! drops {
    ($($res:ident, $min:literal, $max:literal, $ch:literal);* $(;)?) => {
        &[$(Drop { resource: Resource::$res, min: $min, max: $max, chance: $ch }),*]
    };
}

pub static ZONES: &[Zone] = &[
    Zone {
        id: "meadow",
        name: "Луговина новичков",
        element: Element::Nature,
        req_level: 1,
        desc: "Мягкая трава, жуки и первая практика. Здесь безопасно даже младенцу.",
        mobs: &[
            mob!("Травяной жук", Nature, 0, 0.80, 0.85, 0.90, 1.00),
            mob!("Полевая мышь", Earth, 1, 0.75, 0.90, 0.80, 1.20),
            mob!("Слизень", Toxic, 1, 1.00, 0.75, 1.05, 0.75),
            mob!("Кузнечик-переросток", Nature, 2, 0.85, 1.05, 0.85, 1.25),
            mob!("Земляной крот", Earth, 2, 1.10, 0.90, 1.15, 0.80),
            mob!("Муравей-солдат", Nature, 3, 0.95, 1.10, 0.95, 1.05),
            mob!("Гнилой гриб", Toxic, 3, 1.15, 0.80, 1.00, 0.70),
            mob!("Пыльник", Earth, 4, 1.05, 0.95, 1.10, 0.95),
            mob!("Цветочный дух", Nature, 4, 0.90, 1.15, 0.90, 1.15),
            mob!("Колючий ёж", Earth, 5, 1.20, 1.00, 1.20, 0.85),
        ],
        boss: boss!("Старый Дуб", Nature, 6, 1.80, 1.05, 1.25, 0.75, 2.2, 2.5),
        boss_rare: boss!(
            "Древень-Патриарх",
            Nature,
            7,
            2.10,
            1.15,
            1.35,
            0.80,
            2.8,
            8.0
        ),
        drops: drops![
            Food, 1, 3, 0.65; Water, 1, 2, 0.25; Herb, 1, 2, 0.35; Ore, 1, 1, 0.15
        ],
        boss_drops: drops![
            Food, 3, 5, 0.9; Herb, 2, 4, 0.8; Ore, 2, 3, 0.7; Crystal, 1, 1, 0.25
        ],
    },
    Zone {
        id: "ash",
        name: "Пепельная пустошь",
        element: Element::Fire,
        req_level: 4,
        desc: "Здесь даже воздух обжигает, а под ногами хрустит старая зола.",
        mobs: &[
            mob!("Пепельный пёс", Fire, 0, 0.90, 1.10, 0.85, 1.10),
            mob!("Угольный краб", Fire, 1, 1.15, 0.90, 1.25, 0.75),
            mob!("Дымный дух", Air, 1, 0.80, 1.15, 0.80, 1.30),
            mob!("Искровой мотылёк", Fire, 2, 0.75, 1.20, 0.80, 1.35),
            mob!("Ржавый скорпион", Metal, 2, 1.05, 1.00, 1.15, 1.00),
            mob!("Горячий вихрь", Air, 3, 0.85, 1.15, 0.85, 1.25),
            mob!("Тлеющий скелет", Fire, 3, 1.10, 1.05, 1.00, 0.90),
            mob!("Шлаковый голем", Metal, 4, 1.45, 0.95, 1.45, 0.65),
            mob!("Огненная саламандра", Fire, 4, 0.95, 1.20, 0.95, 1.15),
            mob!("Ветряной бес", Air, 5, 0.80, 1.25, 0.80, 1.30),
        ],
        boss: boss!("Пепельный Титан", Fire, 5, 1.85, 1.10, 1.30, 0.80, 2.4, 2.5),
        boss_rare: boss!("Хранитель Углей", Fire, 7, 2.15, 1.20, 1.40, 0.85, 3.0, 8.0),
        drops: drops![
            Food, 1, 2, 0.35; Ore, 2, 3, 0.55; Crystal, 1, 1, 0.12; Essence, 1, 2, 0.15
        ],
        boss_drops: drops![
            Ore, 4, 6, 0.9; Crystal, 2, 3, 0.8; Essence, 2, 3, 0.7; Food, 2, 4, 0.6
        ],
    },
    Zone {
        id: "creek",
        name: "Ручей Слёз",
        element: Element::Water,
        req_level: 7,
        desc: "Тихая вода, скользкие берега и очень голодные рыбы.",
        mobs: &[
            mob!("Зубастая плотва", Water, 0, 0.85, 1.10, 0.85, 1.20),
            mob!("Речной змей", Water, 1, 1.00, 1.05, 1.00, 1.10),
            mob!("Мокрый дух", Water, 1, 0.90, 1.20, 1.05, 1.00),
            mob!("Болотный тритон", Nature, 2, 1.05, 1.00, 1.10, 1.05),
            mob!("Ледяная рыбка", Ice, 2, 0.90, 1.15, 0.95, 1.25),
            mob!("Камышовый шёпот", Nature, 3, 0.95, 1.20, 0.95, 1.15),
            mob!("Русалочий детёныш", Water, 3, 1.00, 1.10, 1.05, 1.10),
            mob!("Скользкий угорь", Water, 4, 0.90, 1.20, 0.90, 1.30),
            mob!("Морозный рак", Ice, 4, 1.30, 1.00, 1.30, 0.80),
            mob!("Кувшинка-обманка", Nature, 5, 1.10, 1.10, 1.10, 0.95),
        ],
        boss: boss!("Хозяин Омута", Water, 5, 1.95, 1.10, 1.35, 0.85, 2.5, 3.0),
        boss_rare: boss!("Ледяная Мать", Ice, 7, 2.20, 1.20, 1.45, 0.90, 3.1, 9.0),
        drops: drops![
            Food, 2, 3, 0.7; Water, 2, 4, 0.75; Herb, 1, 3, 0.4; Crystal, 1, 1, 0.1
        ],
        boss_drops: drops![
            Water, 5, 8, 0.9; Crystal, 2, 4, 0.8; Essence, 2, 3, 0.7; Food, 3, 5, 0.7
        ],
    },
    Zone {
        id: "thunder",
        name: "Громовые скалы",
        element: Element::Electric,
        req_level: 10,
        desc: "Волосы встают дыбом ещё на подходе, а эхо бьёт по ушам.",
        mobs: &[
            mob!("Скальный гриф", Air, 0, 0.90, 1.15, 0.90, 1.25),
            mob!("Заряженный валун", Electric, 1, 1.35, 0.90, 1.40, 0.65),
            mob!("Искровой элементаль", Electric, 1, 0.95, 1.25, 0.90, 1.30),
            mob!("Шумный ворон", Sound, 2, 0.85, 1.15, 0.85, 1.30),
            mob!("Громовой баран", Electric, 2, 1.25, 1.05, 1.20, 0.85),
            mob!("Ветряной змей", Air, 3, 0.90, 1.20, 0.95, 1.25),
            mob!("Эхо-дух", Sound, 3, 0.95, 1.25, 0.90, 1.20),
            mob!("Молниевый паук", Electric, 4, 0.90, 1.30, 0.90, 1.30),
            mob!("Свистящий камень", Sound, 4, 1.20, 1.05, 1.25, 0.85),
            mob!("Буревестник", Air, 5, 0.95, 1.25, 0.90, 1.30),
        ],
        boss: boss!(
            "Громовой Владыка",
            Electric,
            5,
            1.95,
            1.15,
            1.30,
            0.95,
            2.7,
            3.0
        ),
        boss_rare: boss!("Эхо Грозы", Sound, 7, 2.20, 1.25, 1.35, 1.00, 3.2, 9.0),
        drops: drops![
            Ore, 2, 4, 0.6; Crystal, 1, 2, 0.25; Essence, 1, 3, 0.3; Food, 1, 2, 0.3
        ],
        boss_drops: drops![
            Crystal, 3, 5, 0.85; Ore, 5, 7, 0.9; Essence, 3, 4, 0.8
        ],
    },
    Zone {
        id: "mines",
        name: "Кристальные шахты",
        element: Element::Earth,
        req_level: 13,
        desc: "Тут пахнет рудой, сыростью и очень старыми неприятностями.",
        mobs: &[
            mob!("Каменный страж", Earth, 0, 1.30, 1.00, 1.60, 0.65),
            mob!("Ржавый бур", Metal, 1, 1.10, 1.20, 1.30, 0.80),
            mob!("Подземный червь", Earth, 1, 1.40, 1.00, 1.10, 0.90),
            mob!("Кристальный паук", Earth, 2, 1.00, 1.20, 1.05, 1.20),
            mob!("Кислотный гриб", Toxic, 2, 1.10, 1.10, 1.05, 0.85),
            mob!("Железный нетопырь", Metal, 3, 0.90, 1.25, 0.95, 1.30),
            mob!("Гравийный элементаль", Earth, 3, 1.25, 1.05, 1.30, 0.80),
            mob!("Токсичный слизень", Toxic, 4, 1.30, 1.05, 1.15, 0.80),
            mob!("Шахтёр-призрак", Metal, 4, 1.00, 1.25, 1.00, 1.10),
            mob!("Глиняный голем", Earth, 5, 1.50, 1.00, 1.45, 0.65),
        ],
        boss: boss!(
            "Смотритель Глубин",
            Earth,
            5,
            2.05,
            1.10,
            1.45,
            0.80,
            2.8,
            3.0
        ),
        boss_rare: boss!(
            "Кристальный Молох",
            Metal,
            7,
            2.30,
            1.20,
            1.55,
            0.85,
            3.4,
            9.0
        ),
        drops: drops![
            Ore, 3, 5, 0.8; Crystal, 1, 2, 0.3; Essence, 2, 3, 0.35; Water, 1, 2, 0.25
        ],
        boss_drops: drops![
            Crystal, 4, 6, 0.9; Ore, 7, 10, 1.0; Essence, 3, 5, 0.85
        ],
    },
    Zone {
        id: "twilight",
        name: "Сумеречный лес",
        element: Element::Dark,
        req_level: 16,
        desc: "Свет сюда почти не доходит, зато шёпот — постоянно.",
        mobs: &[
            mob!("Теневая кошка", Dark, 0, 0.90, 1.30, 0.90, 1.35),
            mob!("Гнилой пень", Nature, 1, 1.45, 1.00, 1.35, 0.65),
            mob!("Шёпот в ветвях", Psychic, 1, 0.95, 1.25, 0.95, 1.20),
            mob!("Ночной паук", Dark, 2, 0.95, 1.30, 0.95, 1.30),
            mob!("Сонный гриб", Psychic, 2, 1.10, 1.15, 1.10, 0.90),
            mob!("Лунный волк", Dark, 3, 1.05, 1.30, 1.00, 1.25),
            mob!("Кошмарный мотылёк", Psychic, 3, 0.90, 1.35, 0.90, 1.30),
            mob!("Терновый куст", Nature, 4, 1.35, 1.05, 1.30, 0.75),
            mob!("Безглазый страж", Dark, 4, 1.25, 1.20, 1.20, 0.95),
            mob!("Шелест листвы", Nature, 5, 1.15, 1.15, 1.15, 1.00),
        ],
        boss: boss!(
            "Хранитель Сумрака",
            Dark,
            5,
            2.05,
            1.20,
            1.35,
            0.95,
            2.8,
            3.0
        ),
        boss_rare: boss!(
            "Лунный Плакальщик",
            Psychic,
            7,
            2.30,
            1.30,
            1.40,
            1.00,
            3.4,
            9.0
        ),
        drops: drops![
            Herb, 2, 4, 0.6; Crystal, 1, 2, 0.25; Essence, 2, 3, 0.4; Food, 2, 3, 0.35
        ],
        boss_drops: drops![
            Crystal, 4, 6, 0.9; Essence, 4, 6, 0.9; Herb, 5, 8, 0.8
        ],
    },
    Zone {
        id: "foundry",
        name: "Заводной квартал",
        element: Element::Metal,
        req_level: 19,
        desc: "Шестерёнки размером с дом, пар над головой и искры под ногами.",
        mobs: &[
            mob!("Паровой раб", Metal, 0, 1.35, 1.05, 1.50, 0.70),
            mob!("Сварочный искр", Electric, 1, 0.95, 1.30, 0.95, 1.30),
            mob!("Кислотный слив", Toxic, 1, 1.20, 1.10, 1.10, 0.95),
            mob!("Механический пёс", Metal, 2, 1.10, 1.25, 1.15, 1.05),
            mob!("Горелка-автомат", Fire, 2, 1.15, 1.25, 1.10, 0.95),
            mob!("Кабельный червь", Electric, 3, 1.00, 1.30, 1.00, 1.30),
            mob!("Молотобоец", Metal, 3, 1.45, 1.15, 1.40, 0.65),
            mob!("Шлаковая тварь", Fire, 4, 1.30, 1.20, 1.15, 0.80),
            mob!("Реле-дух", Electric, 4, 0.95, 1.35, 0.95, 1.30),
            mob!("Бронелист", Metal, 5, 1.55, 1.05, 1.55, 0.60),
        ],
        boss: boss!("Мастер-Механик", Metal, 5, 2.10, 1.15, 1.50, 0.85, 2.9, 3.0),
        boss_rare: boss!("Печь-Титан", Fire, 7, 2.35, 1.30, 1.50, 0.85, 3.5, 9.0),
        drops: drops![
            Ore, 3, 6, 0.85; Crystal, 1, 2, 0.3; Essence, 2, 4, 0.4; Water, 1, 2, 0.3
        ],
        boss_drops: drops![
            Ore, 8, 12, 1.0; Crystal, 4, 7, 0.9; Essence, 3, 6, 0.85
        ],
    },
    Zone {
        id: "temple",
        name: "Храм Света",
        element: Element::Light,
        req_level: 22,
        desc: "Здесь врут даже собственные глаза, но поют очень красиво.",
        mobs: &[
            mob!("Светлый страж", Light, 0, 1.15, 1.20, 1.35, 0.95),
            mob!("Небесный херувим", Light, 1, 1.00, 1.35, 1.05, 1.25),
            mob!("Эхо молитвы", Sound, 1, 1.05, 1.30, 1.05, 1.15),
            mob!("Храмовый кот", Light, 2, 0.95, 1.25, 1.00, 1.30),
            mob!("Амур-статуя", Love, 2, 1.30, 1.15, 1.30, 0.80),
            mob!("Певчий дух", Sound, 3, 1.00, 1.35, 1.00, 1.20),
            mob!("Слепой пилигрим", Light, 3, 1.20, 1.25, 1.20, 0.90),
            mob!("Сердечный огонёк", Love, 4, 1.00, 1.35, 1.00, 1.25),
            mob!("Звонкий колокол", Sound, 4, 1.35, 1.15, 1.35, 0.75),
            mob!("Свечной ангел", Light, 5, 1.15, 1.35, 1.20, 1.10),
        ],
        boss: boss!(
            "Аврора, Длань Света",
            Light,
            5,
            2.10,
            1.25,
            1.40,
            1.00,
            3.0,
            3.0
        ),
        boss_rare: boss!("Серафим Суда", Light, 7, 2.35, 1.35, 1.50, 1.05, 3.6, 9.0),
        drops: drops![
            Herb, 2, 4, 0.55; Crystal, 1, 2, 0.3; Essence, 2, 4, 0.45; Food, 2, 3, 0.3
        ],
        boss_drops: drops![
            Crystal, 5, 8, 0.9; Essence, 5, 8, 0.9; Herb, 6, 9, 0.8
        ],
    },
    Zone {
        id: "swamp",
        name: "Токсичная топь",
        element: Element::Toxic,
        req_level: 25,
        desc: "Дышать можно, но лучше через тряпку. Кровь тут тоже своя.",
        mobs: &[
            mob!("Пузырчатая тварь", Toxic, 0, 1.35, 1.15, 1.20, 0.85),
            mob!("Ржавый ихтиандр", Water, 1, 1.15, 1.25, 1.25, 0.95),
            mob!("Гнилостный мицелий", Toxic, 1, 1.45, 1.10, 1.30, 0.70),
            mob!("Кровавая пиявка", Blood, 2, 1.10, 1.30, 1.05, 1.15),
            mob!("Болотный утопленник", Water, 2, 1.30, 1.20, 1.20, 0.85),
            mob!("Кислотная лягушка", Toxic, 3, 1.10, 1.30, 1.10, 1.10),
            mob!("Москит-вампир", Blood, 3, 0.90, 1.35, 0.90, 1.35),
            mob!("Тинная ведьма", Toxic, 4, 1.10, 1.35, 1.15, 1.05),
            mob!("Мокрая кость", Water, 4, 1.25, 1.25, 1.30, 0.85),
            mob!("Алая тина", Blood, 5, 1.40, 1.25, 1.25, 0.80),
        ],
        boss: boss!("Мать Гнили", Toxic, 5, 2.15, 1.20, 1.45, 0.90, 3.0, 3.0),
        boss_rare: boss!(
            "Кровавая Ведьма",
            Blood,
            7,
            2.35,
            1.35,
            1.45,
            1.00,
            3.6,
            9.0
        ),
        drops: drops![
            Herb, 3, 5, 0.7; Water, 2, 4, 0.5; Essence, 2, 4, 0.45; Crystal, 1, 1, 0.2
        ],
        boss_drops: drops![
            Essence, 5, 8, 0.9; Crystal, 4, 6, 0.85; Herb, 7, 10, 0.95
        ],
    },
    Zone {
        id: "glacier",
        name: "Ледяные перевалы",
        element: Element::Ice,
        req_level: 28,
        desc: "Ветер срезает слова на полуслове, а лёд помнит всех, кто ушёл вниз.",
        mobs: &[
            mob!("Ледяной волк", Ice, 0, 1.05, 1.30, 1.05, 1.25),
            mob!("Снежный краб", Ice, 1, 1.40, 1.10, 1.40, 0.70),
            mob!("Морозный дух", Air, 1, 0.95, 1.30, 0.95, 1.30),
            mob!("Мёрзлый утопленник", Water, 2, 1.30, 1.20, 1.25, 0.85),
            mob!("Градинка", Ice, 2, 0.90, 1.35, 0.90, 1.35),
            mob!("Вьюжный призрак", Air, 3, 1.00, 1.35, 1.00, 1.25),
            mob!("Ледяной червь", Ice, 3, 1.45, 1.10, 1.30, 0.70),
            mob!("Застывшая рыба", Water, 4, 1.25, 1.20, 1.25, 0.90),
            mob!("Шквальный элементаль", Air, 4, 1.05, 1.35, 1.05, 1.25),
            mob!("Сосульчатый голем", Ice, 5, 1.55, 1.10, 1.50, 0.65),
        ],
        boss: boss!("Ледяной Колосс", Ice, 5, 2.20, 1.20, 1.55, 0.80, 3.1, 3.5),
        boss_rare: boss!("Дыхание Зимы", Ice, 7, 2.45, 1.30, 1.55, 0.90, 3.7, 10.0),
        drops: drops![
            Water, 3, 6, 0.8; Crystal, 2, 3, 0.35; Essence, 2, 4, 0.45; Ore, 2, 4, 0.5
        ],
        boss_drops: drops![
            Crystal, 6, 9, 0.9; Essence, 5, 8, 0.9; Water, 8, 12, 1.0
        ],
    },
    Zone {
        id: "canyon",
        name: "Звонкие каньоны",
        element: Element::Sound,
        req_level: 31,
        desc: "Каждое слово возвращается эхом — и не всегда твоим.",
        mobs: &[
            mob!("Звонкий летун", Sound, 0, 0.95, 1.35, 0.95, 1.35),
            mob!("Каньонный гриф", Air, 1, 1.05, 1.30, 1.00, 1.25),
            mob!("Эхо-ящер", Sound, 1, 1.20, 1.30, 1.15, 1.05),
            mob!("Ветряной вихрь", Air, 2, 0.95, 1.35, 0.95, 1.30),
            mob!("Громовый скарабей", Electric, 2, 1.25, 1.25, 1.25, 0.90),
            mob!("Свистящая змея", Sound, 3, 1.10, 1.35, 1.05, 1.20),
            mob!("Камертонный дух", Sound, 3, 1.00, 1.40, 1.00, 1.20),
            mob!("Пыльный элементаль", Air, 4, 1.20, 1.30, 1.20, 0.95),
            mob!("Разрядный паук", Electric, 4, 1.00, 1.40, 1.00, 1.30),
            mob!("Поющий камень", Sound, 5, 1.60, 1.20, 1.55, 0.60),
        ],
        boss: boss!(
            "Звонкий Хранитель",
            Sound,
            5,
            2.20,
            1.25,
            1.45,
            1.00,
            3.2,
            3.5
        ),
        boss_rare: boss!("Голос Бездны", Sound, 7, 2.45, 1.35, 1.50, 1.05, 3.8, 10.0),
        drops: drops![
            Ore, 3, 6, 0.7; Crystal, 2, 4, 0.4; Essence, 3, 5, 0.5
        ],
        boss_drops: drops![
            Crystal, 7, 10, 0.9; Essence, 6, 9, 0.9; Ore, 8, 12, 1.0
        ],
    },
    Zone {
        id: "crimson",
        name: "Багровые топи",
        element: Element::Blood,
        req_level: 34,
        desc: "Вода здесь красная, и это не закат. Лучше не спрашивать.",
        mobs: &[
            mob!("Багровый пёс", Blood, 0, 1.05, 1.35, 1.00, 1.25),
            mob!("Кровавая мышь", Blood, 1, 0.90, 1.35, 0.90, 1.40),
            mob!("Пламенный упырь", Fire, 1, 1.20, 1.30, 1.15, 1.00),
            mob!("Теневой страж", Dark, 2, 1.25, 1.30, 1.25, 0.95),
            mob!("Кровосос-паук", Blood, 2, 0.95, 1.40, 0.95, 1.30),
            mob!("Пепельный вампир", Fire, 3, 1.15, 1.35, 1.15, 1.05),
            mob!("Тёмный рыцарь", Dark, 3, 1.45, 1.25, 1.35, 0.80),
            mob!("Алая гарпия", Blood, 4, 1.00, 1.40, 1.00, 1.30),
            mob!("Жаждущий дух", Blood, 4, 1.10, 1.35, 1.10, 1.15),
            mob!("Угольный демон", Fire, 5, 1.35, 1.35, 1.25, 0.90),
        ],
        boss: boss!("Багровый Барон", Blood, 5, 2.25, 1.30, 1.45, 1.00, 3.3, 4.0),
        boss_rare: boss!(
            "Прародитель Крови",
            Blood,
            8,
            2.55,
            1.40,
            1.55,
            1.05,
            4.0,
            11.0
        ),
        drops: drops![
            Herb, 3, 6, 0.65; Crystal, 2, 4, 0.4; Essence, 4, 6, 0.55
        ],
        boss_drops: drops![
            Crystal, 8, 12, 0.95; Essence, 7, 11, 0.95; Herb, 8, 12, 0.9
        ],
    },
    Zone {
        id: "heart",
        name: "Сердце Леса",
        element: Element::Nature,
        req_level: 37,
        desc: "Деревья здесь выше башен, а любовь растёт прямо из земли.",
        mobs: &[
            mob!("Древесный страж", Nature, 0, 1.45, 1.25, 1.40, 0.80),
            mob!("Любовный мотылёк", Love, 1, 0.95, 1.35, 0.95, 1.35),
            mob!("Светящийся олень", Light, 1, 1.10, 1.30, 1.10, 1.20),
            mob!("Шипастый побег", Nature, 2, 1.35, 1.30, 1.30, 0.85),
            mob!("Сердечный жук", Love, 2, 1.00, 1.35, 1.00, 1.25),
            mob!("Дух ручья", Nature, 3, 1.15, 1.30, 1.15, 1.05),
            mob!("Лунный светлячок", Light, 3, 0.95, 1.40, 0.95, 1.30),
            mob!("Ревнивый куст", Love, 4, 1.40, 1.30, 1.35, 0.80),
            mob!("Лесной великан", Nature, 4, 1.60, 1.25, 1.50, 0.60),
            mob!("Поющий цветок", Love, 5, 1.05, 1.40, 1.05, 1.20),
        ],
        boss: boss!("Сердце Леса", Nature, 5, 2.30, 1.30, 1.55, 0.85, 3.4, 4.0),
        boss_rare: boss!(
            "Весенний Король",
            Love,
            8,
            2.55,
            1.40,
            1.55,
            1.00,
            4.0,
            11.0
        ),
        drops: drops![
            Food, 3, 6, 0.7; Herb, 4, 7, 0.85; Crystal, 2, 4, 0.45; Essence, 3, 5, 0.5
        ],
        boss_drops: drops![
            Herb, 10, 15, 1.0; Crystal, 7, 10, 0.9; Essence, 6, 10, 0.9; Food, 8, 12, 0.9
        ],
    },
    Zone {
        id: "stormsea",
        name: "Океан Бурь",
        element: Element::Water,
        req_level: 40,
        desc: "Волны выше домов, и в каждой — чей-то злой характер.",
        mobs: &[
            mob!("Штормовой краб", Water, 0, 1.40, 1.30, 1.45, 0.80),
            mob!("Морской змей", Water, 1, 1.20, 1.35, 1.20, 1.15),
            mob!("Ветряной дельфин", Air, 1, 1.00, 1.35, 1.00, 1.35),
            mob!("Громовой скат", Electric, 2, 1.10, 1.40, 1.10, 1.25),
            mob!("Солёный элементаль", Water, 2, 1.30, 1.30, 1.30, 0.90),
            mob!("Штормовая птица", Air, 3, 1.05, 1.40, 1.05, 1.30),
            mob!("Электрический угорь", Electric, 3, 1.10, 1.40, 1.10, 1.30),
            mob!("Пенный голем", Water, 4, 1.55, 1.25, 1.50, 0.65),
            mob!("Молниевый кит", Electric, 4, 1.65, 1.35, 1.40, 0.65),
            mob!("Ветряной призрак", Air, 5, 1.00, 1.45, 1.00, 1.35),
        ],
        boss: boss!(
            "Океанский Титан",
            Water,
            5,
            2.35,
            1.30,
            1.55,
            0.90,
            3.5,
            4.0
        ),
        boss_rare: boss!(
            "Повелитель Штормов",
            Electric,
            8,
            2.60,
            1.45,
            1.55,
            1.00,
            4.2,
            11.0
        ),
        drops: drops![
            Water, 4, 8, 0.85; Crystal, 2, 4, 0.45; Essence, 3, 6, 0.55; Food, 2, 4, 0.4
        ],
        boss_drops: drops![
            Crystal, 8, 12, 0.95; Essence, 7, 11, 0.95; Water, 10, 15, 1.0
        ],
    },
    Zone {
        id: "abyss",
        name: "Разлом Бездны",
        element: Element::Dark,
        req_level: 45,
        desc: "Самое глубокое место мира. Дальше — только звёзды и чужие сны.",
        mobs: &[
            mob!("Пустотный охотник", Dark, 0, 1.10, 1.45, 1.10, 1.35),
            mob!("Сломанный ангел", Light, 1, 1.25, 1.40, 1.30, 1.10),
            mob!("Кошмар-паразит", Psychic, 1, 1.00, 1.50, 1.00, 1.35),
            mob!("Кровавый обитатель", Blood, 2, 1.20, 1.45, 1.20, 1.20),
            mob!("Безликий страж", Dark, 2, 1.45, 1.40, 1.45, 0.90),
            mob!("Пси-пожиратель", Psychic, 3, 1.05, 1.50, 1.05, 1.30),
            mob!("Тень крови", Blood, 3, 1.15, 1.45, 1.15, 1.25),
            mob!("Голодный глаз", Dark, 4, 1.10, 1.50, 1.10, 1.30),
            mob!("Кровавый туман", Blood, 4, 1.25, 1.45, 1.20, 1.15),
            mob!("Древний ужас", Psychic, 5, 1.65, 1.45, 1.50, 0.75),
        ],
        boss: boss!(
            "Бездна, Первый Голод",
            Dark,
            6,
            2.45,
            1.40,
            1.55,
            1.00,
            4.0,
            5.0
        ),
        boss_rare: boss!("Безликий", Psychic, 9, 2.75, 1.50, 1.60, 1.10, 4.6, 12.0),
        drops: drops![
            Crystal, 3, 6, 0.6; Essence, 5, 8, 0.7; Ore, 3, 6, 0.5
        ],
        boss_drops: drops![
            Crystal, 12, 18, 1.0; Essence, 10, 15, 1.0; Ore, 10, 15, 0.9
        ],
    },
];

pub fn zone(id: &str) -> Option<&'static Zone> {
    ZONES.iter().find(|z| z.id == id)
}

pub fn zone_index(id: &str) -> Option<usize> {
    ZONES.iter().position(|z| z.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn fifteen_zones_with_unique_ids() {
        assert_eq!(ZONES.len(), 15);
        let mut ids = HashSet::new();
        for z in ZONES {
            assert!(ids.insert(z.id), "дубль зоны {}", z.id);
        }
    }

    #[test]
    fn each_zone_has_ten_mobs_and_two_bosses() {
        for z in ZONES {
            assert_eq!(z.mobs.len(), 10, "в зоне {} не 10 мобов", z.id);
            assert!(!z.drops.is_empty(), "в зоне {} нет дропа", z.id);
            assert!(!z.boss_drops.is_empty(), "в зоне {} нет дропа боссов", z.id);
            assert!(!z.boss.name.is_empty() && !z.boss_rare.name.is_empty());
            assert!(z.boss_rare.egg_chance > z.boss.egg_chance);
            assert!(z.boss_rare.hp_mul > z.boss.hp_mul);
            for m in z.mobs {
                assert!(!m.name.is_empty());
                assert!(m.level_offset <= 6);
            }
        }
    }

    #[test]
    fn levels_are_monotonic() {
        let mut prev = 0;
        for z in ZONES {
            assert!(z.req_level >= prev, "зоны идут не по возрастанию");
            prev = z.req_level;
        }
    }

    #[test]
    fn zone_elements_cover_all() {
        let mut seen = HashSet::new();
        for z in ZONES {
            seen.insert(z.element);
        }
        assert!(!seen.is_empty());
        for e in Element::ALL {
            assert!(
                ZONES
                    .iter()
                    .any(|z| z.element == e || z.mobs.iter().any(|m| m.element == e)),
                "стихия {} не встречается ни в одной зоне",
                e.name()
            );
        }
    }
}

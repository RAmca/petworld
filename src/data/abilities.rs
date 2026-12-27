//! Боевые способности.
//!
//! У каждой стихии своя пятёрка приёмов: базовый (с 1 уровня), тактический
//! (с 10), мощный (с 20) и ультимативный (с 34, только в прайм-форме).
//! Плюс отдельный приём «ненависти», который открывается в тёмной ветке эволюции.

use crate::element::Element;

#[derive(Clone, Copy, Debug)]
pub enum Effect {
    /// Обычный урон.
    Damage { power: i32 },
    /// Несколько быстрых ударов.
    Multi { power: i32, hits: u8 },
    /// Урон и лечение себе на часть нанесённого.
    Drain { power: i32 },
    /// Лечение себя (или активного союзника).
    Heal { power: i32 },
    /// Лечение всей группы.
    HealAll { power: i32 },
    /// Усиление атаки на время.
    BuffAtk { pct: i32, turns: u8 },
    /// Усиление защиты на время.
    BuffDef { pct: i32, turns: u8 },
    /// Ослабление защиты врага.
    DebuffDef { pct: i32, turns: u8 },
    /// Ослабление атаки врага.
    DebuffAtk { pct: i32, turns: u8 },
    /// Яд: урон в конце хода.
    Poison { power: i32, turns: u8 },
    /// Шанс оглушения (в процентах).
    Stun { chance: f32 },
    /// Восстановление энергии.
    Energy { amount: i32 },
}

#[derive(Clone, Copy, Debug)]
pub struct AbilityDef {
    pub id: &'static str,
    pub name: &'static str,
    pub element: Element,
    pub learn_level: u32,
    pub stage_req: u8,
    pub hate_only: bool,
    pub cost: i32,
    pub acc: f32,
    pub effects: &'static [Effect],
    pub desc: &'static str,
    /// Личный приём вида: `None` — стихийный, `Some(idx)` — принадлежит виду.
    pub species: Option<usize>,
}

// --- конструкторы эффектов, чтобы таблица ниже читалась как справочник ---
const fn dmg(power: i32) -> Effect {
    Effect::Damage { power }
}
const fn multi(power: i32, hits: u8) -> Effect {
    Effect::Multi { power, hits }
}
const fn drain(power: i32) -> Effect {
    Effect::Drain { power }
}
const fn heal(power: i32) -> Effect {
    Effect::Heal { power }
}
const fn heal_all(power: i32) -> Effect {
    Effect::HealAll { power }
}
const fn batk(pct: i32, turns: u8) -> Effect {
    Effect::BuffAtk { pct, turns }
}
const fn bdef(pct: i32, turns: u8) -> Effect {
    Effect::BuffDef { pct, turns }
}
const fn ddef(pct: i32, turns: u8) -> Effect {
    Effect::DebuffDef { pct, turns }
}
const fn datk(pct: i32, turns: u8) -> Effect {
    Effect::DebuffAtk { pct, turns }
}
const fn poison(power: i32, turns: u8) -> Effect {
    Effect::Poison { power, turns }
}
const fn stun(chance: f32) -> Effect {
    Effect::Stun { chance }
}
const fn energy(amount: i32) -> Effect {
    Effect::Energy { amount }
}

macro_rules! ability {
    ($id:literal, $name:literal, $el:ident, $lvl:literal, $stage:literal, $cost:literal, $acc:expr,
     [$($eff:expr),* $(,)?], $desc:literal) => {
        AbilityDef {
            id: $id,
            name: $name,
            element: Element::$el,
            learn_level: $lvl,
            stage_req: $stage,
            hate_only: false,
            cost: $cost,
            acc: $acc,
            effects: &[$($eff),*],
            desc: $desc,
            species: None,
        }
    };
}

macro_rules! hate_ability {
    ($id:literal, $name:literal, $el:ident, $cost:literal, $acc:expr,
     [$($eff:expr),* $(,)?], $desc:literal) => {
        AbilityDef {
            id: $id,
            name: $name,
            element: Element::$el,
            learn_level: 0,
            stage_req: 2,
            hate_only: true,
            cost: $cost,
            acc: $acc,
            effects: &[$($eff),*],
            desc: $desc,
            species: None,
        }
    };
}

pub static ABILITIES: &[AbilityDef] = &[
    // ---------------- ОГОНЬ ----------------
    ability!(
        "fire_spark",
        "Искорка",
        Fire,
        1,
        2,
        0,
        0.98,
        [dmg(50)],
        "Классический подпал."
    ),
    ability!(
        "fire_ash",
        "Пепельный след",
        Fire,
        10,
        3,
        10,
        0.95,
        [dmg(35), ddef(20, 3)],
        "Жжёт не только шкуру, но и броню."
    ),
    ability!(
        "fire_wave",
        "Огненный вал",
        Fire,
        20,
        4,
        25,
        0.95,
        [dmg(95), poison(8, 2)],
        "Стена пламени, от которой не убежать."
    ),
    ability!(
        "fire_inferno",
        "Инферно",
        Fire,
        34,
        5,
        42,
        0.90,
        [dmg(128), poison(10, 3)],
        "Прайм-форма выжигает само поле боя."
    ),
    hate_ability!(
        "fire_hate",
        "Пламя Ненависти",
        Fire,
        8,
        0.92,
        [dmg(112), poison(10, 2)],
        "Огонь, которым двигает злоба, а не любовь."
    ),
    // ---------------- ВОДА ----------------
    ability!(
        "water_orb",
        "Водяной шар",
        Water,
        1,
        2,
        0,
        0.98,
        [dmg(48)],
        "Просто, мокро, надёжно."
    ),
    ability!(
        "water_tide",
        "Прилив сил",
        Water,
        10,
        3,
        12,
        1.00,
        [heal(30), energy(10)],
        "Вода возвращает силы."
    ),
    ability!(
        "water_tsunami",
        "Цунами",
        Water,
        20,
        4,
        25,
        0.95,
        [dmg(92), datk(20, 2)],
        "Смывает всё, включая уверенность врага."
    ),
    ability!(
        "water_ice",
        "Ледяные оковы",
        Water,
        34,
        5,
        42,
        0.90,
        [dmg(105), stun(40.0)],
        "Замораживает противника по самую макушку."
    ),
    hate_ability!(
        "water_hate",
        "Затопление",
        Water,
        8,
        0.92,
        [dmg(108), datk(25, 2)],
        "Тёмная вода не прощает."
    ),
    // ---------------- ВОЗДУХ ----------------
    ability!(
        "air_gust",
        "Порыв",
        Air,
        1,
        2,
        0,
        0.99,
        [dmg(46)],
        "Быстрый, как сквозняк."
    ),
    ability!(
        "air_whirl",
        "Вихрь",
        Air,
        10,
        3,
        10,
        0.97,
        [multi(28, 3)],
        "Три удара на одном дыхании."
    ),
    ability!(
        "air_tornado",
        "Смерч",
        Air,
        20,
        4,
        25,
        0.95,
        [dmg(90), batk(20, 2)],
        "Поднимает в воздух и его, и боевой дух."
    ),
    ability!(
        "air_rift",
        "Небесный разлом",
        Air,
        34,
        5,
        42,
        0.90,
        [dmg(112), stun(25.0)],
        "Небо на мгновение рвётся пополам."
    ),
    hate_ability!(
        "air_hate",
        "Смрадный вихрь",
        Air,
        8,
        0.92,
        [dmg(105), poison(12, 2)],
        "Ветер приносит только гниль."
    ),
    // ---------------- ЗЕМЛЯ ----------------
    ability!(
        "earth_fist",
        "Каменный кулак",
        Earth,
        1,
        2,
        0,
        0.97,
        [dmg(52)],
        "Медленно, зато больно."
    ),
    ability!(
        "earth_wall",
        "Твердыня",
        Earth,
        10,
        3,
        12,
        1.00,
        [bdef(40, 3)],
        "Земля встаёт на защиту."
    ),
    ability!(
        "earth_collapse",
        "Обвал",
        Earth,
        20,
        4,
        25,
        0.95,
        [dmg(94), ddef(25, 2)],
        "Проблема падает сверху."
    ),
    ability!(
        "earth_quake",
        "Землетрясение",
        Earth,
        34,
        5,
        42,
        0.90,
        [dmg(100), bdef(25, 2)],
        "Дрожит всё — кроме прайм-формы."
    ),
    hate_ability!(
        "earth_hate",
        "Могильник",
        Earth,
        8,
        0.92,
        [dmg(110), ddef(30, 2)],
        "Земля помнит, кого забрала."
    ),
    // ---------------- ЭЛЕКТРИЧЕСТВО ----------------
    ability!(
        "elec_bolt",
        "Разряд",
        Electric,
        1,
        2,
        0,
        0.98,
        [dmg(49)],
        "Коротко и ёмко."
    ),
    ability!(
        "elec_static",
        "Статика",
        Electric,
        10,
        3,
        10,
        0.96,
        [dmg(30), stun(35.0)],
        "Волосы дыбом у обоих."
    ),
    ability!(
        "elec_lightning",
        "Молния",
        Electric,
        20,
        4,
        25,
        0.95,
        [dmg(96), stun(20.0)],
        "С неба в противника."
    ),
    ability!(
        "elec_storm",
        "Гроза",
        Electric,
        34,
        5,
        42,
        0.90,
        [multi(46, 3), stun(15.0)],
        "Три удара, три вспышки."
    ),
    hate_ability!(
        "elec_hate",
        "Короткое замыкание",
        Electric,
        8,
        0.92,
        [dmg(104), stun(30.0)],
        "Собственная ярость бьёт током."
    ),
    // ---------------- СВЕТ ----------------
    ability!(
        "light_ray",
        "Луч",
        Light,
        1,
        2,
        0,
        0.98,
        [dmg(48)],
        "Чистый и прямой."
    ),
    ability!(
        "light_mend",
        "Исцеляющий свет",
        Light,
        10,
        3,
        14,
        1.00,
        [heal(28), heal_all(8)],
        "Свет достаётся всем."
    ),
    ability!(
        "light_spear",
        "Святое копьё",
        Light,
        20,
        4,
        25,
        0.95,
        [dmg(94)],
        "Пробивает тьму насквозь."
    ),
    ability!(
        "light_flash",
        "Солнечная вспышка",
        Light,
        34,
        5,
        42,
        0.90,
        [dmg(106), datk(30, 2)],
        "Ослепляет даже прайм-форму."
    ),
    hate_ability!(
        "light_hate",
        "Выжженный свет",
        Light,
        8,
        0.92,
        [dmg(108), ddef(25, 2)],
        "Свет, от которого хочется спрятаться."
    ),
    // ---------------- ТЬМА ----------------
    ability!(
        "dark_claw",
        "Теневой коготь",
        Dark,
        1,
        2,
        0,
        0.98,
        [dmg(51)],
        "Боль приходит из ниоткуда."
    ),
    ability!(
        "dark_curse",
        "Проклятие",
        Dark,
        10,
        3,
        10,
        0.95,
        [ddef(30, 3), datk(10, 2)],
        "Тьма снимает защиту."
    ),
    ability!(
        "dark_drain",
        "Бездна",
        Dark,
        20,
        4,
        25,
        0.95,
        [drain(70)],
        "Забирает жизнь и отдаёт её хозяину."
    ),
    ability!(
        "dark_bite",
        "Укус тьмы",
        Dark,
        34,
        5,
        42,
        0.90,
        [dmg(108), poison(9, 2)],
        "Страх — тоже яд."
    ),
    hate_ability!(
        "dark_hate",
        "Бездна Отчаяния",
        Dark,
        8,
        0.92,
        [drain(95)],
        "Ненависть питается врагом."
    ),
    // ---------------- ЛЮБОВЬ ----------------
    ability!(
        "love_pulse",
        "Сердечный импульс",
        Love,
        1,
        2,
        0,
        0.98,
        [dmg(47)],
        "Бьёт прямо в сердце."
    ),
    ability!(
        "love_cheer",
        "Ободрение",
        Love,
        10,
        3,
        12,
        1.00,
        [batk(35, 3), heal(10)],
        "Тёплые слова работают лучше кулаков."
    ),
    ability!(
        "love_empire",
        "Империя любви",
        Love,
        20,
        4,
        25,
        0.95,
        [dmg(88), heal(18)],
        "Дарит и забирает одновременно."
    ),
    ability!(
        "love_kiss",
        "Поцелуй",
        Love,
        34,
        5,
        42,
        0.90,
        [dmg(100), datk(35, 3)],
        "После такого сложно собраться."
    ),
    hate_ability!(
        "love_hate",
        "Одержимость",
        Love,
        8,
        0.92,
        [dmg(104), datk(30, 2)],
        "Любовь, доведённая до предела."
    ),
    // ---------------- ПСИХОЛОГИЯ ----------------
    ability!(
        "psy_hit",
        "Мысленный удар",
        Psychic,
        1,
        2,
        0,
        0.98,
        [dmg(50)],
        "Больно даже без касания."
    ),
    ability!(
        "psy_suggest",
        "Внушение",
        Psychic,
        10,
        3,
        12,
        0.90,
        [stun(50.0), datk(15, 2)],
        "Внушает, что воевать не стоит."
    ),
    ability!(
        "psy_storm",
        "Пси-шторм",
        Psychic,
        20,
        4,
        25,
        0.95,
        [dmg(92), poison(10, 2)],
        "Мысли превращаются в туман."
    ),
    ability!(
        "psy_nightmare",
        "Кошмар",
        Psychic,
        34,
        5,
        42,
        0.90,
        [dmg(98), poison(16, 3)],
        "Сон, из которого не выбраться."
    ),
    hate_ability!(
        "psy_hate",
        "Расщепление разума",
        Psychic,
        8,
        0.92,
        [dmg(106), stun(25.0)],
        "Злоба, отшлифованная до мысли."
    ),
    // ---------------- МЕТАЛЛ ----------------
    ability!(
        "metal_bolt",
        "Шестерня",
        Metal,
        1,
        2,
        0,
        0.97,
        [dmg(53)],
        "Тяжело, предсказуемо, эффективно."
    ),
    ability!(
        "metal_plate",
        "Броня",
        Metal,
        10,
        3,
        12,
        1.00,
        [bdef(45, 3)],
        "Слой за слоем."
    ),
    ability!(
        "metal_hammer",
        "Кузнечный молот",
        Metal,
        20,
        4,
        25,
        0.95,
        [dmg(98), ddef(15, 2)],
        "Вбивает защиту в пол."
    ),
    ability!(
        "metal_drill",
        "Сверло",
        Metal,
        34,
        5,
        42,
        0.90,
        [multi(58, 2), ddef(20, 2)],
        "Пробивает всё, включая планы врага."
    ),
    hate_ability!(
        "metal_hate",
        "Ржавые тиски",
        Metal,
        8,
        0.92,
        [dmg(108), poison(12, 2)],
        "Ржавчина — это металл, который ненавидит."
    ),
    // ---------------- ТОКСИЧНОСТЬ ----------------
    ability!(
        "toxic_spit",
        "Плевок",
        Toxic,
        1,
        2,
        0,
        0.97,
        [dmg(44), poison(6, 2)],
        "Мелко, но противно."
    ),
    ability!(
        "toxic_venom",
        "Яд",
        Toxic,
        10,
        3,
        10,
        0.95,
        [poison(18, 4), dmg(20)],
        "Терпеть долго не выйдет."
    ),
    ability!(
        "toxic_acid",
        "Кислота",
        Toxic,
        20,
        4,
        25,
        0.95,
        [dmg(86), ddef(28, 3)],
        "Растворяет броню и уверенность."
    ),
    ability!(
        "toxic_plague",
        "Эпидемия",
        Toxic,
        34,
        5,
        42,
        0.90,
        [dmg(88), poison(20, 4)],
        "Одна капля — и всё поле отравлено."
    ),
    hate_ability!(
        "toxic_hate",
        "Чумная слизь",
        Toxic,
        8,
        0.92,
        [dmg(96), poison(20, 3)],
        "Токсичность в чистом виде."
    ),
    // ---------------- ПРИРОДНОСТЬ ----------------
    ability!(
        "nature_branch",
        "Ветка",
        Nature,
        1,
        2,
        0,
        0.98,
        [dmg(50)],
        "Живая ветка — живой удар."
    ),
    ability!(
        "nature_bloom",
        "Цветение",
        Nature,
        10,
        3,
        12,
        1.00,
        [heal(26), bdef(25, 3)],
        "Расцветает и защищает."
    ),
    ability!(
        "nature_whip",
        "Шипастый хлыст",
        Nature,
        20,
        4,
        25,
        0.95,
        [dmg(94), poison(8, 2)],
        "Колючки остаются в ране."
    ),
    ability!(
        "nature_life",
        "Жизненная сила",
        Nature,
        34,
        5,
        42,
        0.90,
        [drain(85), bdef(20, 2)],
        "Берёт жизнь и тут же пускает её в рост."
    ),
    hate_ability!(
        "nature_hate",
        "Терновый венец",
        Nature,
        8,
        0.92,
        [drain(92), poison(10, 2)],
        "Лес, который перестал быть домом."
    ),
    // ---------------- ЗВУК ----------------
    ability!(
        "sound_click",
        "Щелчок",
        Sound,
        1,
        2,
        0,
        0.98,
        [dmg(46)],
        "Коротко, звонко, обидно."
    ),
    ability!(
        "sound_resonance",
        "Резонанс",
        Sound,
        10,
        3,
        10,
        0.96,
        [dmg(32), ddef(25, 3)],
        "Находит слабину в любой броне."
    ),
    ability!(
        "sound_wave",
        "Звуковая волна",
        Sound,
        20,
        4,
        25,
        0.95,
        [dmg(90), stun(20.0)],
        "Волна, от которой звенит в ушах."
    ),
    ability!(
        "sound_symphony",
        "Симфония разрушения",
        Sound,
        34,
        5,
        42,
        0.90,
        [multi(40, 3), ddef(15, 2)],
        "Финальный аккорд — и тишина."
    ),
    hate_ability!(
        "sound_hate",
        "Вой Пустоты",
        Sound,
        8,
        0.92,
        [dmg(104), stun(25.0)],
        "Звук, который не должен существовать."
    ),
    // ---------------- КРОВЬ ----------------
    ability!(
        "blood_whisper",
        "Кровавый шёпот",
        Blood,
        1,
        2,
        0,
        0.98,
        [dmg(50)],
        "Слушает вены, а не слова."
    ),
    ability!(
        "blood_let",
        "Кровопускание",
        Blood,
        10,
        3,
        10,
        0.95,
        [dmg(34), poison(14, 3)],
        "Рана не закроется сама."
    ),
    ability!(
        "blood_harvest",
        "Алая жатва",
        Blood,
        20,
        4,
        25,
        0.95,
        [drain(72)],
        "Забирает жизнь и не извиняется."
    ),
    ability!(
        "blood_tide",
        "Багровый прилив",
        Blood,
        34,
        5,
        42,
        0.90,
        [dmg(96), datk(25, 3)],
        "Ярость, разлитая по венам."
    ),
    hate_ability!(
        "blood_hate",
        "Кровавая Клятва",
        Blood,
        8,
        0.92,
        [drain(95)],
        "Обещание, скреплённое кровью."
    ),
    // ---------------- ЛЁД ----------------
    ability!(
        "ice_needle",
        "Ледяная игла",
        Ice,
        1,
        2,
        0,
        0.98,
        [dmg(50)],
        "Тонко, холодно, точно."
    ),
    ability!(
        "ice_frost",
        "Иней",
        Ice,
        10,
        3,
        10,
        0.96,
        [dmg(30), ddef(25, 3)],
        "Броня трескается от холода."
    ),
    ability!(
        "ice_storm",
        "Метель",
        Ice,
        20,
        4,
        25,
        0.95,
        [multi(32, 3)],
        "Три ледяных удара подряд."
    ),
    ability!(
        "ice_zero",
        "Абсолютный ноль",
        Ice,
        34,
        5,
        42,
        0.90,
        [dmg(100), stun(35.0)],
        "Движение останавливается само."
    ),
    hate_ability!(
        "ice_hate",
        "Вечная Мерзлота",
        Ice,
        8,
        0.92,
        [dmg(102), ddef(30, 2)],
        "Холод, которому нет конца."
    ),
    // ---------------- ПУСТОТА ----------------
    ability!(
        "void_prick",
        "Пустотный укол",
        Void,
        1,
        2,
        0,
        0.98,
        [dmg(52)],
        "Больно даже без причины."
    ),
    ability!(
        "void_tear",
        "Разрыв",
        Void,
        10,
        3,
        10,
        0.95,
        [dmg(34), ddef(28, 3)],
        "Ткань мира трещит по швам."
    ),
    ability!(
        "void_hole",
        "Червоточина",
        Void,
        20,
        4,
        25,
        0.95,
        [drain(74)],
        "Забирает жизнь в никуда."
    ),
    ability!(
        "void_nothing",
        "Абсолютное ничто",
        Void,
        34,
        5,
        42,
        0.90,
        [dmg(112), poison(8, 2)],
        "После него не остаётся даже памяти."
    ),
    hate_ability!(
        "void_hate",
        "Пожирание",
        Void,
        8,
        0.92,
        [drain(96)],
        "Пустота всегда голодна."
    ),
    // ---------------- ХАОС ----------------
    ability!(
        "chaos_poke",
        "Случайный удар",
        Chaos,
        1,
        2,
        0,
        0.98,
        [dmg(51)],
        "Куда придётся — но больно."
    ),
    ability!(
        "chaos_warp",
        "Искажение",
        Chaos,
        10,
        3,
        10,
        0.95,
        [dmg(30), datk(28, 3)],
        "Противник забывает, как драться."
    ),
    ability!(
        "chaos_burst",
        "Взрыв хаоса",
        Chaos,
        20,
        4,
        25,
        0.95,
        [multi(34, 3)],
        "Три удара в трёх разных направлениях."
    ),
    ability!(
        "chaos_total",
        "Полный хаос",
        Chaos,
        34,
        5,
        42,
        0.90,
        [dmg(98), stun(30.0)],
        "Никто не знает, что будет дальше."
    ),
    hate_ability!(
        "chaos_hate",
        "Разрыв Реальности",
        Chaos,
        8,
        0.92,
        [dmg(108), datk(25, 2)],
        "Мир трещит вместе с ненавистью."
    ),
    // ---------------- ЗВЁЗДЫ ----------------
    ability!(
        "star_dust",
        "Звёздная пыль",
        Star,
        1,
        2,
        0,
        0.98,
        [dmg(50)],
        "Мелкие искры, большие проблемы."
    ),
    ability!(
        "star_gravity",
        "Гравитация",
        Star,
        10,
        3,
        10,
        0.95,
        [dmg(32), ddef(25, 3)],
        "Тяжело даже дышать."
    ),
    ability!(
        "star_meteor",
        "Метеор",
        Star,
        20,
        4,
        25,
        0.95,
        [dmg(94), datk(20, 2)],
        "Падает с неба и не извиняется."
    ),
    ability!(
        "star_nova",
        "Сверхновая",
        Star,
        34,
        5,
        42,
        0.90,
        [dmg(110), stun(25.0)],
        "Вспышка, которую видно из другой галактики."
    ),
    hate_ability!(
        "star_hate",
        "Чёрная звезда",
        Star,
        8,
        0.92,
        [drain(92), ddef(20, 2)],
        "Свет не выходит из-под её горизонта."
    ),
    // ---------------- ВРЕМЯ ----------------
    ability!(
        "time_tick",
        "Тик-так",
        Time,
        1,
        2,
        0,
        0.98,
        [dmg(49)],
        "Секунды уходят вместе с жизнью."
    ),
    ability!(
        "time_slow",
        "Замедление",
        Time,
        10,
        3,
        10,
        0.96,
        [dmg(28), datk(30, 3)],
        "Мир движется, а противник — нет."
    ),
    ability!(
        "time_glass",
        "Песочные часы",
        Time,
        20,
        4,
        25,
        0.95,
        [dmg(40), poison(18, 4)],
        "Время вытекает и уносит силы."
    ),
    ability!(
        "time_stop",
        "Остановка времени",
        Time,
        34,
        5,
        42,
        0.90,
        [dmg(96), stun(45.0)],
        "Один удар — и мир замер."
    ),
    hate_ability!(
        "time_hate",
        "Временная петля",
        Time,
        8,
        0.92,
        [drain(88), ddef(25, 3)],
        "Пока держится злоба, время не лечит."
    ),
    // ---------------- СОН ----------------
    ability!(
        "dream_pollen",
        "Сонная пыльца",
        Dream,
        1,
        2,
        0,
        0.98,
        [dmg(47), poison(6, 2)],
        "Дышится сладко, просыпается сложно."
    ),
    ability!(
        "dream_lull",
        "Колыбельная",
        Dream,
        10,
        3,
        12,
        1.00,
        [heal(28), datk(15, 2)],
        "Убаюкивает и лечит."
    ),
    ability!(
        "dream_nightmare",
        "Кошмар",
        Dream,
        20,
        4,
        25,
        0.95,
        [dmg(90), poison(14, 3)],
        "Сон, из которого хочется вырваться."
    ),
    ability!(
        "dream_sweet",
        "Сладкий сон",
        Dream,
        34,
        5,
        42,
        0.90,
        [drain(84), heal_all(10)],
        "Забирает сон врага и отдаёт своим."
    ),
    hate_ability!(
        "dream_hate",
        "Вечный кошмар",
        Dream,
        8,
        0.92,
        [dmg(100), poison(18, 3)],
        "Кошмар, из которого нет выхода."
    ),
];

/// Найти описание способности по id.
pub fn ability(id: &str) -> Option<&'static AbilityDef> {
    ABILITIES
        .iter()
        .find(|a| a.id == id)
        .or_else(|| crate::data::own::find_own(id))
}

/// Индекс способности в таблице (используется для быстрых ссылок).
pub fn ability_index(id: &str) -> Option<usize> {
    ABILITIES
        .iter()
        .position(|a| a.id == id)
        .or_else(|| {
            let base = ABILITIES.len();
            crate::data::own::all_own()
                .iter()
                .position(|a| a.id == id)
                .map(|i| base + i)
        })
}

/// Все обычные способности стихии.
pub fn species_abilities(element: Element) -> Vec<&'static AbilityDef> {
    ABILITIES
        .iter()
        .filter(|a| a.element == element && !a.hate_only)
        .collect()
}

/// Приём ненависти для стихии.
pub fn hate_ability_for(element: Element) -> Option<&'static AbilityDef> {
    ABILITIES
        .iter()
        .find(|a| a.element == element && a.hate_only)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_unique_and_resolvable() {
        let mut seen = HashSet::new();
        for a in ABILITIES {
            assert!(seen.insert(a.id), "дубликат id: {}", a.id);
            assert!(ability_index(a.id).is_some());
            assert_eq!(ability(a.id).unwrap().name, a.name);
        }
    }

    #[test]
    fn every_element_has_full_kit() {
        for e in Element::ALL {
            let normal = species_abilities(e);
            assert_eq!(
                normal.len(),
                4,
                "у {} должно быть 4 обычных приёма",
                e.name()
            );
            let levels: Vec<u32> = normal.iter().map(|a| a.learn_level).collect();
            assert!(levels.contains(&1) && levels.contains(&34));
            assert!(
                hate_ability_for(e).is_some(),
                "нет приёма ненависти для {}",
                e.name()
            );
        }
    }

    #[test]
    fn abilities_have_effects() {
        for a in ABILITIES {
            assert!(!a.effects.is_empty(), "{} без эффектов", a.id);
            assert!(a.cost >= 0 && a.cost <= 100);
            assert!(a.acc > 0.0 && a.acc <= 1.0);
            assert_eq!(a.element, ABILITIES[ability_index(a.id).unwrap()].element);
        }
    }
}

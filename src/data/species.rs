//! Виды питомцев: 51 существо на пятнадцать стихий.
//!
//! Редкость вида — это его собственная редкость, а не редкость яйца.
//! Легендарные виды (шесть штук) на последней эволюции могут выбрать
//! «светлую ветку» и сменить стихию прайм-формы.

use crate::element::Element;
use crate::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub const ALL: [Rarity; 4] = [
        Rarity::Common,
        Rarity::Rare,
        Rarity::Epic,
        Rarity::Legendary,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Rarity::Common => "обычный",
            Rarity::Rare => "редкий",
            Rarity::Epic => "эпический",
            Rarity::Legendary => "легендарный",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Rarity::Common => "common",
            Rarity::Rare => "rare",
            Rarity::Epic => "epic",
            Rarity::Legendary => "legendary",
        }
    }

    pub fn parse(s: &str) -> Option<Rarity> {
        Rarity::ALL.into_iter().find(|r| r.key() == s)
    }

    pub fn color(self) -> &'static str {
        match self {
            Rarity::Common => "\x1b[38;5;250m",
            Rarity::Rare => "\x1b[38;5;75m",
            Rarity::Epic => "\x1b[38;5;141m",
            Rarity::Legendary => "\x1b[38;5;220m",
        }
    }

    /// Название яйца данной градации.
    pub fn egg_name(self) -> &'static str {
        match self {
            Rarity::Common => "Обычное яйцо",
            Rarity::Rare => "Редкое яйцо",
            Rarity::Epic => "Древнее яйцо",
            Rarity::Legendary => "Звёздное яйцо",
        }
    }

    /// Сколько минут яйцо высиживается.
    pub fn hatch_minutes(self) -> u64 {
        match self {
            Rarity::Common => 30,
            Rarity::Rare => 90,
            Rarity::Epic => 180,
            Rarity::Legendary => 360,
        }
    }

    /// Верхняя граница индивидуальных значений (IV) при вылуплении.
    pub fn iv_cap(self) -> u8 {
        match self {
            Rarity::Common => 4,
            Rarity::Rare => 6,
            Rarity::Epic => 8,
            Rarity::Legendary => 10,
        }
    }

    /// Базовый вес вида этой редкости в «дикой» лотерее.
    pub fn species_weight(self) -> f32 {
        match self {
            Rarity::Common => 100.0,
            Rarity::Rare => 34.0,
            Rarity::Epic => 9.0,
            Rarity::Legendary => 1.8,
        }
    }

    /// Насколько градация яйца смещает шансы к редким видам.
    pub fn grade_bonus(self, species: Rarity) -> f32 {
        match (self, species) {
            (Rarity::Common, Rarity::Common) => 1.0,
            (Rarity::Common, Rarity::Rare) => 0.55,
            (Rarity::Common, Rarity::Epic) => 0.25,
            (Rarity::Common, Rarity::Legendary) => 0.08,
            (Rarity::Rare, Rarity::Common) => 1.0,
            (Rarity::Rare, Rarity::Rare) => 1.5,
            (Rarity::Rare, Rarity::Epic) => 1.0,
            (Rarity::Rare, Rarity::Legendary) => 0.5,
            (Rarity::Epic, Rarity::Common) => 1.0,
            (Rarity::Epic, Rarity::Rare) => 2.4,
            (Rarity::Epic, Rarity::Epic) => 3.2,
            (Rarity::Epic, Rarity::Legendary) => 3.0,
            (Rarity::Legendary, Rarity::Common) => 1.0,
            (Rarity::Legendary, Rarity::Rare) => 3.2,
            (Rarity::Legendary, Rarity::Epic) => 7.0,
            (Rarity::Legendary, Rarity::Legendary) => 16.0,
        }
    }

    /// Ставка яйца: градация, которая выпадает из гачи и магазина.
    pub fn as_egg_grade(self) -> Rarity {
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Archetype {
    Balanced,
    Tank,
    Striker,
    Speed,
    Mage,
}

impl Archetype {
    /// (ХП, АТК, ЗАЩ, СКОРОСТЬ)
    pub fn mult(self) -> (f32, f32, f32, f32) {
        match self {
            Archetype::Balanced => (1.0, 1.0, 1.0, 1.0),
            Archetype::Tank => (1.26, 0.84, 1.30, 0.80),
            Archetype::Striker => (0.90, 1.26, 0.84, 1.10),
            Archetype::Speed => (0.84, 1.00, 0.84, 1.36),
            Archetype::Mage => (0.90, 1.22, 0.90, 1.00),
        }
    }
}

pub struct Species {
    pub id: &'static str,
    pub element: Element,
    pub rarity: Rarity,
    pub archetype: Archetype,
    /// Имена стадий 2..=5 (младенец, подросток, рассвет сил, прайм-форма).
    pub names: [&'static str; 4],
    /// Имена тёмной ветки для стадий 3..=5.
    pub hate_names: [&'static str; 3],
    /// Светлые ветки для прайм-формы (только у легендарных).
    pub branches: &'static [Element],
    pub blurb: &'static str,
}

impl Species {
    pub fn name(&self, stage: u8, hate: bool) -> &'static str {
        match (stage, hate) {
            (2, _) => self.names[0],
            (3, false) => self.names[1],
            (3, true) => self.hate_names[0],
            (4, false) => self.names[2],
            (4, true) => self.hate_names[1],
            (5, false) => self.names[3],
            (5, true) => self.hate_names[2],
            _ => "Неизвестно",
        }
    }

    pub fn base_hp(&self) -> i32 {
        let base = match self.rarity {
            Rarity::Common => 195.0,
            Rarity::Rare => 207.0,
            Rarity::Epic => 220.0,
            Rarity::Legendary => 240.0,
        };
        (base * self.archetype.mult().0).round() as i32
    }

    pub fn base_atk(&self) -> i32 {
        let base = match self.rarity {
            Rarity::Common => 47.0,
            Rarity::Rare => 51.0,
            Rarity::Epic => 55.0,
            Rarity::Legendary => 59.0,
        };
        (base * self.archetype.mult().1).round() as i32
    }

    pub fn base_def(&self) -> i32 {
        let base = match self.rarity {
            Rarity::Common => 43.0,
            Rarity::Rare => 47.0,
            Rarity::Epic => 50.0,
            Rarity::Legendary => 54.0,
        };
        (base * self.archetype.mult().2).round() as i32
    }

    pub fn base_spd(&self) -> i32 {
        let base = match self.rarity {
            Rarity::Common => 45.0,
            Rarity::Rare => 49.0,
            Rarity::Epic => 52.0,
            Rarity::Legendary => 55.0,
        };
        (base * self.archetype.mult().3).round() as i32
    }

    pub fn has_branches(&self) -> bool {
        !self.branches.is_empty()
    }
}

macro_rules! species {
    ($id:literal, $el:ident, $rar:ident, $arch:ident,
     [$n2:literal, $n3:literal, $n4:literal, $n5:literal],
     [$h3:literal, $h4:literal, $h5:literal],
     [$($br:ident),*],
     $blurb:literal) => {
        Species {
            id: $id,
            element: Element::$el,
            rarity: Rarity::$rar,
            archetype: Archetype::$arch,
            names: [$n2, $n3, $n4, $n5],
            hate_names: [$h3, $h4, $h5],
            branches: &[$(Element::$br),*],
            blurb: $blurb,
        }
    };
}

pub static SPECIES: &[Species] = &[
    // ------------------------------------------------------------------ ОГОНЬ
    species!(
        "fire_ember",
        Fire,
        Common,
        Balanced,
        ["Искорка", "Уголёк", "Пламехвост", "Инфернальный Пламехвост"],
        ["Тлеющий", "Пепельный", "Головня Ненависти"],
        [],
        "Горячий характер с рождения. Любит есть и греться на солнце."
    ),
    species!(
        "fire_candle",
        Fire,
        Rare,
        Mage,
        ["Свечка", "Фитилёк", "Костровой", "Костровой Владыка"],
        ["Потухший", "Чадеющий", "Чёрная Свеча"],
        [],
        "Копит огонь в тишине и вспыхивает в нужный момент."
    ),
    species!(
        "fire_smoke",
        Fire,
        Epic,
        Speed,
        ["Дымок", "Дымовик", "Огнедым", "Дымный Феникс"],
        ["Угар", "Гарь", "Пепельный Феникс"],
        [],
        "Быстрый, ускользающий, пахнет костром и приключениями."
    ),
    species!(
        "fire_sala",
        Fire,
        Common,
        Tank,
        [
            "Саламандрёнок",
            "Огневик",
            "Саламандр",
            "Саламандр-Хранитель"
        ],
        ["Копоть", "Жаровня", "Тлеющий Хранитель"],
        [],
        "Живёт в углях и совершенно не боится горячего."
    ),
    // ------------------------------------------------------------------- ВОДА
    species!(
        "water_drop",
        Water,
        Common,
        Balanced,
        ["Капля", "Ручеёк", "Волнорез", "Цунамидух"],
        ["Стоячая лужа", "Мутный", "Трясина"],
        [],
        "Спокойный и выносливый. Чистая вода — его лучший друг."
    ),
    species!(
        "water_frog",
        Water,
        Rare,
        Tank,
        ["Головастик", "Лягушонок", "Жабий Король", "Король Топей"],
        ["Слизистый", "Болотный", "Трясинный Король"],
        [],
        "Сидит в камышах и смотрит на мир с царственным спокойствием."
    ),
    species!(
        "water_spring",
        Water,
        Common,
        Speed,
        ["Струйка", "Фонтанчик", "Водоворот", "Водоворот Бездны"],
        ["Заиленный", "Затяжной", "Воронка"],
        [],
        "Любит брызгаться и удирать от любых неприятностей."
    ),
    species!(
        "water_boil",
        Water,
        Epic,
        Mage,
        ["Пузырик", "Пузырь", "Кипятильник", "Кипящий Левиафан"],
        ["Кипяток", "Ошпаренный", "Левиафан Пара"],
        [],
        "В его глубинах всегда что-то кипит — желательно с приправами."
    ),
    // ---------------------------------------------------------------- ВОЗДУХ
    species!(
        "air_wind",
        Air,
        Common,
        Speed,
        ["Ветерок", "Смерчек", "Небоход", "Аэрофантом"],
        ["Сквозняк", "Душный", "Удушитель"],
        [],
        "Непоседа, который не может усидеть на месте дольше минуты."
    ),
    species!(
        "air_feather",
        Air,
        Rare,
        Speed,
        ["Пушинка", "Перо", "Парящий", "Небесный Странник"],
        ["Выдранный", "Падающий", "Странник Бурь"],
        [],
        "Мечтает улететь за горизонт и однажды вернуться с историей."
    ),
    species!(
        "air_whistle",
        Air,
        Common,
        Striker,
        ["Вихрик", "Трубач Ветров", "Ветробой", "Ветробой-Губитель"],
        ["Свистун", "Скрипун", "Сквозной Убийца"],
        [],
        "Свистит так, что у соседей пропадают шапки."
    ),
    species!(
        "air_hurricane",
        Air,
        Rare,
        Mage,
        ["Ветрун", "Ветродуй", "Смерч-Хан", "Ураганный Хан"],
        ["Пыльный", "Шквальный", "Хан Бурь"],
        [],
        "Внутри него живёт маленький ураган, который хочет стать большим."
    ),
    // ---------------------------------------------------------------- ЗЕМЛЯ
    species!(
        "earth_rock",
        Earth,
        Common,
        Balanced,
        ["Камешек", "Глыбка", "Горыныч", "Гео-колосс"],
        ["Щебень", "Мёртвая порода", "Могильщик"],
        [],
        "Неторопливый, надёжный, обожает минералы."
    ),
    species!(
        "earth_root",
        Earth,
        Epic,
        Tank,
        ["Корень", "Корневик", "Доломит", "Твердыня Мира"],
        ["Гнилокорень", "Трещина", "Развалина"],
        [],
        "Держит на себе половину леса и не жалуется."
    ),
    species!(
        "earth_sand",
        Earth,
        Rare,
        Speed,
        ["Песчинка", "Барханчик", "Дюнный", "Дюнный Хан"],
        ["Пыль", "Зыбучий", "Песчаная Смерть"],
        [],
        "Бежит быстрее ветра и заносит песком всё, что не успело убежать."
    ),
    species!(
        "earth_pebble",
        Earth,
        Common,
        Tank,
        ["Кремнёк", "Кремний", "Алмазик", "Алмазный Голем"],
        ["Крошка", "Скол", "Стеклянный Идол"],
        [],
        "Твёрдый снаружи и мягкий внутри — но об этом мало кто знает."
    ),
    // --------------------------------------------------------- ЭЛЕКТРИЧЕСТВО
    species!(
        "elec_spark",
        Electric,
        Rare,
        Balanced,
        ["Искрун", "Вольтёнок", "Грозовец", "Электрофантом"],
        ["Короткое", "Разряд-мучитель", "Чёрная гроза"],
        [],
        "Держит заряд в хвосте и очень не любит сырость."
    ),
    species!(
        "elec_battery",
        Electric,
        Epic,
        Mage,
        ["Батарейка", "Аккумулятор", "Катушка", "Тесла-Оракул"],
        ["Разряженный", "Плавитель", "Тесла-Тиран"],
        [],
        "Просчитывает всё на три хода вперёд. Иногда перегорает."
    ),
    species!(
        "elec_thunder",
        Electric,
        Common,
        Striker,
        ["Молниюша", "Разрядец", "Громобой", "Громобой-Разрушитель"],
        ["Скачок", "Дребезг", "Громовой Палач"],
        [],
        "Бьёт первым и потом долго извиняется."
    ),
    species!(
        "elec_gremlin",
        Electric,
        Common,
        Speed,
        ["Вольтик", "Искровод", "Токарь", "Громовой Токарь"],
        ["Замыкание", "Проводной", "Электрический Маньяк"],
        [],
        "Проскакивает по проводам и подслушивает разговоры."
    ),
    // ------------------------------------------------------------------ СВЕТ
    species!(
        "light_lamp",
        Light,
        Rare,
        Balanced,
        ["Светлячок", "Лучик", "Сиятель", "Люминарх"],
        ["Меркнущий", "Отблеск", "Слепящий Тиран"],
        [],
        "Согревает всех вокруг, но чужой ярлык терпеть не станет."
    ),
    species!(
        "light_sun",
        Light,
        Legendary,
        Mage,
        ["Зайчик", "Блик", "Солнцелик", "Аврора"],
        ["Затменный", "Слепой", "Погасшее Солнце"],
        [Love, Nature],
        "Солнечный зайчик, который однажды решил стать солнцем."
    ),
    species!(
        "light_lamp2",
        Light,
        Epic,
        Mage,
        [
            "Лампадка",
            "Огонёк Надежды",
            "Хранитель Света",
            "Светоносный"
        ],
        ["Коптилка", "Мерцающий", "Свет, Который Жжёт"],
        [],
        "Светит даже в самые безнадёжные ночи — иногда в ущерб себе."
    ),
    // ------------------------------------------------------------------- ТЬМА
    species!(
        "dark_shade",
        Dark,
        Rare,
        Balanced,
        ["Тенёк", "Сумрак", "Тенепряд", "Умбралорд"],
        ["Бестень", "Пожиратель", "Абсолютная Тьма"],
        [],
        "Молчаливый и скрытный. Хорошо видит в темноте и обожает ночь."
    ),
    species!(
        "dark_moon",
        Dark,
        Legendary,
        Mage,
        ["Ночка", "Ночничок", "Лунатик", "Владыка Полнолуния"],
        ["Бессонный", "Лунный Плакальщик", "Тот, Кто Съел Луну"],
        [Psychic, Blood],
        "Появляется только в полнолуние и уводит сны за собой."
    ),
    species!(
        "dark_eater",
        Dark,
        Epic,
        Striker,
        ["Мрак", "Мрачок", "Тенеглот", "Пожиратель Теней"],
        ["Прожорливый", "Пустотный", "Ненасытная Мгла"],
        [],
        "Ест чужие тени и растёт. Иногда слишком быстро."
    ),
    // ----------------------------------------------------------------- ЛЮБОВЬ
    species!(
        "love_heart",
        Love,
        Rare,
        Balanced,
        ["Сердечко", "Амурчик", "Сердцеед", "Аморант"],
        ["Ревнивец", "Одержимый", "Тираническая Любовь"],
        [],
        "Привязчивый до невозможного. Требует внимания каждый день."
    ),
    species!(
        "love_queen",
        Love,
        Epic,
        Mage,
        ["Пупсик", "Милашка", "Обнимашка", "Королева Сердец"],
        ["Прилипчивый", "Удушающий", "Королева Ревности"],
        [],
        "Обнимает так, что выбраться уже не получится."
    ),
    species!(
        "love_eternal",
        Love,
        Legendary,
        Tank,
        ["Стрелочка", "Купидончик", "Любвеобил", "Вечная Любовь"],
        ["Разбитый", "Пепел Любви", "Вечная Обида"],
        [Light, Nature],
        "Существует столько, сколько существует любовь. То есть всегда."
    ),
    // ------------------------------------------------------------- ПСИХОЛОГИЯ
    species!(
        "psy_mind",
        Psychic,
        Rare,
        Balanced,
        ["Мыслёнок", "Эмпат", "Менталист", "Пси-Оракул"],
        ["Тёмный Логик", "Кошмаровед", "Пожиратель Разума"],
        [],
        "Понимает тебя до того, как ты это понял сам. Иногда это утомляет."
    ),
    species!(
        "psy_titan",
        Psychic,
        Epic,
        Striker,
        ["Думка", "Мыслишка", "Гипнотик", "Пси-Титан"],
        ["Навязчивый", "Сломанный", "Титан Мыслей"],
        [],
        "Думает громко. Очень громко."
    ),
    species!(
        "psy_dream",
        Psychic,
        Legendary,
        Mage,
        ["Сонька", "Сновидец", "Кошмарик", "Владыка Снов"],
        ["Бессонница", "Кошмар", "Тот, Кто Снится"],
        [Dark, Light],
        "Живёт в чужом сне и очень обижается, когда его будят."
    ),
    // ----------------------------------------------------------------- МЕТАЛЛ
    species!(
        "metal_gear",
        Metal,
        Rare,
        Tank,
        ["Гайчонок", "Механ", "Стальной Клык", "Титан-Кузнец"],
        ["Ржавчик", "Лом", "Коррозия"],
        [],
        "Спокойный, обстоятельный. Ценит порядок и смазку."
    ),
    species!(
        "metal_mech",
        Metal,
        Common,
        Balanced,
        ["Шпунтик", "Болтик", "Шестерёнка", "Механоид"],
        ["Заклиненный", "Дребезжащий", "Металлолом"],
        [],
        "Собран из того, что было под рукой, и гордится этим."
    ),
    species!(
        "metal_armor",
        Metal,
        Epic,
        Tank,
        ["Жестянка", "Жестянщик", "Клепальщик", "Бронеход"],
        ["Пробитый", "Ржавый", "Броня Без Хозяина"],
        [],
        "Толстая броня, тонкая душа. Не спрашивайте про вмятины."
    ),
    // ------------------------------------------------------------ ТОКСИЧНОСТЬ
    species!(
        "toxic_slime",
        Toxic,
        Rare,
        Balanced,
        ["Слизняк", "Токсик", "Ядохлёст", "Морбус"],
        ["Гнойка", "Зловон", "Чумной Венец"],
        [],
        "Пачкает всё, к чему прикасается, но обожает грязные лужи."
    ),
    species!(
        "toxic_plague",
        Toxic,
        Common,
        Striker,
        ["Плесенька", "Плесневик", "Гнильчик", "Чумной Владыка"],
        ["Спорочка", "Плесневой", "Чума"],
        [],
        "Растёт во влажных углах и мечтает о большой эпидемии."
    ),
    species!(
        "toxic_king",
        Toxic,
        Epic,
        Mage,
        ["Пиявка", "Пиявочка", "Ядозуб", "Царь Токсинов"],
        ["Присос", "Ядовитый", "Царь Ядов"],
        [],
        "Собирает яды со всего мира и сортирует их по оттенку."
    ),
    // ------------------------------------------------------------ ПРИРОДНОСТЬ
    species!(
        "nature_sprout",
        Nature,
        Legendary,
        Balanced,
        ["Росток", "Побег", "Дубравик", "Лесной Владыка"],
        ["Гниль", "Терновник", "Мёртвый Лес"],
        [Light, Love],
        "Последний хранитель зелёного мира. Встречается крайне редко."
    ),
    species!(
        "nature_oak",
        Nature,
        Common,
        Tank,
        ["Жёлудь", "Дубок", "Лесовик", "Древень"],
        ["Трухлявый", "Коряжка", "Сухостой"],
        [],
        "Растёт очень медленно и очень не любит топоры."
    ),
    species!(
        "nature_harvest",
        Nature,
        Rare,
        Mage,
        ["Травинка", "Колосок", "Хлебный Дух", "Дух Урожая"],
        ["Пырей", "Сорняк", "Голодная Пашня"],
        [],
        "Пахнет хлебом и летом. Кормит всех, кто рядом."
    ),
    species!(
        "nature_seed",
        Nature,
        Common,
        Speed,
        ["Семечко", "Проросток", "Лесной Дух", "Дух Чащи"],
        ["Спорыш", "Колючка", "Чащобный Мрак"],
        [],
        "Прячется в траве и прыгает на головы прохожих."
    ),
    // -------------------------------------------------------------------- ЗВУК
    species!(
        "sound_squeak",
        Sound,
        Common,
        Balanced,
        ["Писк", "Пискун", "Звонкоголос", "Звонкий Хор"],
        ["Скрежет", "Визг", "Какофония"],
        [],
        "Пищит так, что дребезжат окна. Очень этим гордится."
    ),
    species!(
        "sound_trumpet",
        Sound,
        Rare,
        Striker,
        ["Дудочка", "Свистулька", "Горнист", "Трубач Апокалипсиса"],
        ["Хрип", "Глухой", "Трубач Мора"],
        [],
        "Одна нота — и армия идёт в бой. Или в бегство."
    ),
    species!(
        "sound_echo",
        Sound,
        Epic,
        Mage,
        ["Эхо", "Эхолёт", "Резонатор", "Абсолютный Резонанс"],
        ["Отголосок", "Реверберация", "Резонансный Тиран"],
        [],
        "Повторяет за миром всё, включая то, что лучше было бы забыть."
    ),
    // ------------------------------------------------------------------- КРОВЬ
    species!(
        "blood_drop",
        Blood,
        Common,
        Speed,
        ["Капелька", "Кровинка", "Кровопуск", "Алый Прилив"],
        ["Капилляр", "Сгусток", "Лужа"],
        [],
        "Маленькая, быстрая и слишком любопытная для собственной безопасности."
    ),
    species!(
        "blood_lord",
        Blood,
        Rare,
        Tank,
        ["Сгустик", "Кровосос", "Венозный", "Багровый Владыка"],
        ["Вампирчик", "Жаждущий", "Багровый Тиран"],
        [],
        "Пьёт не кровь, а внимание. Но выглядит всё равно тревожно."
    ),
    species!(
        "blood_first",
        Blood,
        Legendary,
        Striker,
        ["Алый", "Багрянец", "Кровожад", "Первый Кровопийца"],
        ["Обескровленный", "Кровавая Тень", "Вечный Голод"],
        [Dark, Fire],
        "Первый, кто понял, что жизнь можно брать силой. Остальные повторили."
    ),
    // --------------------------------------------------------------------- ЛЁД
    species!(
        "ice_shard",
        Ice,
        Common,
        Speed,
        ["Льдинка", "Ледышка", "Морозко", "Вечный Холод"],
        ["Тающий", "Треснувший", "Слякоть"],
        [],
        "Осколок древнего ледника, который очень хочет домой."
    ),
    species!(
        "ice_snowman",
        Ice,
        Rare,
        Tank,
        ["Снежок", "Снеговичок", "Метельник", "Ледяной Колосс"],
        ["Грязный Снег", "Наледь", "Снежная Тварь"],
        [],
        "Слеплен из снега и упрямства. Не тает даже весной."
    ),
    species!(
        "ice_zero",
        Ice,
        Epic,
        Mage,
        ["Иголочка", "Сосулька", "Гололёд", "Абсолютный Ноль"],
        ["Скол", "Морозный", "Вечная Зима"],
        [],
        "Вокруг него всегда холодно — даже чувствам."
    ),
];

pub fn species(id: &str) -> Option<&'static Species> {
    SPECIES.iter().find(|s| s.id == id)
}

pub fn species_index(id: &str) -> Option<usize> {
    SPECIES.iter().position(|s| s.id == id)
}

pub fn species_by_element(element: Element) -> Vec<&'static Species> {
    SPECIES.iter().filter(|s| s.element == element).collect()
}

pub fn first_of_element(element: Element) -> &'static Species {
    SPECIES
        .iter()
        .find(|s| s.element == element)
        .expect("у каждой стихии есть вид")
}

pub fn of_rarity(rarity: Rarity) -> Vec<&'static Species> {
    SPECIES.iter().filter(|s| s.rarity == rarity).collect()
}

pub fn legendary() -> Vec<&'static Species> {
    of_rarity(Rarity::Legendary)
}

/// Выбрать вид для яйца: вес зависит от редкости вида, градации яйца
/// и текущего мирового события (стихийные виды выпадают чаще).
pub fn roll_species(rng: &mut Rng, grade: Rarity, favored: &[Element], bias: f32) -> usize {
    let mut weights: Vec<u32> = Vec::with_capacity(SPECIES.len());
    for sp in SPECIES {
        let base = sp.rarity.species_weight();
        let grade_mul = grade.grade_bonus(sp.rarity);
        let elem_mul = if favored.contains(&sp.element) {
            bias.max(1.0)
        } else {
            1.0
        };
        let w = (base * grade_mul * elem_mul * 100.0).round().max(1.0) as u32;
        weights.push(w);
    }
    rng.weighted_index(&weights)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn fifty_species_with_unique_ids() {
        assert_eq!(SPECIES.len(), 51);
        let mut ids = HashSet::new();
        for s in SPECIES {
            assert!(ids.insert(s.id), "дубль id {}", s.id);
        }
    }

    #[test]
    fn every_element_has_a_species() {
        for e in Element::ALL {
            assert!(
                SPECIES.iter().any(|s| s.element == e),
                "нет вида для {}",
                e.name()
            );
        }
    }

    #[test]
    fn names_are_filled_and_unique_inside_species() {
        let mut seen = HashSet::new();
        for s in SPECIES {
            for i in 0..4 {
                assert!(!s.names[i].is_empty());
                assert!(seen.insert((s.id, i, false)), "дубль стадии у {}", s.id);
            }
            for i in 0..3 {
                assert!(!s.hate_names[i].is_empty());
                assert_ne!(
                    s.hate_names[i],
                    s.names[i + 1],
                    "тёмное имя совпало у {}",
                    s.id
                );
            }
            assert!(s.base_hp() > 0 && s.base_atk() > 0);
        }
    }

    #[test]
    fn rarity_distribution_is_varied() {
        for r in Rarity::ALL {
            let count = of_rarity(r).len();
            assert!(
                count >= 4,
                "видов редкости {} слишком мало: {}",
                r.name(),
                count
            );
        }
        assert_eq!(legendary().len(), 6);
        for sp in legendary() {
            assert!(
                sp.has_branches(),
                "у легендарного {} нет светлых веток",
                sp.id
            );
        }
        for sp in SPECIES.iter().filter(|s| s.rarity != Rarity::Legendary) {
            assert!(
                sp.branches.is_empty(),
                "ветки только у легендарных: {}",
                sp.id
            );
        }
    }

    #[test]
    fn rarity_parsing() {
        for r in Rarity::ALL {
            assert_eq!(Rarity::parse(r.key()), Some(r));
        }
    }

    #[test]
    fn egg_grade_shifts_odds() {
        let mut rng = Rng::new(4242);
        let mut common_leg = 0;
        let mut star_leg = 0;
        for _ in 0..4000 {
            if SPECIES[roll_species(&mut rng, Rarity::Common, &[], 1.0)].rarity == Rarity::Legendary
            {
                common_leg += 1;
            }
            if SPECIES[roll_species(&mut rng, Rarity::Legendary, &[], 1.0)].rarity
                == Rarity::Legendary
            {
                star_leg += 1;
            }
        }
        assert!(
            star_leg > common_leg * 3,
            "звёздное яйцо должно быть заметно щедрее: {} против {}",
            star_leg,
            common_leg
        );
        assert!(
            common_leg > 0,
            "даже из обычного яйца иногда выпадает легенда"
        );
    }

    #[test]
    fn event_bias_favors_element() {
        let mut rng = Rng::new(99);
        let mut biased = 0;
        let total = 4000;
        for _ in 0..total {
            let idx = roll_species(&mut rng, Rarity::Rare, &[Element::Ice], 4.0);
            if SPECIES[idx].element == Element::Ice {
                biased += 1;
            }
        }
        let ice_share = SPECIES.iter().filter(|s| s.element == Element::Ice).count() as f32
            / SPECIES.len() as f32;
        assert!(
            biased as f32 / total as f32 > ice_share * 2.0,
            "событие должно повышать шанс своей стихии: {}",
            biased
        );
    }
}

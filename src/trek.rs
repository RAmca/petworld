//! Далёкие походы: не арифметика времени, а история с развилками.
//!
//! Отряд проходит 10–15 этапов; на каждом — развилка из двух-трёх троп.
//! Часть троп открывается только с нужной вещью в сумке (верёвка для карьера,
//! фонарь для пещеры, компас для тумана). Врагов на всём пути не больше одного,
//! иначе поход превращается в полосу препятствий, а не в путешествие.
//!
//! Путь и все события целиком восстанавливаются из `seed`, поэтому в сейве
//! лежит только позиция отряда и сам seed — файл не распухает, а игра
//! продолжается с того же места, даже если её закрыть посреди дороги.

use crate::data::food::{dish_name, food_name, FOODS};
use crate::data::items::Resource;
use crate::rng::Rng;

// ------------------------------------------------------------- снаряжение ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GearKind {
    Rope,
    Torch,
    Compass,
    Net,
    Hook,
    Raft,
    Cloak,
    Lantern,
}

impl GearKind {
    pub const ALL: [GearKind; 8] = [
        GearKind::Rope,
        GearKind::Torch,
        GearKind::Compass,
        GearKind::Net,
        GearKind::Hook,
        GearKind::Raft,
        GearKind::Cloak,
        GearKind::Lantern,
    ];

    pub fn key(self) -> &'static str {
        match self {
            GearKind::Rope => "rope",
            GearKind::Torch => "torch",
            GearKind::Compass => "compass",
            GearKind::Net => "net",
            GearKind::Hook => "hook",
            GearKind::Raft => "raft",
            GearKind::Cloak => "cloak",
            GearKind::Lantern => "lantern",
        }
    }

    pub fn parse(s: &str) -> Option<GearKind> {
        GearKind::ALL.into_iter().find(|g| g.key() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            GearKind::Rope => "верёвка",
            GearKind::Torch => "факел",
            GearKind::Compass => "компас",
            GearKind::Net => "сеть",
            GearKind::Hook => "крюк",
            GearKind::Raft => "плот",
            GearKind::Cloak => "плащ",
            GearKind::Lantern => "фонарь",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            GearKind::Rope => "∿",
            GearKind::Torch => "†",
            GearKind::Compass => "✧",
            GearKind::Net => "⌗",
            GearKind::Hook => "⌁",
            GearKind::Raft => "▬",
            GearKind::Cloak => "◣",
            GearKind::Lantern => "◉",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            GearKind::Rope => "спуск в карьер и ущелье",
            GearKind::Torch => "проход по тёмной пещере",
            GearKind::Compass => "дорога в тумане и на болоте",
            GearKind::Net => "ловля рыбы и переправа по реке",
            GearKind::Hook => "подъём на скалу и развалины",
            GearKind::Raft => "переплыть широкую воду",
            GearKind::Cloak => "ночёвка под дождём и холодом",
            GearKind::Lantern => "дорога ночью и в сумерках",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            GearKind::Rope => "\x1b[38;5;179m",
            GearKind::Torch => "\x1b[38;5;203m",
            GearKind::Compass => "\x1b[38;5;177m",
            GearKind::Net => "\x1b[38;5;111m",
            GearKind::Hook => "\x1b[38;5;145m",
            GearKind::Raft => "\x1b[38;5;45m",
            GearKind::Cloak => "\x1b[38;5;141m",
            GearKind::Lantern => "\x1b[38;5;221m",
        }
    }
}

/// Складской сундук похода: что взяли с собой.
#[derive(Clone, Debug, Default)]
pub struct Gear {
    counts: [u32; 8],
}

impl Gear {
    pub fn starting() -> Gear {
        let mut g = Gear::default();
        g.counts[GearKind::Rope as usize] = 1;
        g.counts[GearKind::Torch as usize] = 1;
        g
    }

    pub fn count(&self, k: GearKind) -> u32 {
        self.counts[k as usize]
    }

    pub fn has(&self, k: GearKind) -> bool {
        self.counts[k as usize] > 0
    }

    pub fn add(&mut self, k: GearKind, n: u32) {
        let slot = &mut self.counts[k as usize];
        *slot = slot.saturating_add(n).min(99);
    }

    pub fn take(&mut self, k: GearKind) -> bool {
        let slot = &mut self.counts[k as usize];
        if *slot == 0 {
            return false;
        }
        *slot -= 1;
        true
    }

    pub fn total(&self) -> u32 {
        self.counts.iter().sum()
    }

    pub fn save_line(&self) -> String {
        let list: Vec<String> = GearKind::ALL
            .iter()
            .map(|k| format!("{}={}", k.key(), self.count(*k)))
            .collect();
        list.join(",")
    }

    pub fn load_line(&mut self, rest: &str) {
        for part in rest.split(',') {
            let mut it = part.split('=');
            let key = it.next().unwrap_or("");
            let n = it.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
            if let Some(k) = GearKind::parse(key) {
                self.counts[k as usize] = n;
            }
        }
    }
}

// -------------------------------------------------------------- маршруты ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trail {
    Fields,
    Wood,
    Hills,
    Fen,
    Quarry,
    Coast,
    Caves,
    Ruins,
    Glacier,
    Ashen,
}

impl Trail {
    pub const ALL: [Trail; 10] = [
        Trail::Fields,
        Trail::Wood,
        Trail::Hills,
        Trail::Fen,
        Trail::Quarry,
        Trail::Coast,
        Trail::Caves,
        Trail::Ruins,
        Trail::Glacier,
        Trail::Ashen,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Trail::Fields => "fields",
            Trail::Wood => "wood",
            Trail::Hills => "hills",
            Trail::Fen => "fen",
            Trail::Quarry => "quarry",
            Trail::Coast => "coast",
            Trail::Caves => "caves",
            Trail::Ruins => "ruins",
            Trail::Glacier => "glacier",
            Trail::Ashen => "ashen",
        }
    }

    pub fn parse(s: &str) -> Option<Trail> {
        Trail::ALL.into_iter().find(|t| t.key() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            Trail::Fields => "Поля и ветряные мельницы",
            Trail::Wood => "Сосновый бор",
            Trail::Hills => "Террасы холмов",
            Trail::Fen => "Топкое болото",
            Trail::Quarry => "Старый карьер",
            Trail::Coast => "Берег и отмели",
            Trail::Caves => "Пещерные ходы",
            Trail::Ruins => "Развалины и подвалы",
            Trail::Glacier => "Ледниковая долина",
            Trail::Ashen => "Выжженная степь",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Trail::Fields => "Мягкая дорога: много еды, мало риска.",
            Trail::Wood => "Грибы, дичь и встречи с лесным людом.",
            Trail::Hills => "Травы и руда на склонах, подъёмы и спуски.",
            Trail::Fen => "Топь: кувшинки, странные находки и риск застрять.",
            Trail::Quarry => "Камень и руда, но без верёвки вниз не спуститься.",
            Trail::Coast => "Вода, рыба и выброшенные на берег вещи.",
            Trail::Caves => "Кристаллы и тьма: без огня далеко не уйти.",
            Trail::Ruins => "Старые стены и подвалы, где ещё что-то лежит.",
            Trail::Glacier => "Холод, лёд и редкая эссенция под снегом.",
            Trail::Ashen => "Выжженная земля: жара, зола и упрямые ядра.",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Trail::Fields => "\x1b[38;5;179m",
            Trail::Wood => "\x1b[38;5;77m",
            Trail::Hills => "\x1b[38;5;145m",
            Trail::Fen => "\x1b[38;5;108m",
            Trail::Quarry => "\x1b[38;5;137m",
            Trail::Coast => "\x1b[38;5;45m",
            Trail::Caves => "\x1b[38;5;141m",
            Trail::Ruins => "\x1b[38;5;138m",
            Trail::Glacier => "\x1b[38;5;111m",
            Trail::Ashen => "\x1b[38;5;203m",
        }
    }

    /// Знак местности для списков.
    pub fn mark(self) -> &'static str {
        match self {
            Trail::Fields => "⌇",
            Trail::Wood => "♣",
            Trail::Hills => "△",
            Trail::Fen => "≋",
            Trail::Quarry => "▤",
            Trail::Coast => "≈",
            Trail::Caves => "▲",
            Trail::Ruins => "⌂",
            Trail::Glacier => "❄",
            Trail::Ashen => "✷",
        }
    }

    /// Продукты, которые чаще встречаются на тропе.
    pub fn larder(self) -> &'static [&'static str] {
        match self {
            Trail::Fields => &["wheat", "oats", "cabbage", "pumpkin", "millet"],
            Trail::Wood => &["mushroom", "rabbit", "blueberry", "pine", "blackberry"],
            Trail::Hills => &["herb", "mutton", "quince", "cheese", "carrot"],
            Trail::Fen => &["fish", "water_lily", "cress", "frog_legs", "beet"],
            Trail::Quarry => &["beef", "potato", "ore", "onion", "cream"],
            Trail::Coast => &["fish", "clam", "seaweed", "shrimp", "salt"],
            Trail::Caves => &["bat_wing", "cave_bee", "truffle", "beetle", "mushroom"],
            Trail::Ruins => &["grapes", "peach", "cherry", "chocolate", "cake"],
            Trail::Glacier => &["ice_fish", "cold_berry", "penguin_egg", "frost_nut"],
            Trail::Ashen => &["sand_fruit", "ash_dough", "lava_honey", "ember_pepper"],
        }
    }
}

pub struct Route {
    pub id: &'static str,
    pub name: &'static str,
    pub trail: Trail,
    pub desc: &'static str,
    /// Вещь, без которой в путь не собраться.
    pub needs: GearKind,
    /// Сколько этапов: 10–15.
    pub stages: u8,
    pub min_level: u32,
}

pub static ROUTES: &[Route] = &[
    Route {
        id: "meadows",
        name: "Луговое кольцо",
        trail: Trail::Fields,
        desc: "Короткий и добрый путь: ветряки, стада, тёплые ночёвки.",
        needs: GearKind::Torch,
        stages: 10,
        min_level: 1,
    },
    Route {
        id: "pine_trail",
        name: "Сосновый тракт",
        trail: Trail::Wood,
        desc: "Дорога через бор: грибные поляны и лесные сторожа.",
        needs: GearKind::Compass,
        stages: 11,
        min_level: 6,
    },
    Route {
        id: "hill_road",
        name: "Горный серпантин",
        trail: Trail::Hills,
        desc: "Подъёмы и спуски: травы и руда на каждом склоне.",
        needs: GearKind::Rope,
        stages: 12,
        min_level: 14,
    },
    Route {
        id: "fen_path",
        name: "Тропа через топь",
        trail: Trail::Fen,
        desc: "Болото: важно не провалиться и не потеряться в тумане.",
        needs: GearKind::Compass,
        stages: 12,
        min_level: 18,
    },
    Route {
        id: "quarry_way",
        name: "Карьерный спуск",
        trail: Trail::Quarry,
        desc: "В старый карьер можно спуститься только по верёвке.",
        needs: GearKind::Rope,
        stages: 13,
        min_level: 24,
    },
    Route {
        id: "coast_line",
        name: "Морской берег",
        trail: Trail::Coast,
        desc: "Отмели и приливы: рыба, ракушки и всё, что принесло волной.",
        needs: GearKind::Net,
        stages: 12,
        min_level: 28,
    },
    Route {
        id: "cave_mouth",
        name: "В пещерные ходы",
        trail: Trail::Caves,
        desc: "Кристаллы ждут в темноте — и она не любит без огня.",
        needs: GearKind::Torch,
        stages: 13,
        min_level: 34,
    },
    Route {
        id: "ruin_deep",
        name: "Подземелья развалин",
        trail: Trail::Ruins,
        desc: "Старые стены, старые вещи, старые ловушки.",
        needs: GearKind::Lantern,
        stages: 14,
        min_level: 42,
    },
    Route {
        id: "glacier_pass",
        name: "Ледниковый перевал",
        trail: Trail::Glacier,
        desc: "Холодный путь: плащ здесь не роскошь, а необходимость.",
        needs: GearKind::Cloak,
        stages: 14,
        min_level: 52,
    },
    Route {
        id: "ashen_road",
        name: "Выжженная дорога",
        trail: Trail::Ashen,
        desc: "Пепел, жар и ядра, которые не берутся голыми руками.",
        needs: GearKind::Hook,
        stages: 15,
        min_level: 60,
    },
    Route {
        id: "river_run",
        name: "Сплав по реке",
        trail: Trail::Fen,
        desc: "Долгая вода. Без плота далеко не уплыть.",
        needs: GearKind::Raft,
        stages: 15,
        min_level: 66,
    },
    Route {
        id: "star_ridge",
        name: "Хребет под звёздами",
        trail: Trail::Glacier,
        desc: "Ночной перевал: фонарь светит, но ледник не прощает спешки.",
        needs: GearKind::Lantern,
        stages: 15,
        min_level: 76,
    },
];

/// Игровое состояние далёкого похода.
#[derive(Clone, Debug)]
pub struct Trek {
    pub id: u64,
    pub route: usize,
    pub seed: u64,
    pub members: Vec<u64>,
    pub started: u64,
    /// Сколько этапов пройдено.
    pub stage: u8,
    pub total: u8,
    pub log: Vec<String>,
    pub loot: Vec<(Resource, u32)>,
    pub food: Vec<(usize, u32)>,
    pub coins: u64,
    pub exp: u32,
    pub gear_found: Vec<GearKind>,
    pub egg: bool,
    pub artifact: Option<&'static str>,
    /// Отряд дрался и потерял силы.
    pub hurt: f32,
    pub finished: bool,
    /// Сколько было вариантов на последнем этапе (для выбора игрока).
    pub options: Vec<Pick>,
    /// Смертельный или нет — всё равно отряд возвращается, просто потрёпанным.
    pub title: String,
    /// Сколько боёв уже случилось на пути (максимум один).
    pub battles: u8,
    /// Какие варианты выбирались на каждом этапе (для восстановления из сейва).
    pub picks: Vec<u8>,
}

/// Один вариант на развилке.
#[derive(Clone, Debug)]
pub struct Pick {
    pub label: String,
    pub hint: String,
    /// Какая вещь нужна: None — путь открыт всем.
    pub needs: Option<GearKind>,
    /// Что случится: номер события, из которого всё восстанавливается.
    pub event: u64,
}

impl Trek {
    pub fn new(id: u64, route: usize, seed: u64, members: Vec<u64>, started: u64) -> Trek {
        let total = ROUTES[route.min(ROUTES.len() - 1)].stages;
        let mut t = Trek {
            id,
            route,
            seed,
            members,
            started,
            stage: 0,
            total,
            log: Vec::new(),
            loot: Vec::new(),
            food: Vec::new(),
            coins: 0,
            exp: 0,
            gear_found: Vec::new(),
            egg: false,
            artifact: None,
            hurt: 0.0,
            finished: false,
            options: Vec::new(),
            title: String::new(),
            battles: 0,
            picks: Vec::new(),
        };
        t.title = t.route_def().name.to_string();
        t.options = t.roll_options();
        t
    }

    pub fn route_def(&self) -> &'static Route {
        &ROUTES[self.route.min(ROUTES.len() - 1)]
    }

    pub fn progress(&self) -> f32 {
        self.stage as f32 / self.total.max(1) as f32
    }

    /// Детерминированный генератор для текущего этапа.
    fn step_rng(&self, salt: u64) -> Rng {
        Rng::new(
            self.seed
                ^ (self.stage as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ salt.wrapping_mul(0xD1B5_4A32_D192_ED03),
        )
    }

    /// Построить развилку текущего этапа. Каждый этап даёт два-три пути,
    /// причём один из них может требовать снаряжения.
    pub fn roll_options(&self) -> Vec<Pick> {
        let trail = self.route_def().trail;
        let count = if self.stage + 1 >= self.total {
            1
        } else if self.step_rng(1).chance(45.0) {
            3
        } else {
            2
        };
        let mut out = Vec::new();
        for i in 0..count {
            let salt = 100 + i as u64;
            let mut rng = self.step_rng(salt);
            let (label, hint) = funnel(&mut rng, trail);
            // шанс, что тропа требует снаряжения: дальние этапы сложнее
            let gate_chance = 28.0 + self.stage as f32 * 2.0;
            let needs = if rng.chance(gate_chance) {
                Some(*rng.pick(&GearKind::ALL))
            } else {
                None
            };
            let event = rng.next_u64();
            out.push(Pick {
                label,
                hint,
                needs,
                event,
            });
        }
        out
    }

    /// Пройти этап по выбранному варианту. Возвращает строки хроники.
    pub fn advance(&mut self, choice: usize, power: u32) -> Vec<String> {
        if self.finished || self.options.is_empty() {
            return Vec::new();
        }
        let pick = self.options[choice.min(self.options.len() - 1)].clone();
        let trail = self.route_def().trail;
        let mut rng = Rng::new(pick.event);
        let mut lines = Vec::new();
        self.stage += 1;
        self.picks.push(choice as u8);

        lines.push(format!(
            "Этап {} из {}: {}.",
            self.stage, self.total, pick.label
        ));

        // --- встреча на тропе ---
        let roll = rng.range(0, 99);
        let battle_here = roll < 9 && self.stage > 1 && self.battles == 0;
        if battle_here {
            let foe = *rng.pick(&[
                "дикий кабан",
                "стая ворон",
                "ощетинившийся ёж",
                "болотный огонёк",
                "бродячий пёс",
                "камнеед",
                "ночной филин",
                "рой ос",
            ]);
            self.battles += 1;
            self.hurt += rng.frange(4.0, 12.0);
            self.coins += (30 + power as u64 * 4).min(900);
            self.exp += power * 3;
            lines.push(format!(
                "Отряд столкнулся с местным обитателем ({foe}) — короткая схватка, но обошлось."
            ));
        } else if roll < 35 {
            // находка продуктов
            let pool = trail.larder();
            let id = *rng.pick(pool);
            let n = rng.range(1, 3) as u32;
            if let Some(idx) = crate::data::food_index(id) {
                push_food(&mut self.food, idx, n);
                lines.push(format!("Нашёл: {} ×{}.", food_name(idx), n));
            } else {
                self.loot_add(Resource::Food, n);
                lines.push(format!("Нашёл корзину еды: +{} к запасам.", n));
            }
        } else if roll < 52 {
            // находка ресурса
            let res = *rng.pick(&[
                Resource::Water,
                Resource::Herb,
                Resource::Ore,
                Resource::Crystal,
                Resource::Essence,
            ]);
            let n = if res == Resource::Crystal {
                rng.range(1, 2) as u32
            } else {
                rng.range(1, 5) as u32
            };
            self.loot_add(res, n);
            lines.push(format!("Нашёл: {} ×{}.", res.name(), n));
        } else if roll < 62 {
            // снаряжение
            let gear = *rng.pick(&GearKind::ALL);
            self.gear_found.push(gear);
            lines.push(format!("Подобрал снаряжение: {}.", gear.name()));
        } else if roll < 74 {
            // монеты
            let coins = (20 + power as u64 * 3).min(600);
            self.coins += coins;
            lines.push(format!("Нашёл монеты: +{}.", coins));
        } else if roll < 84 {
            // ночёвка/погода
            let pool = scenery(&mut rng, trail);
            let tail = *rng.pick(pool);
            lines.push(tail.to_string());
        } else if roll < 93 {
            // маленькое происшествие
            let tail = *rng.pick(&[
                "Камень на дороге — отряд ободрал лапы.",
                "Резкий хруст ветки напугал всех, шли медленно.",
                "Дождь промочил до шерсти, и пришлось сушиться.",
            ]);
            self.hurt += rng.frange(1.0, 4.0);
            lines.push(tail.to_string());
        } else {
            // блюдо в брошенном лагере
            let idx = rng.range(0, crate::data::food::DISHES.len() as i64 - 1) as usize;
            push_food(&mut self.food, idx, 1);
            lines.push(format!("В брошенном лагере осталось блюдо: {}.", dish_name(idx)));
        }

        // редкие находки: реликвия или яйцо — но не чаще раза за поход
        if self.artifact.is_none() && rng.chance(4.0) {
            let arts = crate::data::ARTIFACTS;
            if !arts.is_empty() {
                let a = &arts[rng.range(0, arts.len() as i64 - 1) as usize];
                self.artifact = Some(a.id);
                lines.push(format!("Под камнями — реликвия «{}».", a.name));
            }
        } else if !self.egg && rng.chance(6.0) {
            self.egg = true;
            lines.push("В траве лежит тёплое яйцо — оно тихо гудит.".to_string());
        }

        self.log.extend(lines.clone());
        if self.stage >= self.total {
            self.finished = true;
        } else {
            self.options = self.roll_options();
        }
        lines
    }

    fn loot_add(&mut self, res: Resource, n: u32) {
        if let Some(e) = self.loot.iter_mut().find(|(r, _)| *r == res) {
            e.1 += n;
        } else {
            self.loot.push((res, n));
        }
    }
}

fn push_food(list: &mut Vec<(usize, u32)>, idx: usize, n: u32) {
    if idx >= FOODS.len() {
        return;
    }
    if let Some(e) = list.iter_mut().find(|(i, _)| *i == idx) {
        e.1 += n;
    } else {
        list.push((idx, n));
    }
}

/// Названия развилок: подбираются под местность, чтобы путь читался.
fn funnel(rng: &mut Rng, trail: Trail) -> (String, String) {
    let sets: &[(&str, &str)] = match trail {
        Trail::Fields => &[
            ("пойти меж мельниц", "быстро, но открыто"),
            ("свернуть к ручью", "вода и отдых"),
            ("пересечь выгон", "пастухи и разговоры"),
            ("вдоль изгороди", "спокойный край поля"),
            ("через жнивьё", "короткий срез"),
            ("к кузнице", "там всегда кто-то есть"),
            ("по большаку", "много людей и повозок"),
        ],
        Trail::Wood => &[
            ("углубиться в бор", "грибы и дичь"),
            ("идти по опушке", "безопаснее"),
            ("к старой сосне", "следы зверья"),
            ("через бурелом", "трудно, но коротко"),
            ("по мшистой тропе", "мягко и тихо"),
            ("к роднику", "вода на весь день"),
            ("за птичьим криком", "лесной народ близко"),
            ("через вырубку", "видно далеко"),
        ],
        Trail::Hills => &[
            ("лезть напрямик", "коротко и круто"),
            ("идти водостоком", "дольше, но ровнее"),
            ("на гребень", "видно далеко"),
            ("травянистым склоном", "травы и цветы"),
            ("через осыпь", "камень и пыль"),
            ("к пастушьей стоянке", "люди и тёплый очаг"),
            ("по бараньей тропе", "петляет, но ведёт"),
        ],
        Trail::Fen => &[
            ("идти по кочкам", "быстро или топко"),
            ("гатить гать", "надёжно, но долго"),
            ("обойти болото", "лишний круг"),
            ("за кувшинками", "вода и водяные находки"),
            ("по гати бобров", "ровно, но чужое"),
            ("вдоль камыша", "тихо и влажно"),
            ("на огонёк", "там кто-то ждёт"),
        ],
        Trail::Quarry => &[
            ("спуститься в карьер", "руда, но нужен трос"),
            ("идти по отвалу", "камень и осыпи"),
            ("к заброшенному забою", "что-то блестит"),
            ("по старым рельсам", "железо и ржавчина"),
            ("вдоль обрыва", "близко к краю"),
            ("в штольню", "темно и сухо"),
            ("через вагонетки", "узко, но быстро"),
            ("по дну к ручью", "вода под ногами"),
        ],
        Trail::Coast => &[
            ("по отмели", "мокро, но быстро"),
            ("на дюны", "сухо и высоко"),
            ("к бухте", "что-то выбросило"),
            ("вдоль прибоя", "ракушки и соль"),
            ("через утёсы", "высоко и ветрено"),
            ("к рыбацким сетям", "рыба и разговоры"),
            ("за гребень волны", "ловля и вода"),
            ("по песку наперерез", "коротко и трудно"),
        ],
        Trail::Caves => &[
            ("в тёмный ход", "свет нужен обязательно"),
            ("вдоль стены", "медленнее, но видно"),
            ("в провал", "кристаллы недалеко"),
            ("на запах воды", "капель и лужа"),
            ("к старой выработке", "кристаллы и руда"),
            ("в узкую щель", "пролезть сможет не всякий"),
            ("за подземным ручьём", "прохладно и чисто"),
            ("на свет", "выйти к небу"),
        ],
        Trail::Ruins => &[
            ("в старый дом", "подвалы и находки"),
            ("через двор", "меньше риска"),
            ("на стену", "крюк пригодится"),
            ("к колодцу", "вода и странные звуки"),
            ("в подвал", "темно и людно"),
            ("через кузню", "металл и угли"),
            ("к часовне", "тишина и свет"),
            ("по подземному ходу", "далеко и глубоко"),
        ],
        Trail::Glacier => &[
            ("по льду", "скользко и жарко"),
            ("вдоль трещины", "холодно и опасно"),
            ("под скалами", "спокойнее"),
            ("к ледяному ручью", "вода и лёд"),
            ("через снежник", "вязко и медленно"),
            ("на перевал", "высоко и долго"),
            ("за полярным сиянием", "красиво и зябко"),
            ("в ледяную пещеру", "свет нужен"),
        ],
        Trail::Ashen => &[
            ("по пеплу", "сухо и тоскливо"),
            ("вдоль остывшей лавы", "жара"),
            ("к старым копям", "ядра могли остаться"),
            ("через заросли полыни", "горько и спокойно"),
            ("к дымящемуся жерлу", "жара и ядра"),
            ("по обгоревшей роще", "пепел и труха"),
            ("вдоль трещины", "осторожно, всё горячее"),
            ("к заброшенному лагерю", "вещи и укрытие"),
        ],
    };
    let (label, hint) = sets[rng.range(0, sets.len() as i64 - 1) as usize];
    (label.to_string(), hint.to_string())
}

/// Словесные события: ничего не дают, но путь становится историей.
pub fn scenery(_rng: &mut Rng, trail: Trail) -> &'static [&'static str] {
    match trail {
        Trail::Fields => &[
            "По жнивью катится пустое колесо — пришлось обходить.",
            "Пастух помахал рукой и крикнул что-то в ветер.",
            "На мельнице так тянет свежим хлебом, что питомец облизнулся.",
            "Краем глаза — дальний дождь идёт косой стеной.",
        ],
        Trail::Wood => &[
            "Дятел стучит так ритмично, что отряд сбивается с шага.",
            "В бору вдруг делается тихо — и это настораживает.",
            "Под соснами лежит рыжая игла, мягкая, как ковёр.",
            "Высоко над ветками прошла тень большой птицы.",
        ],
        Trail::Hills => &[
            "Гребень вывел к блюдцу из камней, где лежит вода.",
            "Ветер здесь меняет направление каждые полчаса.",
            "Старый пастуший шалаш — сложен из камня, ещё стоит.",
            "С обрыва видно ещё три долины в дымке.",
        ],
        Trail::Fen => &[
            "Болотный огонёк вильнул в сторону и пропал.",
            "Под ногой квакнуло, и отряд замер на полшага.",
            "Тишина, только вода капает с корней.",
            "Туман поднялся из низин и стал пахнуть торфом.",
        ],
        Trail::Quarry => &[
            "Над карьером висит пыль, и солнце кажется жёлтым.",
            "Дребезжит старая лебёдка, будто кто-то её тронул.",
            "По камням скатывается мелкая осыпь — лучше не стоять.",
            "В ближней штольне пахнет сыростью и ржавым металлом.",
        ],
        Trail::Coast => &[
            "Прилив ушёл, оставив на камнях блестящую полосу.",
            "Чайки поднялись разом и ушли на север.",
            "Длинная волна прокатилась и тихо ушла в гальку.",
            "Где-то в тумане гудит судно.",
        ],
        Trail::Caves => &[
            "Капли считают время в абсолютной темноте.",
            "Стены стали тёплыми — значит, впереди жерло.",
            "Отголосок шагов вернулся трижды.",
            "В узком проходе пришлось идти боком.",
        ],
        Trail::Ruins => &[
            "Ставень скрипнул сам собой, и с него посыпалась пыль.",
            "В углу — детская деревянная лошадка, краска сошла.",
            "Сырой запах подвала перешибает всё остальное.",
            "Солнце прошло через пролом стены и легло на пол.",
        ],
        Trail::Glacier => &[
            "Лёд трещит протяжно, но держит.",
            "На поверхности инея проступает тонкий узор.",
            "Ветер снимает снег и несёт его в долину.",
            "Тишина такая, что слышно собственное дыхание.",
        ],
        Trail::Ashen => &[
            "Под пеплом ещё тлеет, и ноги жарко.",
            "Вдали поднимается столб дыма и снова падает.",
            "Вся округа покрыта белым от золы пеплом.",
            "Жара стоит так, что воздух кажется плотным.",
        ],
    }
}

//! Питомец: характеристики, уход, опыт, эволюции и «характер».

use crate::data::abilities::{self, AbilityDef};
use crate::data::food::{category_start, FoodCategory, DISHES, FOODS};
use crate::data::items::{Resource, TOYS};
use crate::data::species::{self, Species};
use crate::element::Element;

pub const MAX_STAGE: u8 = 5;
pub const MAX_LEVEL: u32 = 100;
pub const ABILITY_MAX_LEVEL: u8 = 5;

/// Пол питомца: нужен для алтаря скрещивания.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sex {
    Male,
    Female,
}

impl Sex {
    pub fn name(self) -> &'static str {
        match self {
            Sex::Male => "самец",
            Sex::Female => "самка",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Sex::Male => "♂",
            Sex::Female => "♀",
        }
    }

    pub fn opposite(self) -> Sex {
        match self {
            Sex::Male => Sex::Female,
            Sex::Female => Sex::Male,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Sex::Male => "m",
            Sex::Female => "f",
        }
    }

    pub fn parse(s: &str) -> Sex {
        if s == "f" {
            Sex::Female
        } else {
            Sex::Male
        }
    }
}

/// Роль, которую питомец выбирает по юному опыту: боевая или собирательная.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Warrior,
    Guardian,
    Assassin,
    Mage,
    Tactician,
    Hunter,
    Forager,
    Farmer,
    Confectioner,
    Prospector,
}

impl Role {
    pub const COMBAT: [Role; 5] = [
        Role::Warrior,
        Role::Guardian,
        Role::Assassin,
        Role::Mage,
        Role::Tactician,
    ];
    pub const GATHER: [Role; 5] = [
        Role::Hunter,
        Role::Forager,
        Role::Farmer,
        Role::Confectioner,
        Role::Prospector,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Role::Warrior => "Воин",
            Role::Guardian => "Страж",
            Role::Assassin => "Убийца",
            Role::Mage => "Боевой маг",
            Role::Tactician => "Тактик",
            Role::Hunter => "Охотник",
            Role::Forager => "Собиратель",
            Role::Farmer => "Земледелец",
            Role::Confectioner => "Кондитер",
            Role::Prospector => "Рудокоп",
        }
    }

    pub fn is_gather(self) -> bool {
        Role::GATHER.contains(&self)
    }

    pub fn color(self) -> &'static str {
        if self.is_gather() {
            "\x1b[38;5;113m"
        } else {
            "\x1b[38;5;203m"
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Role::Warrior => "Атака +8%",
            Role::Guardian => "Защита +8%",
            Role::Assassin => "Крит +6%",
            Role::Mage => "Атака +5%, энергия +5",
            Role::Tactician => "Стартовая энергия +15",
            Role::Hunter => "Больше мяса и еды в походах",
            Role::Forager => "Больше овощей, фруктов и трав",
            Role::Farmer => "Больше круп и еды",
            Role::Confectioner => "Больше сладостей",
            Role::Prospector => "Больше руды, кристаллов и эссенции",
        }
    }

    /// Бонус к добыче конкретного ресурса в походах (доля, не множитель).
    pub fn expedition_bonus(self, resource: Resource) -> f32 {
        match (self, resource) {
            (Role::Hunter, Resource::Food) => 0.6,
            (Role::Forager, Resource::Food) => 0.25,
            (Role::Forager, Resource::Herb) => 0.35,
            (Role::Farmer, Resource::Food) => 0.4,
            (Role::Farmer, Resource::Herb) => 0.1,
            (Role::Confectioner, Resource::Food) => 0.2,
            (Role::Prospector, Resource::Ore) => 0.5,
            (Role::Prospector, Resource::Crystal) => 0.2,
            (Role::Prospector, Resource::Essence) => 0.2,
            _ => 0.0,
        }
    }

    /// Любимая категория еды, которую роль приносит чаще.
    pub fn food_bias(self) -> Option<FoodCategory> {
        match self {
            Role::Hunter => Some(FoodCategory::Meat),
            Role::Forager => Some(FoodCategory::Fruits),
            Role::Farmer => Some(FoodCategory::Grains),
            Role::Confectioner => Some(FoodCategory::Sweets),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Role::Warrior => "warrior",
            Role::Guardian => "guardian",
            Role::Assassin => "assassin",
            Role::Mage => "mage",
            Role::Tactician => "tactician",
            Role::Hunter => "hunter",
            Role::Forager => "forager",
            Role::Farmer => "farmer",
            Role::Confectioner => "confectioner",
            Role::Prospector => "prospector",
        }
    }

    pub fn parse(s: &str) -> Option<Role> {
        Role::COMBAT
            .into_iter()
            .chain(Role::GATHER)
            .find(|r| r.key() == s)
    }
}

/// Требования для перехода на следующую стадию.
#[derive(Clone, Copy, Debug)]
pub struct EvolutionReq {
    pub age_secs: u64,
    pub wins_or_expedition: u32,
    pub expedition_secs: u64,
    pub cores: u32,
    pub level: u32,
    pub crystals: u32,
    pub essence: u32,
}

pub fn evolution_requirements(stage: u8) -> EvolutionReq {
    match stage {
        2 => EvolutionReq {
            age_secs: 5 * crate::time::HOUR,
            wins_or_expedition: 2,
            expedition_secs: crate::time::HOUR,
            cores: 2,
            level: 4,
            crystals: 0,
            essence: 0,
        },
        3 => EvolutionReq {
            age_secs: 14 * crate::time::HOUR,
            wins_or_expedition: 6,
            expedition_secs: 4 * crate::time::HOUR,
            cores: 5,
            level: 10,
            crystals: 1,
            essence: 0,
        },
        4 => EvolutionReq {
            age_secs: 30 * crate::time::HOUR,
            wins_or_expedition: 12,
            expedition_secs: 10 * crate::time::HOUR,
            cores: 10,
            level: 18,
            crystals: 2,
            essence: 0,
        },
        _ => EvolutionReq {
            age_secs: u64::MAX,
            wins_or_expedition: u32::MAX,
            expedition_secs: u64::MAX,
            cores: u32::MAX,
            level: MAX_LEVEL,
            crystals: 0,
            essence: 0,
        },
    }
}

/// Стадии: 1 — яйцо (живёт отдельно), 2 — младенец, 3 — подросток,
/// 4 — в рассвете сил, 5 — прайм-форма.
pub fn stage_name(stage: u8) -> &'static str {
    match stage {
        1 => "яйцо",
        2 => "младенец",
        3 => "подросток",
        4 => "в рассвете сил",
        5 => "прайм-форма",
        _ => "неизвестная стадия",
    }
}

pub fn stage_mult(stage: u8) -> f32 {
    match stage {
        0 | 1 => 0.0,
        2 => 0.30,
        3 => 0.52,
        4 => 0.76,
        _ => 1.0,
    }
}

/// Сколько опыта нужно, чтобы получить следующий уровень.
pub fn exp_needed(level: u32) -> u32 {
    if level >= MAX_LEVEL {
        return u32::MAX;
    }
    18 + level * level + level * 6
}

/// Требуемый уровень для перехода на следующую стадию.
pub fn evolution_level(stage: u8) -> Option<u32> {
    match stage {
        2 => Some(4),
        3 => Some(10),
        4 => Some(18),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub spd: i32,
}

impl Stats {
    pub fn power(&self) -> i32 {
        self.hp / 4 + self.atk + self.def + self.spd
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Care {
    pub satiety: f32,
    pub hydration: f32,
    pub joy: f32,
    pub hygiene: f32,
    pub vigor: f32,
    pub health: f32,
}

impl Default for Care {
    fn default() -> Self {
        Care {
            satiety: 75.0,
            hydration: 75.0,
            joy: 70.0,
            hygiene: 80.0,
            vigor: 85.0,
            health: 100.0,
        }
    }
}

impl Care {
    pub fn clamp(&mut self) {
        self.satiety = self.satiety.clamp(0.0, 100.0);
        self.hydration = self.hydration.clamp(0.0, 100.0);
        self.joy = self.joy.clamp(0.0, 100.0);
        self.hygiene = self.hygiene.clamp(0.0, 100.0);
        self.vigor = self.vigor.clamp(0.0, 100.0);
        self.health = self.health.clamp(0.0, 100.0);
    }

    pub fn average(&self) -> f32 {
        (self.satiety + self.hydration + self.joy + self.hygiene + self.vigor + self.health) / 6.0
    }

    /// Самая проблемная потребность (для подсказок интерфейса).
    pub fn weakest(&self) -> (&'static str, f32) {
        let list = [
            ("сытость", self.satiety),
            ("жажда", self.hydration),
            ("настроение", self.joy),
            ("чистота", self.hygiene),
            ("бодрость", self.vigor),
            ("здоровье", self.health),
        ];
        list.iter().copied().fold(
            ("", f32::MAX),
            |acc, cur| if cur.1 < acc.1 { cur } else { acc },
        )
    }
}

/// Что случилось с питомцем за время тика.
#[derive(Clone, Debug, Default)]
pub struct CareReport {
    pub sick_started: bool,
    pub recovered: bool,
    pub critical: bool,
    pub collapsed: bool,
    pub hate_gained: f32,
    pub bond_gained: f32,
    pub became_hate: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Happy,
    Content,
    Sad,
    Sick,
    Asleep,
    Hateful,
}

impl Mood {
    pub fn name(self) -> &'static str {
        match self {
            Mood::Happy => "счастлив",
            Mood::Content => "спокоен",
            Mood::Sad => "грустит",
            Mood::Sick => "болеет",
            Mood::Asleep => "спит",
            Mood::Hateful => "ненавидит",
        }
    }
}

#[derive(Clone, Debug)]
pub struct AbilityInstance {
    pub id: &'static str,
    pub level: u8,
}

impl AbilityInstance {
    pub fn def(&self) -> &'static AbilityDef {
        abilities::ability(self.id).expect("способность из таблицы")
    }

    /// Множитель силы за уровни способности.
    pub fn power_mult(&self) -> f32 {
        1.0 + 0.15 * (self.level.saturating_sub(1)) as f32
    }

    pub fn upgrade_cost(&self) -> Option<(u32, u32)> {
        // (эссенция, кристаллы)
        match self.level {
            1 => Some((3, 0)),
            2 => Some((6, 1)),
            3 => Some((10, 2)),
            4 => Some((16, 4)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Pet {
    pub id: u64,
    pub species: usize,
    pub sex: Sex,
    /// Любимая категория еды и любимый продукт.
    pub fav_category: FoodCategory,
    pub fav_item: u8,
    /// Любимое блюдо с кухни (индекс в `DISHES`).
    pub fav_dish: u8,
    /// Нелюбимый продукт: от него растёт ненависть.
    pub hate_item: u8,
    /// Роль, выбранная по юному опыту.
    pub role: Option<Role>,
    pub juvenile_battles: u32,
    pub juvenile_expedition_secs: u64,
    /// Наследие от алтаря: бонус к характеристикам (0.0..=0.3).
    pub lineage: f32,
    pub parents: Option<(u64, u64)>,
    pub parent_names: Option<(String, String)>,
    /// Сколько секунд питомец суммарно провёл в походах.
    pub expedition_secs: u64,
    /// Накопленное запущение: через 3-4 дня плохого ухода питомец уходит в зло.
    pub neglect_secs: f64,
    pub hate_trigger_secs: u64,
    /// Имя, которое дал игрок. Пустое — используется видовое.
    pub nickname: String,
    pub stage: u8,
    pub hate: bool,
    pub shiny: bool,
    /// Стихия прайм-формы: выбирается на светлой ветке у легендарных видов.
    pub variant: Option<Element>,
    pub level: u32,
    pub exp: u32,
    /// IV по hp/atk/def/spd, 0..=10.
    pub ivs: [u8; 4],
    pub bond: f32,
    pub hate_meter: f32,
    pub care: Care,
    pub abilities: Vec<AbilityInstance>,
    /// Надетая реликвия (одна на питомца).
    pub artifact: Option<&'static str>,
    pub sick: bool,
    pub asleep: bool,
    pub born_at: u64,
    pub battles_won: u32,
    pub expeditions_done: u32,
    pub play_sessions: u32,
    pub eggs_hatched: u32,
    pub total_exp: u64,
    /// Последний уровень, на котором пересобирался набор приёмов.
    pub kit_level: u32,
}

impl Pet {
    pub fn new(id: u64, species_idx: usize, ivs: [u8; 4], now: u64) -> Pet {
        let sp = &species::SPECIES[species_idx];
        let sex = if id % 2 == 0 { Sex::Female } else { Sex::Male };
        let fav_category = FoodCategory::ALL[(id as usize * 3 + species_idx) % 5];
        let fav_item = (category_start(fav_category) + (id as usize * 7) % 10) as u8;
        let fav_dish = ((id * 11 + species_idx as u64 * 5) % DISHES.len() as u64) as u8;
        let hate_base = (fav_item as usize + 17 + species_idx * 3) % FOODS.len();
        let hate_item = hate_base as u8;
        let mut pet = Pet {
            id,
            species: species_idx,
            sex,
            fav_category,
            fav_item,
            fav_dish,
            hate_item,
            role: None,
            juvenile_battles: 0,
            juvenile_expedition_secs: 0,
            lineage: 0.0,
            parents: None,
            parent_names: None,
            expedition_secs: 0,
            neglect_secs: 0.0,
            hate_trigger_secs: 72 * crate::time::HOUR + (id * 7919) % (24 * crate::time::HOUR),
            nickname: String::new(),
            stage: 2,
            hate: false,
            shiny: false,
            variant: None,
            level: 1,
            exp: 0,
            ivs,
            bond: 20.0,
            hate_meter: 0.0,
            care: Care::default(),
            abilities: Vec::new(),
            artifact: None,
            sick: false,
            asleep: false,
            born_at: now,
            battles_won: 0,
            expeditions_done: 0,
            play_sessions: 0,
            eggs_hatched: 0,
            total_exp: 0,
            kit_level: 0,
        };
        // младенец уже знает первый приём
        pet.refresh_abilities();
        debug_assert_eq!(sp.element, pet.element());
        pet
    }

    pub fn species(&self) -> &'static Species {
        &species::SPECIES[self.species]
    }

    pub fn element(&self) -> Element {
        self.variant.unwrap_or_else(|| self.species().element)
    }

    /// Базовая стихия вида (до светлой ветки).
    pub fn base_element(&self) -> Element {
        self.species().element
    }

    /// Имя для отображения: кличка, иначе видовое имя стадии.
    pub fn display_name(&self) -> &str {
        if self.nickname.is_empty() {
            self.species().name(self.stage, self.hate)
        } else {
            &self.nickname
        }
    }

    pub fn species_name(&self) -> &'static str {
        self.species().name(self.stage, self.hate)
    }

    pub fn stage_label(&self) -> &'static str {
        stage_name(self.stage)
    }

    pub fn stats(&self) -> Stats {
        let s = self.species();
        let sm = stage_mult(self.stage);
        let lm = 1.0 + 0.07 * (self.level.saturating_sub(1)) as f32;
        let iv = |i: usize| 1.0 + self.ivs[i] as f32 * 0.03;
        let art = self.artifact.and_then(crate::data::artifact);
        let bonus = |v: f32| 1.0 + v / 100.0;
        let (b_hp, b_atk, b_def, b_spd) = match art {
            Some(a) => (bonus(a.hp), bonus(a.atk), bonus(a.def), bonus(a.spd)),
            None => (1.0, 1.0, 1.0, 1.0),
        };
        // злые питомцы сильнее, наследие — тоже
        let (h_hp, h_atk, h_def, h_spd) = if self.hate {
            (1.12, 1.20, 1.08, 1.05)
        } else {
            (1.0, 1.0, 1.0, 1.0)
        };
        let lin = 1.0 + self.lineage.clamp(0.0, 0.3);
        let (r_atk, r_def) = match self.role {
            Some(Role::Warrior) => (1.08, 1.0),
            Some(Role::Guardian) => (1.0, 1.08),
            Some(Role::Mage) => (1.05, 1.0),
            _ => (1.0, 1.0),
        };
        let (b_hp, b_atk, b_def, b_spd) = (
            b_hp * h_hp * lin,
            b_atk * h_atk * lin * r_atk,
            b_def * h_def * lin * r_def,
            b_spd * h_spd * lin,
        );
        Stats {
            hp: (s.base_hp() as f32 * sm * lm * iv(0) * b_hp) as i32 + 12,
            atk: ((s.base_atk() as f32 * sm * lm * iv(1) * b_atk) as i32).max(1),
            def: (s.base_def() as f32 * sm * lm * iv(2) * b_def) as i32,
            spd: ((s.base_spd() as f32 * sm * lm * iv(3) * b_spd) as i32).max(1),
        }
    }

    /// Дополнительный шанс критического удара от реликвии (в процентах).
    pub fn crit_bonus(&self) -> f32 {
        let art = self
            .artifact
            .and_then(crate::data::artifact)
            .map(|a| a.crit)
            .unwrap_or(0.0);
        let role = if self.role == Some(Role::Assassin) {
            6.0
        } else {
            0.0
        };
        art + role
    }

    /// Стартовая энергия с учётом роли.
    pub fn start_energy(&self) -> i32 {
        match self.role {
            Some(Role::Tactician) => 75,
            Some(Role::Mage) => 65,
            _ => 60,
        }
    }

    /// Выбрать роль по юному опыту. Боевой путь — 80%, если дрался больше,
    /// собирательный — 80%, если больше ходил в походы.
    pub fn choose_role(&mut self, rng: &mut crate::rng::Rng) {
        if self.role.is_some() {
            return;
        }
        let battles = self.juvenile_battles as f32;
        let hours = self.juvenile_expedition_secs as f32 / 3600.0;
        let combat = if battles + hours < 0.5 {
            rng.chance(50.0)
        } else if battles >= hours {
            rng.chance(80.0)
        } else {
            !rng.chance(80.0)
        };
        if combat {
            self.role = Some(*rng.pick(&Role::COMBAT));
        } else {
            // собиратель чаще выбирает роль под свою любимую еду
            let preferred = match self.fav_category {
                FoodCategory::Meat => Role::Hunter,
                FoodCategory::Vegetables | FoodCategory::Fruits => Role::Forager,
                FoodCategory::Grains => Role::Farmer,
                FoodCategory::Sweets => Role::Confectioner,
            };
            self.role = Some(if rng.chance(60.0) {
                preferred
            } else {
                *rng.pick(&Role::GATHER)
            });
        }
    }

    /// Вкусовые предпочтения: (категория, конкретный продукт).
    pub fn favorite_food(&self) -> (FoodCategory, &'static crate::data::FoodDef) {
        let item = FOODS
            .get(self.fav_item as usize)
            .unwrap_or_else(|| crate::data::foods_by_category(self.fav_category)[0]);
        (self.fav_category, item)
    }

    /// Любимое блюдо с кухни.
    pub fn favorite_dish(&self) -> &'static crate::data::DishDef {
        &DISHES[(self.fav_dish as usize) % DISHES.len()]
    }

    /// Продукт, который питомец ненавидит.
    pub fn hated_food(&self) -> &'static crate::data::FoodDef {
        &FOODS[(self.hate_item as usize) % FOODS.len()]
    }

    /// Номер яруса личного приёма (набор заполняется к прайм-форме).
    pub fn own_turn(&self) -> usize {
        ((self.id as u32) ^ self.species as u32) as usize % 3
    }

    pub fn power(&self) -> i32 {
        self.stats().power()
    }

    pub fn mood(&self) -> Mood {
        if self.asleep {
            Mood::Asleep
        } else if self.sick || self.care.health < 25.0 {
            Mood::Sick
        } else if self.hate && self.hate_meter > 60.0 {
            Mood::Hateful
        } else if self.care.joy > 65.0 {
            Mood::Happy
        } else if self.care.joy < 30.0 {
            Mood::Sad
        } else {
            Mood::Content
        }
    }

    /// Средний уровень ухода — используется в расчёте походов и эволюции.
    pub fn care_quality(&self) -> f32 {
        (self.care.satiety + self.care.hydration + self.care.hygiene) / 3.0
    }

    pub fn age_secs(&self, now: u64) -> u64 {
        now.saturating_sub(self.born_at)
    }

    /// Требования следующей стадии и то, что уже выполнено.
    pub fn evolution_progress(&self, now: u64) -> Option<(EvolutionReq, bool)> {
        let req = evolution_requirements(self.stage);
        let age = self.age_secs(now);
        let combat_ok = self.battles_won >= req.wins_or_expedition
            || self.expedition_secs >= req.expedition_secs;
        let ok =
            self.stage < MAX_STAGE && age >= req.age_secs && combat_ok && self.level >= req.level;
        Some((req, ok))
    }

    pub fn is_ready_to_evolve(&self) -> bool {
        self.is_ready_to_evolve_at(crate::time::now_secs())
    }

    pub fn is_ready_to_evolve_at(&self, now: u64) -> bool {
        self.evolution_progress(now)
            .map(|(_, ok)| ok)
            .unwrap_or(false)
    }

    /// Дополнительная плата за эволюцию: (кристаллы, эссенция).
    pub fn evolution_cost(&self) -> (u32, u32) {
        match self.stage {
            4 => (2, 0),
            5 => (6, 4),
            _ => (0, 0),
        }
    }

    /// Вероятность, что питомец не послушается и применит другой приём.
    /// Растёт от уровня ненависти и падает от привязанности.
    pub fn chaos_chance(&self) -> f32 {
        if !self.hate {
            return 0.0;
        }
        let base = self.hate_meter * 0.006;
        let loyalty = self.bond * 0.002;
        (base - loyalty).clamp(0.05, 0.65)
    }

    /// Шанс, что ненавидящий питомец просто откажется действовать.
    pub fn disobey_chance(&self) -> f32 {
        if !self.hate {
            return 0.0;
        }
        ((self.hate_meter - 60.0).max(0.0) * 0.004).clamp(0.0, 0.30)
    }

    /// Может ли питомец идти в бой.
    pub fn can_battle(&self) -> Result<(), &'static str> {
        if self.stage < 2 {
            return Err("Питомец ещё слишком мал для боёв");
        }
        if self.sick {
            return Err("Питомец болеет — сначала вылечите");
        }
        if self.care.health < 20.0 {
            return Err("Питомец слишком слаб для боя");
        }
        if self.care.vigor < 5.0 {
            return Err("Питомец вымотан, дайте ему отдохнуть");
        }
        if self.asleep {
            return Err("Питомец спит — разбудите его");
        }
        Ok(())
    }

    pub fn can_expedition(&self) -> Result<(), &'static str> {
        if self.stage < 2 {
            return Err("Слишком мал для похода");
        }
        if self.sick {
            return Err("Больной питомец не дойдёт");
        }
        if self.care.satiety < 25.0 || self.care.hydration < 25.0 {
            return Err("Питомец голоден или хочет пить");
        }
        if self.care.health < 35.0 {
            return Err("Слишком плохое самочувствие");
        }
        Ok(())
    }

    /// Добавить опыт с учётом максимального уровня. Возвращает новые уровни.
    pub fn gain_exp(&mut self, amount: u32) -> Vec<u32> {
        let mut gained = Vec::new();
        self.exp = self.exp.saturating_add(amount);
        self.total_exp = self.total_exp.saturating_add(amount as u64);
        while self.level < MAX_LEVEL && self.exp >= exp_needed(self.level) {
            self.exp -= exp_needed(self.level);
            self.level += 1;
            gained.push(self.level);
        }
        if self.level >= MAX_LEVEL {
            self.exp = 0;
        }
        gained
    }

    /// Выдать все доступные приёмы. Возвращает названия новых.
    pub fn refresh_abilities(&mut self) -> Vec<&'static str> {
        let previous: Vec<&'static str> = self.abilities.iter().map(|a| a.id).collect();
        let kit = self.build_kit();
        let mut next: Vec<AbilityInstance> = Vec::new();
        let mut learned = Vec::new();
        for def in kit {
            // сохраняем прокачанные уровни уже знакомых приёмов
            let level = self
                .abilities
                .iter()
                .find(|a| a.id == def.id)
                .map(|a| a.level)
                .unwrap_or(1);
            if !previous.contains(&def.id) {
                learned.push(def.name);
            }
            next.push(AbilityInstance {
                id: def.id,
                level,
            });
        }
        self.abilities = next;
        self.kit_level = self.level;
        learned
    }

    /// Собрать набор приёмов на текущем уровне.
    ///
    /// До прайм-формы слотов меньше: младенец пользуется одним приёмом,
    /// подросток двумя, «рассвет сил» тремя. На каждом шаге набор
    /// пересобирается детерминированно от вечного id питомца, поэтому
    /// личный приём может появиться на любом уровне: он не «первый по
    /// списку», а выпадает в случайный слот.
    pub fn build_kit(&self) -> Vec<&'static AbilityDef> {
        if self.stage < 2 {
            return Vec::new();
        }
        // Слоты открываются и по стадии, и по уровню: младенец обходится
        // одним приёмом, подросток двумя, «рассвет сил» и прайм — тремя.
        const SLOT_LEVELS: [u32; 3] = [1, 10, 22];
        let stage_slots = match self.stage {
            0..=2 => 1,
            3 => 2,
            _ => 3,
        };
        let by_level = SLOT_LEVELS.iter().filter(|l| **l <= self.level).count();
        let slots = stage_slots.min(by_level);
        if slots == 0 {
            return Vec::new();
        }
        let element = self.element();
        let mut pool: Vec<&'static AbilityDef> = abilities::ABILITIES
            .iter()
            .filter(|def| {
                def.species.is_none()
                    && def.element == element
                    && def.hate_only == self.hate
                    && def.learn_level <= self.level
                    && def.stage_req <= self.stage
            })
            .collect();
        let own: Vec<&'static AbilityDef> = crate::data::own::own_abilities(self.species)
            .iter()
            .filter(|def| def.learn_level <= self.level && def.stage_req <= self.stage)
            .collect();
        pool.extend(own.iter().copied());
        // Порядок зависит только от личности питомца, но не от уровня,
        // поэтому набор не «прыгает» при каждом повышении уровня.
        let mut rng = crate::rng::Rng::new(
            self.id
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .wrapping_add((self.species as u64) << 32),
        );
        for i in (1..pool.len()).rev() {
            let j = rng.pick_index(i + 1);
            pool.swap(i, j);
        }
        let mut chosen: Vec<&'static AbilityDef> = pool.iter().take(slots).copied().collect();
        // хотя бы один личный приём, если он вообще доступен
        let has_own = chosen.iter().any(|d| d.species.is_some());
        if !has_own {
            if let Some(replacement) = own.last() {
                if let Some(slot) = chosen.last_mut() {
                    *slot = replacement;
                } else {
                    chosen.push(replacement);
                }
            }
        }
        chosen
    }

    pub fn knows(&self, id: &str) -> bool {
        self.abilities.iter().any(|a| a.id == id)
    }

    /// Убрать приёмы, которые больше не доступны (например, при переходе в тёмную ветку).
    pub fn prune_abilities(&mut self) {
        let element = self.element();
        self.abilities.retain(|a| {
            abilities::ability(a.id)
                .map(|def| def.element == element && def.hate_only == self.hate)
                .unwrap_or(false)
        });
    }

    /// Суммарный бонус от игрушек (уменьшение падения настроения).
    pub fn toy_bonus(&self, owned_toys: &[String]) -> f32 {
        let mut bonus = 0.0;
        for id in owned_toys {
            if let Some(toy) = TOYS.iter().find(|t| t.id == id) {
                bonus += toy.passive;
            }
        }
        bonus.min(0.5)
    }

    /// Тик ухода. `hours` — сколько реальных часов прошло.
    pub fn tick_care(&mut self, hours: f32, toy_bonus: f32) -> CareReport {
        let mut report = CareReport::default();
        if hours <= 0.0 {
            return report;
        }
        let rest = if self.asleep { 0.55 } else { 1.0 };
        self.care.satiety -= 7.0 * rest * hours;
        self.care.hydration -= 9.0 * rest * hours;
        self.care.joy -= 5.5 * (1.0 - toy_bonus.clamp(0.0, 0.6)) * hours;
        self.care.hygiene -= 4.0 * hours;
        // сон восстанавливает бодрость втрое быстрее, чем раньше:
        // питомец не должен просыпаться уставшим
        self.care.vigor += if self.asleep {
            42.0 * hours
        } else {
            -3.0 * hours
        };

        let starving = self.care.satiety < 15.0 || self.care.hydration < 15.0;
        let dirty = self.care.hygiene < 15.0;
        let exhausted = self.care.vigor < 15.0;

        if starving || dirty || exhausted {
            self.care.health -= 4.0 * hours;
            self.hate_meter += 0.8 * hours;
            self.neglect_secs += hours as f64 * 3600.0;
            report.critical = true;
        } else if self.sick {
            self.care.health -= 1.5 * hours;
        } else {
            self.care.health += 2.4 * hours;
        }

        // забота о настроении
        if self.care.joy < 25.0 {
            self.hate_meter += 0.35 * hours;
        } else if self.care.joy > 65.0 && self.care.satiety > 60.0 && self.care.hydration > 60.0 {
            self.bond += 0.35 * hours;
            report.bond_gained = 0.35 * hours;
        }

        if starving {
            self.hate_meter += 0.5 * hours;
        }
        if self.care.joy < 25.0 && self.care.satiety < 50.0 {
            self.neglect_secs += hours as f64 * 1800.0;
        }
        if !report.critical && self.care.average() > 65.0 {
            self.neglect_secs = (self.neglect_secs - hours as f64 * 1200.0).max(0.0);
        }
        // через 3–4 дня плохого ухода питомец уходит в злую ветку
        if !self.hate && self.neglect_secs >= self.hate_trigger_secs as f64 {
            self.hate = true;
            self.variant = None;
            report.became_hate = true;
        }

        // болезнь
        if !self.sick && self.care.health < 40.0 {
            self.sick = true;
            report.sick_started = true;
            self.hate_meter += 1.0;
        }
        if self.sick && self.care.health > 70.0 {
            self.sick = false;
            report.recovered = true;
        }
        if self.care.health <= 0.0 {
            report.collapsed = true;
        }

        // отношения меняются медленно
        if !report.critical && self.care.health > 70.0 && self.care.joy > 55.0 {
            self.hate_meter -= 0.4 * hours;
        }

        self.bond = self.bond.clamp(0.0, 100.0);
        self.hate_meter = self.hate_meter.clamp(0.0, 100.0);
        self.care.clamp();
        report.hate_gained = self.hate_meter;
        report
    }

    /// Пересчитать стадию и ветку. Возвращает описание того, что изменилось.
    /// Нужно ли выбрать светлую ветку при следующей эволюции.
    pub fn needs_branch_choice(&self) -> bool {
        self.stage == 4
            && self.level >= evolution_level(4).unwrap_or(99)
            && !self.hate
            && self.variant.is_none()
            && self.hate_meter < 55.0
            && self.species().has_branches()
    }

    /// Доступные стихии прайм-формы: родная и светлые ветки.
    pub fn branch_options(&self) -> Vec<Element> {
        let sp = self.species();
        let mut out = vec![sp.element];
        for b in sp.branches {
            if !out.contains(b) {
                out.push(*b);
            }
        }
        out
    }

    /// Пересчитать стадию и ветку. Возвращает описание того, что изменилось.
    /// `branch` — выбранная стихия прайм-формы (только для легендарных).
    pub fn evolve_with(&mut self, branch: Option<Element>) -> Option<String> {
        self.evolve_with_at(branch, crate::time::now_secs())
    }

    pub fn evolve_with_at(&mut self, branch: Option<Element>, now: u64) -> Option<String> {
        if !self.is_ready_to_evolve_at(now) {
            return None;
        }
        if self.needs_branch_choice() {
            let options = self.branch_options();
            match branch {
                Some(el) if options.contains(&el) => {
                    self.variant = Some(el);
                }
                _ => return None,
            }
        } else if branch.is_some() && !self.species().has_branches() {
            return None;
        }
        let old_name = self.species_name().to_string();
        let old_element = self.element();
        let old_stage = self.stage;
        let goes_dark = false;
        if self.stage < MAX_STAGE {
            self.stage += 1;
        }
        self.prune_abilities();
        let learned = self.refresh_abilities();
        let new_name = self.species_name().to_string();
        let new_element = self.element();
        let mut msg = format!(
            "Эволюция: {} → {} (стадия «{}»)",
            old_name,
            new_name,
            stage_name(self.stage)
        );
        if new_element != old_element {
            msg.push_str(&format!(
                "\n  Стихия меняется: {} → {}!",
                old_element.name(),
                new_element.name()
            ));
        }
        if goes_dark {
            msg.push_str("\n  Путь ненависти открыт: характер и способности изменились!");
        }
        if !learned.is_empty() {
            msg.push_str(&format!("\n  Новые приёмы: {}", learned.join(", ")));
        }
        if self.stage == old_stage {
            msg.push_str("\n  Это уже предельная форма.");
        }
        Some(msg)
    }

    /// Обычная эволюция (без выбора ветки).
    pub fn evolve(&mut self) -> Option<String> {
        self.evolve_with(None)
    }

    /// Проверка, что питомец не «убежал» от полного запущения.
    pub fn has_run_away(&self) -> bool {
        self.care.health <= 0.0 && self.hate_meter >= 90.0
    }

    /// Строка для списка питомцев.
    pub fn summary_line(&self) -> String {
        format!(
            "{} [{}] ур.{} {}",
            self.display_name(),
            self.element().symbol(),
            self.level,
            self.stage_label()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pet_for(element: Element) -> Pet {
        let idx = species::SPECIES
            .iter()
            .position(|s| s.element == element)
            .unwrap();
        Pet::new(1, idx, [5, 5, 5, 5], 0)
    }

    #[test]
    fn baby_knows_basic_ability() {
        let p = pet_for(Element::Fire);
        assert_eq!(p.stage, 2);
        assert!(p.knows("fire_spark"));
        assert!(!p.knows("fire_hate"));
        assert_eq!(p.abilities.len(), 1);
    }

    #[test]
    fn levels_unlock_abilities_by_stage() {
        let mut p = pet_for(Element::Water);
        p.level = 22;
        p.stage = 4;
        p.refresh_abilities();
        // «рассвет сил» и 22-й уровень дают три слота
        assert_eq!(p.abilities.len(), 3);
        assert!(p.abilities.iter().all(|a| a.def().element == Element::Water));
        assert!(!p.knows("water_ice"), "ульта требует прайм-формы");
        // на всех слотах приёмы не повторяются
        let mut ids: Vec<&str> = p.abilities.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 3);
    }

    #[test]
    fn prime_form_gets_three_abilities_with_one_own() {
        for idx in [0usize, 5, 40, 77, (crate::data::SPECIES.len() - 1)] {
            let mut p = Pet::new(1000 + idx as u64, idx, [5; 4], 0);
            p.stage = 5;
            p.level = 40;
            p.refresh_abilities();
            assert_eq!(p.abilities.len(), 3, "у вида {} не три приёма", idx);
            let own = p
                .abilities
                .iter()
                .filter(|a| a.def().species.is_some())
                .count();
            assert!(own >= 1, "у вида {} нет личного приёма в наборе", idx);
        }
    }

    #[test]
    fn own_ability_may_appear_in_any_slot_and_only_from_level() {
        // в юном возрасте личных приёмов ещё нет — они вводятся по уровню
        let mut young = Pet::new(7, 3, [3; 4], 0);
        young.stage = 2;
        young.level = 1;
        young.refresh_abilities();
        assert!(young.abilities.iter().all(|a| a.def().species.is_none()));

        // к прайм-форме личный приём может стоять любым по счёту
        let mut slots = [false; 3];
        for id in 0..400u64 {
            let mut p = Pet::new(id, 9, [4; 4], 0);
            p.stage = 5;
            p.level = 40;
            p.refresh_abilities();
            for (i, a) in p.abilities.iter().enumerate() {
                if a.def().species.is_some() {
                    slots[i] = true;
                }
            }
        }
        assert!(slots.iter().all(|v| *v), "личный приём должен попадать в любую позицию");
    }

    #[test]
    fn kit_survives_level_ups_and_keeps_upgrades() {
        let mut p = Pet::new(42, 12, [6; 4], 0);
        p.stage = 5;
        p.level = 40;
        p.refresh_abilities();
        p.abilities[0].level = 3;
        let first = p.abilities[0].id;
        p.level = 41;
        p.refresh_abilities();
        assert!(p.knows(first));
        assert_eq!(p.abilities[0].level, 3, "прокачка приёма сохраняется");
    }

    #[test]
    fn exp_levels_up_and_caps() {
        let mut p = pet_for(Element::Air);
        let gained = p.gain_exp(500);
        assert!(!gained.is_empty());
        assert_eq!(p.level, gained.last().copied().unwrap());
        p.gain_exp(u32::MAX);
        assert_eq!(p.level, MAX_LEVEL);
        assert_eq!(p.exp, 0);
    }

    #[test]
    fn stats_grow_with_stage_level_and_ivs() {
        let mut weak = pet_for(Element::Earth);
        weak.ivs = [0; 4];
        let before = weak.stats();
        weak.level = 20;
        weak.stage = 4;
        let after = weak.stats();
        assert!(after.hp > before.hp && after.atk > before.atk);
        assert!(after.power() > before.power());
    }

    #[test]
    fn evolution_needs_level() {
        let mut p = pet_for(Element::Metal);
        p.battles_won = 2;
        assert!(!p.is_ready_to_evolve());
        p.level = evolution_level(2).unwrap();
        assert!(p.is_ready_to_evolve());
        p.level = 10;
        p.evolve();
        assert_eq!(p.stage, 3);
        // на подростке открывается второй слот, но какой именно приём
        // попадёт в набор — решает личность питомца
        assert_eq!(p.abilities.len(), 2);
        assert!(p.abilities.iter().all(|a| a.def().element == Element::Metal));
    }

    #[test]
    fn hate_path_switches_names_and_abilities() {
        let mut p = pet_for(Element::Light);
        p.level = 10;
        p.hate_meter = 80.0;
        p.bond = 5.0;
        p.stage = 3;
        p.neglect_secs = p.hate_trigger_secs as f64 + 1.0;
        p.care.satiety = 2.0;
        p.care.hydration = 2.0;
        p.care.hygiene = 2.0;
        let report = p.tick_care(0.01, 0.0);
        assert!(report.became_hate, "запущение должно уводить в зло");
        p.prune_abilities();
        p.refresh_abilities();
        assert!(p.knows("light_hate"));
        assert!(!p.abilities.iter().any(|a| a.id == "light_ray"));
        assert!(p.chaos_chance() > 0.0);
        assert_eq!(p.display_name(), "Меркнущий");
    }

    #[test]
    fn neglect_makes_pet_sick_and_collapses() {
        let mut p = pet_for(Element::Toxic);
        p.care.satiety = 5.0;
        p.care.hydration = 5.0;
        p.care.hygiene = 5.0;
        let mut collapsed = false;
        for _ in 0..200 {
            let r = p.tick_care(1.0, 0.0);
            collapsed |= r.collapsed;
        }
        assert!(collapsed);
        assert!(p.sick);
        assert!(p.hate_meter > 50.0);
        assert!(p.has_run_away());
    }

    #[test]
    fn good_care_builds_bond() {
        let mut p = pet_for(Element::Love);
        p.care = Care {
            satiety: 95.0,
            hydration: 95.0,
            joy: 95.0,
            hygiene: 95.0,
            vigor: 95.0,
            health: 95.0,
        };
        for _ in 0..10 {
            p.tick_care(1.0, 0.2);
            p.care.joy = 95.0;
            p.care.satiety = 95.0;
            p.care.hydration = 95.0;
            p.care.hygiene = 95.0;
        }
        assert!(p.bond > 20.0);
        assert!(p.mood() == Mood::Happy);
    }

    #[test]
    fn young_experience_picks_role_with_bias() {
        let mut rng = crate::rng::Rng::new(77);
        let mut combat = 0;
        for _ in 0..200 {
            let mut p = pet_for(Element::Fire);
            p.juvenile_battles = 10;
            p.juvenile_expedition_secs = 0;
            p.choose_role(&mut rng);
            if !p.role.unwrap().is_gather() {
                combat += 1;
            }
        }
        assert!(
            (110..=190).contains(&combat),
            "80% боевых, получено {}",
            combat
        );

        let mut gather = 0;
        for _ in 0..200 {
            let mut p = pet_for(Element::Water);
            p.juvenile_battles = 0;
            p.juvenile_expedition_secs = 5 * 3600;
            p.choose_role(&mut rng);
            if p.role.unwrap().is_gather() {
                gather += 1;
            }
        }
        assert!(
            (110..=190).contains(&gather),
            "80% собирателей, получено {}",
            gather
        );
    }

    #[test]
    fn favorite_food_is_valid() {
        let p = pet_for(Element::Nature);
        let (cat, item) = p.favorite_food();
        assert_eq!(cat, p.fav_category);
        assert_eq!(item.category, cat);
        assert_eq!(item.id, crate::data::FOODS[p.fav_item as usize].id);
    }

    #[test]
    fn ability_upgrade_costs_are_rising() {
        let inst = AbilityInstance {
            id: "fire_spark",
            level: 1,
        };
        let (a, _) = inst.upgrade_cost().unwrap();
        let inst5 = AbilityInstance {
            id: "fire_spark",
            level: 5,
        };
        assert!(inst5.upgrade_cost().is_none());
        assert!(a > 0);
    }
}

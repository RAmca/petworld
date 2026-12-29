//! Состояние игры и все действия игрока.
//!
//! Модуль сознательно не знает ничего про терминал: интерфейс в `ui` просто
//! дёргает методы и печатает результат. Так игровую логику можно тестировать
//! и прогонять без интерактива.

use std::collections::HashSet;

use crate::battle::{Battle, BattleKind, Outcome};
use crate::chronicle::{Chronicle, Kind as NoteKind};
use crate::data::food::{FoodCategory, FOODS};
use crate::data::items::{
    egg_price, Potion, PotionEffect, Resource, EXPEDITIONS, EXPEDITION_DURATIONS,
};
use crate::data::species::Rarity;
use crate::data::ZONES;
use crate::egg::Egg;
use crate::element::Element;
use crate::events::{
    EventBonus, WorldEvent, EVENTS, EVENT_CHANCE, EVENT_ROLL_MAX_SECS, EVENT_ROLL_MIN_SECS,
};
use crate::expedition::Expedition;
use crate::inventory::Inventory;
use crate::letters::Letter;
use crate::pet::{exp_needed, Pet, MAX_STAGE};
use crate::rng::Rng;
use crate::shop::{OfferKind, Shop};
use crate::time::now_secs;
use crate::trek::{Gear, Trek};

pub const MAX_PETS: usize = 24;
pub const MAX_EGGS: usize = 3;
pub const SQUAD_MAX: usize = 3;
pub const MAX_SQUADS: usize = 5;
pub const LOG_LINES: usize = 60;
/// Сколько часов оффлайна отыгрывается по уходу (походы и яйца идут без ограничений).
pub const OFFLINE_CAP_HOURS: f32 = 12.0;
/// Перерыв между скрещиваниями в алтаре.
pub const BREED_COOLDOWN: u64 = 24 * crate::time::HOUR;
/// Перерыв между ритуалами стихии.
pub const RITUAL_COOLDOWN: u64 = 90 * crate::time::MINUTE;

#[derive(Clone, Debug)]
pub struct Squad {
    pub name: String,
    pub members: Vec<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub battles_won: u32,
    pub battles_lost: u32,
    pub eggs_hatched: u32,
    pub evolutions: u32,
    pub expeditions: u32,
    pub coins_earned: u64,
    pub bosses_beaten: Vec<usize>,
    pub rare_bosses_beaten: Vec<usize>,
}

/// Сколько детей уже дала конкретная пара (не больше двух за всё время).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairRecord {
    pub a: u64,
    pub b: u64,
    pub children: u8,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub name: String,
    pub inventory: Inventory,
}

#[derive(Clone, Debug)]
pub struct GameState {
    pub player: Player,
    pub pets: Vec<Pet>,
    pub eggs: Vec<Egg>,
    pub squads: Vec<Squad>,
    pub active_squad: usize,
    pub expeditions: Vec<Expedition>,
    pub shop: Shop,
    pub battle: Option<Battle>,
    pub battle_rewards_applied: bool,
    pub last_tick: u64,
    pub created_at: u64,
    pub next_id: u64,
    pub log: Vec<String>,
    pub stats: Stats,
    pub rng: Rng,
    /// Текущее мировое событие.
    pub event: Option<WorldEvent>,
    pub next_event_roll: u64,
    pub last_event_kind: Option<usize>,
    pub breeding_ready_at: u64,
    pub ritual_ready_at: u64,
    pub bred_pairs: Vec<PairRecord>,
    /// Живая лента событий про отряд.
    pub chronicle: Chronicle,
    /// Снаряжение для далёких походов.
    pub kit: Gear,
    /// Письма соседей.
    pub mail: Vec<Letter>,
    pub last_letter_at: u64,
    pub letter_seed: u64,
    /// Далёкие походы в пути.
    pub treks: Vec<Trek>,
    /// Когда придёт следующее письмо.
    pub next_letter_at: u64,
    /// Выданные займы: (срок возврата, ресурс, сколько).
    pub debts: Vec<(u64, Resource, u32)>,
    /// Учёт писем за сутки: номер суток и сколько уже пришло.
    pub letter_day: u64,
    pub letters_today: u32,
    /// Итог последнего оффлайн-периода, показывается на главном экране.
    pub offline_report: Vec<String>,
}

impl GameState {
    pub fn new(player_name: &str) -> GameState {
        let now = now_secs();
        let mut gs = GameState {
            player: Player {
                name: player_name.to_string(),
                inventory: Inventory::starting(),
            },
            pets: Vec::new(),
            eggs: Vec::new(),
            squads: vec![Squad {
                name: "Основной".to_string(),
                members: Vec::new(),
            }],
            active_squad: 0,
            expeditions: Vec::new(),
            shop: Shop::empty(),
            battle: None,
            battle_rewards_applied: false,
            last_tick: now,
            created_at: now,
            next_id: 1,
            log: Vec::new(),
            stats: Stats::default(),
            rng: Rng::from_time(),
            event: None,
            next_event_roll: now + 4 * crate::time::MINUTE,
            last_event_kind: None,
            breeding_ready_at: 0,
            ritual_ready_at: 0,
            bred_pairs: Vec::new(),
            chronicle: Chronicle::new(),
            kit: Gear::starting(),
            mail: Vec::new(),
            last_letter_at: now,
            letter_seed: 0x2545_F491_4F6C_DD1D,
            treks: Vec::new(),
            next_letter_at: 0,
            debts: Vec::new(),
            letter_day: 0,
            letters_today: 0,
            offline_report: Vec::new(),
        };
        // стартовое яйцо вылупляется почти сразу — чтобы не ждать 15 минут
        let starter_id = gs.new_id();
        let mut starter = Egg::new(starter_id, Rarity::Common, &mut gs.rng, now, &[], 1.0);
        // первое яйцо высиживается почти сразу, чтобы игрок не ждал полчаса
        starter.ready_at = now + 60;
        gs.eggs.push(starter);
        gs.player.inventory.add_potion(Potion::Incubator, 1);
        for (id, n) in [
            ("chicken", 2),
            ("carrot", 2),
            ("apple", 2),
            ("rice", 2),
            ("honey", 1),
        ] {
            if let Some(i) = crate::data::food_index(id) {
                gs.player.inventory.add_food(i, n);
            }
        }
        gs.shop.ensure_fresh(now);
        gs.log
            .push("Добро пожаловать в Петровский мир!".to_string());
        gs.log
            .push("Яйцо уже в инкубаторе. Загляните в «Инкубатор» через минуту.".to_string());
        gs
    }

    // ------------------------------------------------------------ утилиты ---

    pub fn new_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn log(&mut self, line: impl Into<String>) {
        self.log.push(line.into());
        if self.log.len() > LOG_LINES {
            self.log.remove(0);
        }
    }

    pub fn pet(&self, id: u64) -> Option<&Pet> {
        self.pets.iter().find(|p| p.id == id)
    }

    pub fn pet_mut(&mut self, id: u64) -> Option<&mut Pet> {
        self.pets.iter_mut().find(|p| p.id == id)
    }

    pub fn squad_pets(&self) -> Vec<&Pet> {
        let Some(squad) = self.active_squad_ref() else {
            return Vec::new();
        };
        squad
            .members
            .iter()
            .filter_map(|id| self.pet(*id))
            .collect()
    }

    pub fn squad_ids(&self) -> Vec<u64> {
        self.active_squad_ref()
            .map(|s| s.members.clone())
            .unwrap_or_default()
    }

    /// Активный отряд. Индекс может устареть (загрузка старого сейва, ручная
    /// правка файла), поэтому вместо `len() - 1` — мягкий откат к последнему.
    pub fn active_squad_ref(&self) -> Option<&Squad> {
        self.squads
            .get(self.active_squad)
            .or_else(|| self.squads.last())
    }

    pub fn pets_on_expedition(&self) -> HashSet<u64> {
        self.expeditions
            .iter()
            .flat_map(|e| e.members.iter().copied())
            .collect()
    }

    /// Члены активного отряда (в порядке состава).
    pub fn squad_members(&self) -> Vec<u64> {
        self.squads
            .get(self.active_squad)
            .map(|s| s.members.clone())
            .unwrap_or_default()
    }

    pub fn pet_available(&self, id: u64) -> bool {
        !self.pets_on_expedition().contains(&id)
    }

    pub fn squad_avg_level(&self) -> f32 {
        let pets = self.squad_pets();
        if pets.is_empty() {
            return 0.0;
        }
        pets.iter().map(|p| p.level as f32).sum::<f32>() / pets.len() as f32
    }

    pub fn eggs_ready(&self, now: u64) -> usize {
        self.eggs.iter().filter(|e| e.is_ready(now)).count()
    }

    /// Питомцы, которым пора эволюционировать.
    pub fn ready_to_evolve(&self) -> Vec<u64> {
        self.pets
            .iter()
            .filter(|p| p.is_ready_to_evolve() && p.stage < MAX_STAGE)
            .map(|p| p.id)
            .collect()
    }

    // -------------------------------------------------------------- время ---

    /// Прожить реальное время. Возвращает строки для журнала.
    pub fn tick(&mut self, now: u64) -> Vec<String> {
        let mut events = Vec::new();
        if now <= self.last_tick {
            self.shop.ensure_fresh(now);
            return events;
        }
        let mut elapsed = now - self.last_tick;
        let real_elapsed = elapsed;
        self.last_tick = now;
        // ограничиваем «голодный» оффлайн, но не забываем про него совсем
        let care_secs = elapsed.min((OFFLINE_CAP_HOURS * 3600.0) as u64);
        if elapsed > care_secs {
            events.push(format!(
                "Вас не было очень долго — питомцы пережили только {} часов в одиночестве.",
                OFFLINE_CAP_HOURS as u32
            ));
            elapsed = care_secs;
        }
        let hours = elapsed as f32 / 3600.0;
        // сколько реального времени прошло с прошлого визита (для запущения)
        let real_hours = (real_elapsed as f32 / 3600.0).max(hours);
        let toy_bonus = self.player.inventory.toy_bonus();

        if hours > 0.01 {
            let mut sick = Vec::new();
            let mut recovered = Vec::new();
            let mut collapsed = Vec::new();
            let mut went_dark: Vec<u64> = Vec::new();
            for pet in self.pets.iter_mut() {
                let mut report = pet.tick_care(hours, toy_bonus);
                if report.sick_started {
                    sick.push(pet.display_name().to_string());
                }
                if report.recovered {
                    recovered.push(pet.display_name().to_string());
                }
                if report.collapsed {
                    collapsed.push(pet.display_name().to_string());
                }
                // долгое отсутствие без ухода тоже считается запущением
                if !pet.hate
                    && real_hours > hours + 0.5
                    && (pet.care.satiety < 35.0 || pet.care.hydration < 35.0 || pet.care.joy < 35.0)
                {
                    pet.neglect_secs += (real_hours - hours) as f64 * 3600.0 * 0.7;
                    if pet.neglect_secs >= pet.hate_trigger_secs as f64 {
                        pet.hate = true;
                        pet.variant = None;
                        pet.prune_abilities();
                        pet.refresh_abilities();
                        report.became_hate = true;
                    }
                }
                if report.became_hate {
                    pet.prune_abilities();
                    pet.refresh_abilities();
                    went_dark.push(pet.id);
                }
            }
            for id in went_dark {
                let name = self
                    .pet(id)
                    .map(|p| p.display_name().to_string())
                    .unwrap_or_default();
                events.push(format!(
                    "{} сломался: обида взяла верх, и он ушёл в злую ветку!",
                    name
                ));
            }
            for name in sick {
                events.push(format!("{} заболевает.", name));
            }
            for name in recovered {
                events.push(format!("{} идёт на поправку.", name));
            }
            for name in collapsed {
                events.push(format!("{} еле держится на ногах!", name));
            }

            // питомцы, которые сбежали от полного запущения
            let run_away: Vec<u64> = self
                .pets
                .iter()
                .filter(|p| p.has_run_away())
                .map(|p| p.id)
                .collect();
            for id in run_away {
                if let Some(pos) = self.pets.iter().position(|p| p.id == id) {
                    let name = self.pets[pos].display_name().to_string();
                    self.pets.remove(pos);
                    for squad in self.squads.iter_mut() {
                        squad.members.retain(|m| *m != id);
                    }
                    let line = format!("{} пропадает без следа…", name);
                    events.push(line);
                }
            }
        }

        for line in self.settle_debts(now) {
            events.push(line);
        }
        for line in self.deliver_letters(now) {
            events.push(line);
        }

        if self.shop.ensure_fresh(now) {
            events.push("Витрины магазина обновились.".to_string());
        }

        // мировые события
        if let Some(ev) = self.event {
            if !ev.is_active(now) {
                events.push(format!("Событие «{}» закончилось.", ev.def().name));
                self.event = None;
                self.next_event_roll = now
                    + self
                        .rng
                        .range(EVENT_ROLL_MIN_SECS as i64 / 2, EVENT_ROLL_MIN_SECS as i64)
                        as u64;
            }
        }
        if self.event.is_none() && now >= self.next_event_roll {
            if self.rng.chance(EVENT_CHANCE) {
                let mut kind = self.rng.pick_index(EVENTS.len());
                if let Some(last) = self.last_event_kind {
                    if kind == last && EVENTS.len() > 1 {
                        kind = (kind + 1 + self.rng.pick_index(EVENTS.len() - 1)) % EVENTS.len();
                    }
                }
                let ev = WorldEvent::new(kind, now, &mut self.rng);
                events.push(format!("Событие «{}»: {}.", ev.def().name, ev.def().desc));
                self.last_event_kind = Some(kind);
                self.event = Some(ev);
            }
            self.next_event_roll = now
                + self
                    .rng
                    .range(EVENT_ROLL_MIN_SECS as i64, EVENT_ROLL_MAX_SECS as i64)
                    as u64;
        }

        for line in &events {
            self.log(line.clone());
        }
        self.chronicle_weather(now);
        events
    }

    /// Погода в хронике: питомец из отряда говорит, как ему живётся
    /// под дождём, в жару или под красной луной.
    fn chronicle_weather(&mut self, now: u64) {
        if !self.chronicle.ready(now) {
            return;
        }
        let Some(pet) = self.squad_voice() else {
            return;
        };
        let (name, mood) = pet;
        let weather = crate::chronicle::weather_tail(self.event.as_ref(), now);
        // Спящий питомец не разглядывает мотыльков: у него свой пул фраз.
        let pool = if mood == crate::pet::Mood::Asleep {
            crate::chronicle::sleep_lines()
        } else if weather.is_some() {
            crate::chronicle::weather_lines()
        } else {
            crate::chronicle::idle_lines()
        };
        // Повтор фразы — признак, что пул вертится вхолостую. Смотрим не одну
        // последнюю запись, а последние шесть: именно «через раз» и создавало
        // на скриншоте ощущение заевшей пластинки.
        // Окно не может быть шире пула: иначе все строки окажутся «недавними»
        // и лента замолчит навсегда.
        const WINDOW: usize = 6;
        let window = WINDOW.min(pool.len().saturating_sub(1)).max(1);
        let mut line = *self.rng.pick(pool);
        for _ in 0..6 {
            if !self.chronicle.said_recently(line, window) {
                break;
            }
            line = *self.rng.pick(pool);
        }
        if self.chronicle.said_recently(line, window) {
            return;
        }
        let tail = crate::chronicle::mood_tail(mood);
        self.chronicle.say(now, Some(&name), line, NoteKind::World, mood, tail);
    }

    /// Случайный питомец отряда — (имя, настроение).
    fn squad_voice(&mut self) -> Option<(String, crate::pet::Mood)> {
        let ids = self.squad_members();
        if ids.is_empty() {
            return None;
        }
        let id = ids[self.rng.pick_index(ids.len())];
        let pet = self.pet(id)?;
        Some((pet.display_name().to_string(), pet.mood()))
    }

    /// Выдать продукты: категории с бонусом выпадают чаще.
    pub fn grant_food(&mut self, amount: u32, bonus: &[(FoodCategory, f32)]) {
        for _ in 0..amount {
            let mut weights = [10u32; 5];
            for (cat, w) in bonus {
                weights[cat.idx()] += (w.max(0.0) * 100.0) as u32;
            }
            let cat = FoodCategory::ALL[self.rng.weighted_index(&weights)];
            let start = crate::data::food::category_start(cat);
            let idx = start + self.rng.pick_index(10);
            self.player.inventory.add_food(idx, 1);
        }
    }

    // --------------------------------------------------------------- уход ---

    fn care_step(
        &mut self,
        pet_id: u64,
        f: impl FnOnce(&mut Pet) -> Result<String, String>,
    ) -> Result<String, String> {
        self.care_step_tagged(pet_id, "", f)
    }

    /// То же, что `care_step`, но рассказывает о реакции в хронике.
    /// `action` — глагол для маленькой ремарки («feed», «pat», «wash»…).
    fn care_step_tagged(
        &mut self,
        pet_id: u64,
        action: &'static str,
        f: impl FnOnce(&mut Pet) -> Result<String, String>,
    ) -> Result<String, String> {
        let now = now_secs();
        let pet = self
            .pets
            .iter_mut()
            .find(|p| p.id == pet_id)
            .ok_or("Питомец не найден")?;
        let msg = f(pet)?;
        pet.care.clamp();
        pet.bond = pet.bond.clamp(0.0, 100.0);
        pet.hate_meter = pet.hate_meter.clamp(0.0, 100.0);
        let mood = pet.mood();
        let name = pet.display_name().to_string();
        self.log(msg.clone());
        if !action.is_empty() && self.is_in_squad(pet_id) {
            let tail = crate::chronicle::care_line(mood, action);
            let weather = crate::chronicle::weather_tail(self.event.as_ref(), now);
            self.chronicle
                .say(now, Some(&name), tail, NoteKind::Care, mood, weather);
        }
        Ok(msg)
    }

    /// В отряде ли питомец (хроника пишется только про отряд).
    pub fn is_in_squad(&self, pet_id: u64) -> bool {
        self.squads.iter().any(|s| s.members.contains(&pet_id))
    }

    /// Накормить конкретным продуктом (индекс в FOODS).
    pub fn feed_food(&mut self, pet_id: u64, food_idx: usize) -> Result<String, String> {
        let def = FOODS.get(food_idx).ok_or("Нет такого продукта")?;
        if self.player.inventory.food_count(food_idx) == 0 {
            return Err("Этого продукта нет в запасах.".into());
        }
        self.player.inventory.take_food(food_idx, 1);
        let category = def.category;
        let satiety = def.satiety;
        let joy = def.joy;
        let aversion = def.aversion;
        self.care_step_tagged(pet_id, "feed", |p| {
            p.care.satiety += satiety;
            p.care.joy += joy;
            let mut msg = format!("{} ест «{}».", p.display_name(), def.name);
            if p.hate_item as usize == food_idx {
                // самая нелюбимая еда: радость падает, растёт ненависть
                let hurt = 14.0 + aversion * 18.0;
                p.care.joy -= hurt;
                p.hate_meter = (p.hate_meter + 6.0 + aversion * 8.0).min(100.0);
                p.bond = (p.bond - 2.5).max(0.0);
                p.neglect_secs += 900.0 * (1.0 + aversion as f64);
                msg.push_str(&format!(
                    " {} морщится: «{}»? Ненавижу! Ненависть +{:.0}.",
                    p.display_name(),
                    def.name,
                    6.0 + aversion * 8.0
                ));
            } else if p.fav_item as usize == food_idx {
                p.care.joy += 20.0;
                p.bond = (p.bond + 3.0).min(100.0);
                p.hate_meter = (p.hate_meter - 1.0).max(0.0);
                msg.push_str(" Это любимое лакомство!");
            } else if p.fav_category == category {
                p.care.joy += 8.0;
                p.bond = (p.bond + 1.0).min(100.0);
                msg.push_str(" Любимая категория — доволен.");
            } else {
                p.bond = (p.bond + 0.3).min(100.0);
                // даже «никакая» еда бывает неприятной на вкус
                if aversion > 0.45 {
                    p.care.joy -= 4.0 * aversion;
                    p.hate_meter = (p.hate_meter + 1.2).min(100.0);
                    msg.push_str(" Съел без удовольствия.");
                }
            }
            Ok(msg)
        })
    }

    /// Накормить первым доступным продуктом (для тренировок и автотестов).
    pub fn feed(&mut self, pet_id: u64) -> Result<String, String> {
        let inv = &self.player.inventory;
        let idx = (0..FOODS.len())
            .find(|i| inv.food_count(*i) > 0)
            .ok_or("Нет еды. Отправьте отряд в поход или загляните в магазин.")?;
        self.feed_food(pet_id, idx)
    }

    /// Покормить блюдом с кухни.
    pub fn feed_dish(&mut self, pet_id: u64, dish_idx: usize) -> Result<String, String> {
        let def = crate::data::DISHES
            .get(dish_idx)
            .ok_or("Нет такого блюда")?;
        if !self.player.inventory.take_dish(dish_idx) {
            return Err("Такого блюда нет.".into());
        }
        let satiety = def.satiety;
        let joy = def.joy;
        let health = def.health;
        let bond = def.bond;
        let name = def.name;
        self.care_step_tagged(pet_id, "feed", |p| {
            p.care.satiety += satiety;
            p.care.joy += joy;
            p.care.health += health;
            p.bond = (p.bond + bond).min(100.0);
            p.hate_meter = (p.hate_meter - 2.0).max(0.0);
            if p.fav_dish as usize == dish_idx {
                p.care.joy += 14.0;
                p.bond = (p.bond + 4.0).min(100.0);
                p.hate_meter = (p.hate_meter - 4.0).max(0.0);
                Ok(format!(
                    "{} пробует «{}» и млеет: это же любимое блюдо!",
                    p.display_name(),
                    name
                ))
            } else {
                Ok(format!("{} с аппетитом ест «{}».", p.display_name(), name))
            }
        })
    }

    /// Приготовить блюдо из продуктов. Нужны продукты всех категорий рецепта.
    /// Хватает ли продуктов на блюдо — для подсветки рецептов на кухне.
    pub fn can_cook(&self, dish_idx: usize) -> bool {
        self.dish_ready(dish_idx) == crate::data::food::DishReady::Ready
    }

    /// Насколько блюдо готово: все продукты, часть или ничего.
    pub fn dish_ready(&self, dish_idx: usize) -> crate::data::food::DishReady {
        let Some(def) = crate::data::DISHES.get(dish_idx) else {
            return crate::data::food::DishReady::Missing;
        };
        let req = crate::data::food::dish_requirements(def);
        if req.is_empty() {
            return crate::data::food::DishReady::Missing;
        }
        let mut have_any = false;
        let mut have_all = true;
        for (idx, need) in req {
            let stock = self.player.inventory.food_count(idx);
            if stock > 0 {
                have_any = true;
            }
            if stock < need {
                have_all = false;
            }
        }
        if have_all {
            crate::data::food::DishReady::Ready
        } else if have_any {
            crate::data::food::DishReady::Partial
        } else {
            crate::data::food::DishReady::Missing
        }
    }

    /// Текст «чего не хватает» для кухни.
    pub fn dish_missing(&self, dish_idx: usize) -> Vec<String> {
        let Some(def) = crate::data::DISHES.get(dish_idx) else {
            return vec!["нет такого рецепта".to_string()];
        };
        crate::data::food::dish_requirements(def)
            .into_iter()
            .filter_map(|(idx, need)| {
                let stock = self.player.inventory.food_count(idx);
                if stock >= need {
                    return None;
                }
                let name = crate::data::FOODS.get(idx).map(|f| f.name).unwrap_or("?");
                Some(format!("{} {}/{}", name, stock, need))
            })
            .collect()
    }

    pub fn cook(&mut self, dish_idx: usize) -> Result<String, String> {
        let def = crate::data::DISHES
            .get(dish_idx)
            .ok_or("Нет такого рецепта")?;
        // у каждого блюда свой список конкретных продуктов
        for (idx, need) in crate::data::food::dish_requirements(def) {
            let stock = self.player.inventory.food_count(idx);
            if stock < need {
                let name = crate::data::FOODS.get(idx).map(|f| f.name).unwrap_or("?");
                return Err(format!(
                    "Не хватает «{}» (нужно {}, есть {}).",
                    name, need, stock
                ));
            }
        }
        for (idx, need) in crate::data::food::dish_requirements(def) {
            self.player.inventory.take_food(idx, need);
        }
        self.player.inventory.add_dish(dish_idx, 1);
        let msg = format!("Приготовлено блюдо «{}».", def.name);
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn water(&mut self, pet_id: u64) -> Result<String, String> {
        if !self.player.inventory.take(Resource::Water, 1) {
            return Err("Нет воды. Отправьте отряд к водопою.".into());
        }
        self.care_step_tagged(pet_id, "water", |p| {
            p.care.hydration += 32.0;
            p.bond = (p.bond + 0.2).min(100.0);
            Ok(format!("{} пьёт вдоволь.", p.display_name()))
        })
    }

    pub fn play(&mut self, pet_id: u64) -> Result<String, String> {
        self.care_step_tagged(pet_id, "play", |p| {
            if p.asleep {
                return Err("Питомец спит. Сначала разбудите.".into());
            }
            if p.care.vigor < 10.0 {
                return Err("Слишком устал для игр.".into());
            }
            p.care.joy += 18.0;
            p.care.vigor -= 8.0;
            p.bond = (p.bond + 2.0).min(100.0);
            p.hate_meter = (p.hate_meter - 0.6).max(0.0);
            p.play_sessions += 1;
            Ok(format!(
                "Вы поиграли с {} — настроение выросло.",
                p.display_name()
            ))
        })
    }

    pub fn pat(&mut self, pet_id: u64) -> Result<String, String> {
        self.care_step_tagged(pet_id, "pat", |p| {
            p.care.joy += 7.0;
            p.bond = (p.bond + 1.2).min(100.0);
            p.hate_meter = (p.hate_meter - 0.4).max(0.0);
            Ok(format!("{} довольно урчит.", p.display_name()))
        })
    }

    pub fn wash(&mut self, pet_id: u64) -> Result<String, String> {
        self.care_step_tagged(pet_id, "wash", |p| {
            p.care.hygiene += 42.0;
            p.care.vigor -= 5.0;
            p.care.joy -= 3.0;
            Ok(format!("{} чистый и свежий.", p.display_name()))
        })
    }

    pub fn scold(&mut self, pet_id: u64) -> Result<String, String> {
        self.care_step_tagged(pet_id, "scold", |p| {
            p.care.joy -= 18.0;
            p.bond = (p.bond - 4.0).max(0.0);
            p.hate_meter += 12.0;
            Ok(format!(
                "Вы накричали на {}. Кажется, это запомнится надолго…",
                p.display_name()
            ))
        })
    }

    pub fn toggle_sleep(&mut self, pet_id: u64) -> Result<String, String> {
        let going_to_sleep = self.pet(pet_id).map(|p| !p.asleep).unwrap_or(false);
        let action = if going_to_sleep { "sleep" } else { "wake" };
        self.care_step_tagged(pet_id, action, |p| {
            p.asleep = !p.asleep;
            let msg = if p.asleep {
                format!("{} укладывается спать.", p.display_name())
            } else {
                format!("{} просыпается.", p.display_name())
            };
            Ok(msg)
        })
    }

    pub fn give_toy(&mut self, pet_id: u64, toy_id: &str) -> Result<String, String> {
        if !self.player.inventory.has_toy(toy_id) {
            return Err("Такой игрушки нет. Купите её в магазине.".into());
        }
        let toy = crate::data::toy(toy_id).ok_or("Неизвестная игрушка")?;
        let joy = toy.joy;
        let bond = toy.bond;
        let name = toy.name;
        self.care_step_tagged(pet_id, "toy", |p| {
            if p.asleep {
                return Err("Питомец спит — не до игрушек.".into());
            }
            p.care.joy += joy;
            p.care.vigor -= 4.0;
            p.bond = (p.bond + bond).min(100.0);
            p.play_sessions += 1;
            Ok(format!("{} играет с «{}».", p.display_name(), name))
        })
    }

    pub fn train(&mut self, pet_id: u64) -> Result<String, String> {
        {
            let pet = self.pet(pet_id).ok_or("Питомец не найден")?;
            if pet.asleep {
                return Err("Спящий питомец не тренируется.".into());
            }
            if pet.care.vigor < 15.0 {
                return Err("Питомец слишком устал.".into());
            }
        }
        let inv = &mut self.player.inventory;
        if inv.total_food() < 2 || inv.count(Resource::Water) < 2 {
            return Err("Для тренировки нужно 2 продукта и 2 воды.".into());
        }
        if inv.coins < 20 {
            return Err("Нужно 20 монет на снаряды и инвентарь.".into());
        }
        inv.take_any_food(2, None);
        inv.take(Resource::Water, 2);
        inv.spend_coins(20);
        let mut level_msgs = Vec::new();
        let pet = self
            .pets
            .iter_mut()
            .find(|p| p.id == pet_id)
            .ok_or("Питомец не найден")?;
        let exp = 40 + pet.level * 8;
        pet.care.vigor -= 8.0;
        pet.care.satiety -= 4.0;
        pet.care.hydration -= 4.0;
        if pet.care.satiety < 20.0 {
            pet.hate_meter = (pet.hate_meter + 2.0).min(100.0);
        }
        pet.care.clamp();
        let levels = pet.gain_exp(exp);
        let name = pet.display_name().to_string();
        if !levels.is_empty() {
            level_msgs.push(format!(
                "{} достиг(ла) {} уровня!",
                name,
                levels.last().copied().unwrap()
            ));
            let learned = pet.refresh_abilities();
            if !learned.is_empty() {
                level_msgs.push(format!("Новые приёмы: {}", learned.join(", ")));
            }
            if pet.is_ready_to_evolve() {
                level_msgs.push(format!("{}: доступна эволюция!", name));
            }
        }
        let msg = format!("Тренировка окончена: {} получает {} опыта.", name, exp);
        self.log(msg.clone());
        for l in level_msgs {
            self.log(l);
        }
        Ok(msg)
    }

    pub fn rename_pet(&mut self, pet_id: u64, new_name: &str) -> Result<String, String> {
        let clean: String = new_name
            .chars()
            .filter(|c| !c.is_control() && *c != '|')
            .take(24)
            .collect();
        let clean = clean.trim().to_string();
        if clean.is_empty() {
            return Err("Имя не может быть пустым.".into());
        }
        let pet = self.pet_mut(pet_id).ok_or("Питомец не найден")?;
        pet.nickname = clean.clone();
        self.log(format!("Теперь питомца зовут «{}».", clean));
        Ok(format!("Питомец переименован в «{}».", clean))
    }

    pub fn equip_artifact(&mut self, pet_id: u64, artifact_id: &str) -> Result<String, String> {
        let art = crate::data::artifact(artifact_id).ok_or("Неизвестная реликвия")?;
        self.pet(pet_id).ok_or("Питомец не найден")?;
        if !self.player.inventory.has_artifact(art.id) {
            return Err("Такой реликвии нет в коллекции.".into());
        }
        if let Some(other) = self
            .pets
            .iter()
            .find(|p| p.id != pet_id && p.artifact == Some(art.id))
        {
            return Err(format!("Реликвия уже надета на {}.", other.display_name()));
        }
        let pet = self.pet_mut(pet_id).unwrap();
        pet.artifact = Some(art.id);
        let msg = format!("{} надевает «{}».", pet.display_name(), art.name);
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn unequip_artifact(&mut self, pet_id: u64) -> Result<String, String> {
        let pet = self.pet_mut(pet_id).ok_or("Питомец не найден")?;
        match pet.artifact.take() {
            Some(id) => {
                let name = crate::data::artifact(id)
                    .map(|a| a.name)
                    .unwrap_or("реликвия");
                let msg = format!("{} снимает «{}».", pet.display_name(), name);
                self.log(msg.clone());
                Ok(msg)
            }
            None => Err("На питомце нет реликвии.".into()),
        }
    }

    /// Нужно ли выбрать светлую ветку перед эволюцией.
    pub fn evolution_needs_choice(&self, pet_id: u64) -> bool {
        self.pet(pet_id)
            .map(|p| p.needs_branch_choice())
            .unwrap_or(false)
    }

    /// Варианты стихий для светлой ветки.
    pub fn branch_options(&self, pet_id: u64) -> Vec<Element> {
        self.pet(pet_id)
            .map(|p| p.branch_options())
            .unwrap_or_default()
    }

    pub fn evolve_pet(&mut self, pet_id: u64) -> Result<String, String> {
        self.evolve_pet_with(pet_id, None)
    }

    pub fn evolve_pet_with(
        &mut self,
        pet_id: u64,
        branch: Option<Element>,
    ) -> Result<String, String> {
        self.evolve_pet_at(pet_id, branch, now_secs())
    }

    /// То же, но с явным временем: нужно для автотестов и оффлайн-сценариев.
    pub fn evolve_pet_at(
        &mut self,
        pet_id: u64,
        branch: Option<Element>,
        now: u64,
    ) -> Result<String, String> {
        let (req, needs_choice, pet_name, stage) = {
            let pet = self.pet(pet_id).ok_or("Питомец не найден")?;
            if pet.stage >= crate::pet::MAX_STAGE {
                return Err("Это уже предельная форма.".into());
            }
            let (req, ok) = pet.evolution_progress(now).ok_or("Эволюция недоступна")?;
            let age = pet.age_secs(now);
            if age < req.age_secs {
                return Err(format!(
                    "Нужно прожить ещё {} (возраст {} из {}).",
                    crate::time::fmt_len(req.age_secs - age),
                    crate::time::fmt_len(age),
                    crate::time::fmt_len(req.age_secs)
                ));
            }
            if pet.battles_won < req.wins_or_expedition && pet.expedition_secs < req.expedition_secs
            {
                return Err(format!(
                    "Нужен боевой или исследовательский опыт: побед {}/{} или походов {} из {}.",
                    pet.battles_won,
                    req.wins_or_expedition,
                    crate::time::fmt_len(pet.expedition_secs),
                    crate::time::fmt_len(req.expedition_secs)
                ));
            }
            if pet.level < req.level {
                return Err(format!(
                    "Нужен {} уровень (сейчас {}).",
                    req.level, pet.level
                ));
            }
            if !ok {
                return Err("Питомец ещё не готов к эволюции.".into());
            }
            (
                req,
                pet.needs_branch_choice(),
                pet.display_name().to_string(),
                pet.stage,
            )
        };
        if needs_choice && branch.is_none() {
            return Err("Выберите стихию прайм-формы на светлой ветке.".into());
        }
        if self.player.inventory.count(Resource::Core) < req.cores {
            return Err(format!(
                "Нужно {} ядер роста (есть {}).",
                req.cores,
                self.player.inventory.count(Resource::Core)
            ));
        }
        if self.player.inventory.count(Resource::Crystal) < req.crystals
            || self.player.inventory.count(Resource::Essence) < req.essence
        {
            return Err(format!(
                "Нужно {} кристаллов и {} эссенции.",
                req.crystals, req.essence
            ));
        }
        let (msg, name, stage_now) = {
            let pet = self.pet_mut(pet_id).unwrap();
            let msg = pet
                .evolve_with_at(branch, now)
                .ok_or("Эволюция невозможна: неверная ветка или время")?;
            let name = pet.display_name().to_string();
            let stage_now = pet.stage;
            (msg, name, stage_now)
        };
        // роль выбирается один раз, когда питомец выходит из младенчества
        if let Some(idx) = self.pets.iter().position(|p| p.id == pet_id) {
            if self.pets[idx].stage >= 3 && self.pets[idx].role.is_none() {
                self.pets[idx].choose_role(&mut self.rng);
                let role = self.pets[idx].role.unwrap();
                let name = self.pets[idx].display_name().to_string();
                self.log(format!(
                    "{} выбирает путь: {} ({}).",
                    name,
                    role.name(),
                    role.desc()
                ));
            }
        }
        // ресурсы списываем только после удачной эволюции
        self.player.inventory.take(Resource::Core, req.cores);
        self.player.inventory.take(Resource::Crystal, req.crystals);
        self.player.inventory.take(Resource::Essence, req.essence);
        self.stats.evolutions += 1;
        self.log(msg.clone());
        if self.is_in_squad(pet_id) {
            let now = now_secs();
            let weather = crate::chronicle::weather_tail(self.event.as_ref(), now);
            self.chronicle.say_now(
                now,
                Some(&name),
                format!(
                    "сменил облик — теперь он {}.",
                    crate::pet::stage_name(stage_now)
                ),
                NoteKind::World,
                crate::pet::Mood::Happy,
                weather,
            );
        }
        if stage_now < crate::pet::MAX_STAGE {
            let next = crate::pet::evolution_requirements(stage_now);
            self.log(format!(
                "{} теперь «{}». Следующая стадия: {} + опыт + {} ядер.",
                name,
                crate::pet::stage_name(stage_now),
                crate::time::fmt_len(next.age_secs),
                next.cores
            ));
        }
        let _ = (pet_name, stage);
        Ok(msg)
    }

    // ------------------------------------------------------------- алтарь ---

    /// Скрестить двух питомцев: получится яйцо, вид будет тяготеть к стихиям
    /// родителей. Это ещё один — редкий и осознанный — путь к новым видам.
    fn pair_children(&self, a: u64, b: u64) -> u8 {
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        self.bred_pairs
            .iter()
            .find(|p| p.a == lo && p.b == hi)
            .map(|p| p.children)
            .unwrap_or(0)
    }

    /// Скрестить двух питомцев: получится яйцо, вид будет тяготеть к стихиям
    /// родителей. Есть шанс пустого яйца, а дети наследуют часть силы.
    pub fn breed(&mut self, a: u64, b: u64, now: u64) -> Result<String, String> {
        if a == b {
            return Err("Нужны два разных питомца.".into());
        }
        if now < self.breeding_ready_at {
            return Err(format!(
                "Алтарь остывает: {}.",
                crate::time::fmt_len(self.breeding_ready_at - now)
            ));
        }
        let (first, second) = {
            let pa = self.pet(a).ok_or("Первый питомец не найден")?;
            let pb = self.pet(b).ok_or("Второй питомец не найден")?;
            (pa.clone(), pb.clone())
        };
        if first.sex == second.sex {
            return Err("Для потомства нужны разнополые питомцы.".into());
        }
        for p in [&first, &second] {
            if p.stage < 4 {
                return Err(format!(
                    "{} слишком юн для алтаря (нужна стадия «в рассвете сил»).",
                    p.display_name()
                ));
            }
            if p.sick || p.asleep {
                return Err(format!(
                    "{} сейчас не в форме для ритуала.",
                    p.display_name()
                ));
            }
            if p.care.average() < 50.0 {
                return Err(format!("{} слишком устал для ритуала.", p.display_name()));
            }
        }
        // родители и братья/сёстры не могут спариваться
        if first
            .parents
            .map(|(x, y)| x == b || y == b)
            .unwrap_or(false)
            || second
                .parents
                .map(|(x, y)| x == a || y == a)
                .unwrap_or(false)
        {
            return Err("Это же родитель и ребёнок — так нельзя.".into());
        }
        if let (Some(pa), Some(pb)) = (first.parents, second.parents) {
            if pa.0 == pb.0 || pa.0 == pb.1 || pa.1 == pb.0 || pa.1 == pb.1 {
                return Err("Это брат и сестра — алтарь такого не принимает.".into());
            }
        }
        if self.pair_children(a, b) >= 2 {
            return Err("Эта пара уже дала двух детей — больше нельзя.".into());
        }
        let away = self.pets_on_expedition();
        if away.contains(&a) || away.contains(&b) {
            return Err("Питомец в походе — верните его сначала.".into());
        }
        if self.eggs.len() >= MAX_EGGS {
            return Err(format!(
                "Инкубатор полон ({} яйца). Освободите место.",
                MAX_EGGS
            ));
        }
        let cry = 8u32;
        let ess = 5u32;
        if self.player.inventory.count(Resource::Crystal) < cry
            || self.player.inventory.count(Resource::Essence) < ess
        {
            return Err(format!(
                "Для ритуала нужно {} кристаллов и {} эссенции.",
                cry, ess
            ));
        }
        self.player.inventory.take(Resource::Crystal, cry);
        self.player.inventory.take(Resource::Essence, ess);

        let mut grade = first.species().rarity.max(second.species().rarity);
        if self.rng.chance(25.0) {
            grade = match grade {
                Rarity::Common => Rarity::Rare,
                Rarity::Rare => Rarity::Epic,
                Rarity::Epic => Rarity::Epic,
                Rarity::Legendary => Rarity::Legendary,
            };
        }
        let favored = [first.element(), second.element()];
        let id = self.new_id();
        let mut egg = Egg::new(id, grade, &mut self.rng, now, &favored, 5.0);
        egg.barren = self.rng.chance(25.0);
        egg.parents = Some((first.id, second.id));
        egg.parent_names = Some((
            first.display_name().to_string(),
            second.display_name().to_string(),
        ));
        egg.lineage = ((first.lineage + second.lineage) / 2.0 + 0.04).min(0.3);
        let title = egg.title().to_string();
        self.eggs.push(egg);

        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        if let Some(pair) = self.bred_pairs.iter_mut().find(|p| p.a == lo && p.b == hi) {
            pair.children = pair.children.saturating_add(1);
        } else {
            self.bred_pairs.push(PairRecord {
                a: lo,
                b: hi,
                children: 1,
            });
        }

        self.breeding_ready_at = now + BREED_COOLDOWN;
        for id in [a, b] {
            if let Some(pet) = self.pet_mut(id) {
                pet.care.vigor = (pet.care.vigor - 12.0).max(0.0);
                pet.bond = (pet.bond + 3.0).min(100.0);
                pet.care.clamp();
            }
        }
        let msg = format!(
            "Алтарь принял подношение: {} и {}. Получено {}.",
            first.display_name(),
            second.display_name(),
            title
        );
        self.log(msg.clone());
        Ok(msg)
    }

    /// Ритуал стихии: вызвать событие нужной стихии на 25 минут.
    pub fn summon_event(&mut self, element: Element, now: u64) -> Result<String, String> {
        if let Some(ev) = self.event {
            if ev.is_active(now) {
                return Err(format!(
                    "Уже идёт событие «{}». Дождитесь конца.",
                    ev.def().name
                ));
            }
        }
        if now < self.ritual_ready_at {
            return Err(format!(
                "Алтарь остывает: {}.",
                crate::time::fmt_len(self.ritual_ready_at - now)
            ));
        }
        let cry = 6u32;
        let ess = 4u32;
        let coins = 300u64;
        if self.player.inventory.count(Resource::Crystal) < cry
            || self.player.inventory.count(Resource::Essence) < ess
            || self.player.inventory.coins < coins
        {
            return Err(format!(
                "Для ритуала нужно {} кристаллов, {} эссенции и {} монет.",
                cry, ess, coins
            ));
        }
        let Some(kind) = EVENTS.iter().position(|ev| ev.elements.contains(&element)) else {
            return Err("Для этой стихии нет ритуала.".into());
        };
        self.player.inventory.take(Resource::Crystal, cry);
        self.player.inventory.take(Resource::Essence, ess);
        self.player.inventory.spend_coins(coins);
        let ev = WorldEvent {
            kind,
            started: now,
            ends: now + 25 * crate::time::MINUTE,
        };
        let name = ev.def().name;
        self.last_event_kind = Some(kind);
        self.event = Some(ev);
        self.ritual_ready_at = now + RITUAL_COOLDOWN;
        self.next_event_roll = now + crate::time::HOUR;
        let msg = format!(
            "Ритуал стихии «{}»: событие «{}» на 25 минут!",
            element.name(),
            name
        );
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn upgrade_ability(&mut self, pet_id: u64, idx: usize) -> Result<String, String> {
        let needs = {
            let pet = self.pet(pet_id).ok_or("Питомец не найден")?;
            let inst = pet.abilities.get(idx).ok_or("Нет такого приёма")?;
            inst.upgrade_cost()
                .ok_or("Приём уже максимального уровня")?
        };
        let (ess, cry) = needs;
        if self.player.inventory.count(Resource::Essence) < ess
            || self.player.inventory.count(Resource::Crystal) < cry
        {
            return Err(format!("Нужно {} эссенции и {} кристаллов.", ess, cry));
        }
        self.player.inventory.take(Resource::Essence, ess);
        self.player.inventory.take(Resource::Crystal, cry);
        let pet = self.pet_mut(pet_id).unwrap();
        let inst = pet.abilities.get_mut(idx).ok_or("Нет такого приёма")?;
        inst.level += 1;
        let msg = format!(
            "«{}» улучшен до уровня {}. Сила выросла.",
            inst.def().name,
            inst.level
        );
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn use_potion_on(&mut self, pet_id: u64, potion: Potion) -> Result<String, String> {
        if self.pet(pet_id).is_none() {
            return Err("Питомец не найден.".into());
        }
        if self.player.inventory.potion_count(potion) == 0 {
            return Err("Такого зелья нет в запасах.".into());
        }
        if let PotionEffect::HatchBoost(_) = potion.effect() {
            return Err("Это зелье применяется к яйцу в инкубаторе.".into());
        }
        self.player.inventory.use_potion(potion);
        self.care_step(pet_id, |p| match potion.effect() {
            PotionEffect::Health(h) => {
                p.care.health += h;
                let cured = p.sick;
                p.sick = false;
                Ok(if cured {
                    format!("{} снова в форме.", p.display_name())
                } else {
                    format!("{} чувствует себя лучше.", p.display_name())
                })
            }
            PotionEffect::Joy(j) => {
                p.care.joy += j;
                p.hate_meter = (p.hate_meter - 3.0).max(0.0);
                Ok(format!("{} повеселел.", p.display_name()))
            }
            PotionEffect::Satiety(s) => {
                p.care.satiety += s;
                Ok(format!("{} перекусывает.", p.display_name()))
            }
            PotionEffect::Vigor(v) => {
                p.care.vigor += v;
                p.care.joy += 10.0;
                Ok(format!("{} бодр и рвётся в бой.", p.display_name()))
            }
            PotionEffect::HatchBoost(_) => unreachable!(),
        })
    }

    // --------------------------------------------------------------- яйца ---

    pub fn incubate_egg(&mut self, egg_id: u64) -> Result<String, String> {
        if self.player.inventory.potion_count(Potion::Incubator) == 0 {
            return Err("Нет инкубатор-ускорителя.".into());
        }
        let egg = self
            .eggs
            .iter_mut()
            .find(|e| e.id == egg_id)
            .ok_or("Яйцо не найдено")?;
        if egg.is_ready(now_secs()) {
            return Err("Яйцо уже готово — просто вылупите его.".into());
        }
        egg.speed_up(25 * 60);
        self.player.inventory.use_potion(Potion::Incubator);
        let msg = format!(
            "Высиживание ускорено. Осталось {}",
            crate::time::fmt_len(egg.time_left(now_secs()))
        );
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn hatch_egg(&mut self, egg_id: u64, now: u64) -> Result<String, String> {
        if self.pets.len() >= MAX_PETS {
            return Err(format!("Вольер переполнен ({} питомцев).", MAX_PETS));
        }
        let pos = self
            .eggs
            .iter()
            .position(|e| e.id == egg_id)
            .ok_or("Яйцо не найдено")?;
        if !self.eggs[pos].is_ready(now) {
            return Err(format!(
                "Яйцо ещё не готово: осталось {}.",
                crate::time::fmt_len(self.eggs[pos].time_left(now))
            ));
        }
        let egg = self.eggs.remove(pos);
        if egg.barren {
            let msg = "Яйцо оказалось пустым… Внутри не было никого. Алтарь неудачен.".to_string();
            self.log(msg.clone());
            return Ok(msg);
        }
        if self.pets.len() >= MAX_PETS {
            self.eggs.insert(pos, egg);
            return Err(format!("Вольер переполнен ({} питомцев).", MAX_PETS));
        }
        let pet_id = self.new_id();
        let mut pet = egg.hatch(pet_id);
        pet.eggs_hatched += 1;
        let rarity = egg.rarity;
        let shiny = egg.shiny;
        let name = pet.display_name().to_string();
        let element = pet.element();
        self.pets.push(pet);
        self.stats.eggs_hatched += 1;
        let mut msg = format!(
            "Вылупился питомец: {} — {} [{}]! (яйцо: {})",
            name,
            crate::pet::stage_name(2),
            element.name(),
            rarity.egg_name()
        );
        if shiny {
            msg.push_str("\n  ✦ Это блестящая (shiny) особь! Характеристики чуть выше.");
        }
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn next_egg_id(&mut self) -> u64 {
        self.new_id()
    }

    pub fn add_egg(&mut self, mut egg: Egg) -> Result<(), String> {
        if self.eggs.len() >= MAX_EGGS {
            return Err("Инкубатор переполнен".into());
        }
        egg.id = self.next_egg_id();
        self.eggs.push(egg);
        Ok(())
    }

    // ------------------------------------------------------------- магазин ---

    pub fn shop_buy(&mut self, hourly: bool, idx: usize, now: u64) -> Result<String, String> {
        self.shop.ensure_fresh(now);
        let list = if hourly {
            &self.shop.hourly
        } else {
            &self.shop.daily
        };
        let offer = list.get(idx).ok_or("Нет такого товара")?.clone();
        if offer.stock == 0 {
            return Err("Товар распродан до обновления.".into());
        }
        if matches!(offer.kind, OfferKind::Egg(_)) && self.eggs.len() >= MAX_EGGS
        {
            return Err(format!("Инкубатор заполнен ({} яиц).", MAX_EGGS));
        }
        if let OfferKind::Toy(id) = offer.kind {
            if self.player.inventory.has_toy(id) {
                return Err("Такая игрушка уже есть.".into());
            }
        }
        if let OfferKind::Artifact(id) = offer.kind {
            if self.player.inventory.has_artifact(id) {
                return Err("Такая реликвия уже есть.".into());
            }
        }
        if !self.player.inventory.spend_coins(offer.price) {
            return Err(format!("Не хватает монет: нужно {}.", offer.price));
        }
        let bought = self.shop.buy(hourly, idx)?;
        let msg = match bought.kind.clone() {
            OfferKind::Resource(res, n) => {
                if res == Resource::Food {
                    self.grant_food(n, &[]);
                    format!("Куплено продуктов: {} шт.", n)
                } else {
                    self.player.inventory.add(res, n);
                    format!("Куплено: {} ×{}.", res.name(), n)
                }
            }
            OfferKind::Potion(p, n) => {
                self.player.inventory.add_potion(p, n);
                format!("Куплено: {} ×{}.", p.name(), n)
            }
            OfferKind::Toy(id) => {
                self.player.inventory.add_toy(id);
                let name = crate::data::toy(id).map(|t| t.name).unwrap_or("Игрушка");
                format!("Куплена игрушка «{}».", name)
            }
            OfferKind::Egg(rarity) => {
                let id = self.new_id();
                let bonus = self.event_bonus();
                let egg = Egg::new(id, rarity, &mut self.rng, now, bonus.elements, bonus.bias());
                let title = egg.title().to_string();
                self.eggs.push(egg);
                format!("Куплено яйцо: {}.", title)
            }
            OfferKind::Artifact(id) => {
                self.player.inventory.add_artifact(id);
                let name = crate::data::artifact(id)
                    .map(|a| a.name)
                    .unwrap_or("реликвия");
                format!("Куплена реликвия «{}». Наденьте её на питомца.", name)
            }
        };
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn shop_sell(&mut self, res: Resource, amount: u32, now: u64) -> Result<String, String> {
        self.shop.ensure_fresh(now);
        if amount == 0 {
            return Err("Сколько продавать?".into());
        }
        if !self.player.inventory.take(res, amount) {
            return Err("Столько нет в запасах.".into());
        }
        let price = self.shop.sell_price(res);
        let total = price * amount as u64;
        self.player.inventory.add_coins(total);
        self.stats.coins_earned += total;
        let msg = format!("Продано {} ×{} за {} монет.", res.name(), amount, total);
        self.log(msg.clone());
        Ok(msg)
    }

    // -------------------------------------------------------------- отряды ---

    pub fn create_squad(&mut self, name: &str) -> Result<String, String> {
        if self.squads.len() >= MAX_SQUADS {
            return Err(format!("Больше {} отрядов не создать.", MAX_SQUADS));
        }
        let clean: String = name
            .chars()
            .filter(|c| !c.is_control() && *c != '|')
            .take(20)
            .collect();
        let clean = if clean.trim().is_empty() {
            format!("Отряд {}", self.squads.len() + 1)
        } else {
            clean.trim().to_string()
        };
        self.squads.push(Squad {
            name: clean.clone(),
            members: Vec::new(),
        });
        self.log(format!("Создан отряд «{}».", clean));
        Ok(format!("Отряд «{}» создан.", clean))
    }

    pub fn set_active_squad(&mut self, idx: usize) -> Result<String, String> {
        if idx >= self.squads.len() {
            return Err("Нет такого отряда.".into());
        }
        self.active_squad = idx;
        Ok(format!("Активный отряд: «{}».", self.squads[idx].name))
    }

    pub fn squad_add(&mut self, pet_id: u64) -> Result<String, String> {
        self.pet(pet_id).ok_or("Питомец не найден")?;
        let idx = self.active_squad_index().ok_or("Отряда нет — создайте его.")?;
        let name = self.squads[idx].name.clone();
        if self.squads[idx].members.contains(&pet_id) {
            return Err("Питомец уже в этом отряде.".into());
        }
        if self.squads[idx].members.len() >= SQUAD_MAX {
            return Err(format!("В отряде может быть до {} питомцев.", SQUAD_MAX));
        }
        self.squads[idx].members.push(pet_id);
        let pname = self.pet(pet_id).unwrap().display_name().to_string();
        let msg = format!("{} в отряде «{}».", pname, name);
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn squad_remove(&mut self, pet_id: u64) -> Result<String, String> {
        let idx = self.active_squad_index().ok_or("Отряда нет.")?;
        let before = self.squads[idx].members.len();
        self.squads[idx].members.retain(|m| *m != pet_id);
        if self.squads[idx].members.len() == before {
            return Err("Питомца нет в этом отряде.".into());
        }
        Ok("Питомец убран из отряда.".to_string())
    }

    /// Индекс активного отряда с проверкой, что такой вообще есть.
    fn active_squad_index(&self) -> Option<usize> {
        if self.active_squad < self.squads.len() {
            Some(self.active_squad)
        } else if self.squads.is_empty() {
            None
        } else {
            Some(self.squads.len() - 1)
        }
    }

    // ---------------------------------------------------------------- бои ---

    /// Бонус текущего события (для боя, яиц и походов).
    pub fn event_bonus(&self) -> EventBonus {
        EventBonus::for_event(self.event.as_ref(), now_secs())
    }

    pub fn start_battle(
        &mut self,
        zone_idx: usize,
        kind: BattleKind,
        now: u64,
    ) -> Result<String, String> {
        if self.battle.is_some() {
            return Err("Бой уже идёт.".into());
        }
        let squad_pets = self.squad_pets();
        if squad_pets.is_empty() {
            return Err("Сначала соберите отряд (экран «Отряд»).".into());
        }
        let away = self.pets_on_expedition();
        for p in &squad_pets {
            if away.contains(&p.id) {
                return Err(format!(
                    "{} сейчас в походе и не может драться.",
                    p.display_name()
                ));
            }
            p.can_battle()?;
        }
        let pets_owned: Vec<Pet> = squad_pets.iter().map(|p| (*p).clone()).collect();
        let zone = ZONES.get(zone_idx).ok_or("Нет такой зоны")?;
        let avg = pets_owned.iter().map(|p| p.level).sum::<u32>() as f32 / pets_owned.len() as f32;
        // босса нельзя выбрать: он сам выходит из тени во время обычного боя
        let boss_need = (zone.req_level + zone.boss.level_offset).saturating_sub(1);
        let rare_need = (zone.req_level + zone.boss_rare.level_offset).saturating_sub(2);
        let mut kind = kind;
        if kind == BattleKind::Mobs && avg >= boss_need as f32 && self.rng.chance(12.0) {
            kind = if avg >= rare_need as f32 && self.rng.chance(20.0) {
                BattleKind::RareBoss
            } else {
                BattleKind::Boss
            };
        }
        let (need, what) = match kind {
            BattleKind::Mobs => (zone.req_level, "зоны"),
            BattleKind::Boss => (
                (zone.req_level + zone.boss.level_offset).saturating_sub(1),
                "обычного босса",
            ),
            BattleKind::RareBoss => (rare_need, "редкого босса"),
        };
        if avg < need as f32 {
            return Err(format!(
                "Для {} нужен средний уровень отряда {} (сейчас {:.1}).",
                what, need, avg
            ));
        }
        let refs: Vec<&Pet> = pets_owned.iter().collect();
        let event = EventBonus::for_event(self.event.as_ref(), now);
        let battle = Battle::new(zone_idx, kind, &refs, &mut self.rng, event);
        self.battle = Some(battle);
        self.battle_rewards_applied = false;
        Ok(format!(
            "Бой начался: {}.",
            match kind {
                BattleKind::Mobs => "мобы",
                BattleKind::Boss => "босс зоны",
                BattleKind::RareBoss => "редкий босс",
            }
        ))
    }

    pub fn battle_ability(&mut self, idx: usize) -> Result<(), String> {
        let b = self.battle.as_mut().ok_or("Боя нет")?;
        b.choose_ability(idx, &mut self.rng)?;
        self.after_battle_step();
        Ok(())
    }

    pub fn battle_switch(&mut self, idx: usize) -> Result<(), String> {
        let b = self.battle.as_mut().ok_or("Боя нет")?;
        b.switch(idx, &mut self.rng)?;
        self.after_battle_step();
        Ok(())
    }

    pub fn battle_potion(&mut self, potion: Potion) -> Result<(), String> {
        if self.player.inventory.potion_count(potion) == 0 {
            return Err("Зелья нет.".into());
        }
        {
            let b = self.battle.as_mut().ok_or("Боя нет")?;
            b.use_potion(potion, &mut self.rng)?;
        }
        self.player.inventory.use_potion(potion);
        self.after_battle_step();
        Ok(())
    }

    pub fn battle_flee(&mut self) -> Result<(), String> {
        let b = self.battle.as_mut().ok_or("Боя нет")?;
        b.flee(&mut self.rng)?;
        self.after_battle_step();
        Ok(())
    }

    pub fn close_battle(&mut self) {
        self.battle = None;
        self.battle_rewards_applied = false;
    }

    /// Если бой завершился — выдать награды и зафиксировать последствия.
    fn after_battle_step(&mut self) {
        let Some(mut battle) = self.battle.take() else {
            return;
        };
        if battle.finished.is_some() && !self.battle_rewards_applied {
            let outcome = battle.finished.clone().unwrap();
            if outcome == Outcome::Victory {
                battle.compute_rewards(&mut self.rng);
                let rewards = battle.rewards.clone().unwrap_or_default();
                self.player.inventory.add_coins(rewards.coins);
                self.stats.coins_earned += rewards.coins;
                let bias = food_bias_for(&self.squad_pets());
                for (res, n) in &rewards.loot {
                    if *res == Resource::Food {
                        self.grant_food(*n, &bias);
                    } else {
                        self.player.inventory.add(*res, *n);
                    }
                }
                if let Some(rarity) = rewards.egg {
                    if self.eggs.len() < MAX_EGGS {
                        let bonus = self.event_bonus();
                        let egg = Egg::new(
                            self.new_id(),
                            rarity,
                            &mut self.rng,
                            now_secs(),
                            bonus.elements,
                            bonus.bias(),
                        );
                        self.eggs.push(egg);
                        self.log(format!("Найдено яйцо: {}!", rarity.egg_name()));
                    } else {
                        self.player.inventory.add_coins(egg_price(rarity));
                        self.log("Инкубатор был полон — яйцо продано торговцу.");
                    }
                }
                self.stats.battles_won += 1;
                let is_boss = battle.is_boss;
                let rare = battle.rare_boss;
                let zone_idx = battle.zone;
                if rare && !self.stats.rare_bosses_beaten.contains(&zone_idx) {
                    self.stats.rare_bosses_beaten.push(zone_idx);
                    self.player.inventory.add(Resource::Crystal, 7);
                    self.player.inventory.add(Resource::Essence, 5);
                    self.log(
                        "Впервые повержен редкий босс зоны! Бонус: 7 кристаллов и 5 эссенции.",
                    );
                }
                if is_boss && !self.stats.bosses_beaten.contains(&zone_idx) {
                    self.stats.bosses_beaten.push(zone_idx);
                    self.player.inventory.add(Resource::Crystal, 3);
                    self.player.inventory.add(Resource::Essence, 2);
                    self.log("Первый босс этой зоны! Бонус: 3 кристалла и 2 эссенции.");
                    let fresh: Vec<&'static str> = crate::data::ARTIFACTS
                        .iter()
                        .filter(|a| !self.player.inventory.has_artifact(a.id))
                        .map(|a| a.id)
                        .collect();
                    if !fresh.is_empty() {
                        let pick = fresh[self.rng.pick_index(fresh.len())];
                        self.player.inventory.add_artifact(pick);
                        let name = crate::data::artifact(pick)
                            .map(|a| a.name)
                            .unwrap_or("реликвия");
                        self.log(format!("Трофей босса: реликвия «{}».", name));
                    } else {
                        self.player.inventory.add(Resource::Crystal, 4);
                        self.log("Все реликвии уже собраны — бонус: 4 кристалла.");
                    }
                }
                // опыт всем участникам (событие щедрее к своим стихиям)
                let event_xp = battle.event;
                let pet_ids: Vec<u64> = battle.squad.iter().filter_map(|c| c.pet_id).collect();
                for id in &pet_ids {
                    let mut lines = Vec::new();
                    if let Some(pet) = self.pet_mut(*id) {
                        let bonus = if event_xp.boosts(pet.element()) {
                            event_xp.xp
                        } else {
                            1.0
                        };
                        let exp = (rewards.exp as f32 * bonus) as u32;
                        let levels = pet.gain_exp(exp);
                        if !levels.is_empty() {
                            lines.push(format!(
                                "{} достиг(ла) {} уровня!",
                                pet.display_name(),
                                levels.last().copied().unwrap()
                            ));
                            let learned = pet.refresh_abilities();
                            if !learned.is_empty() {
                                lines.push(format!("Новые приёмы: {}", learned.join(", ")));
                            }
                            if pet.is_ready_to_evolve() {
                                lines.push(format!("{}: доступна эволюция!", pet.display_name()));
                            }
                        }
                    }
                    for line in lines {
                        self.log(line);
                    }
                }
                let summary = format!(
                    "Победа! +{} монет, +{} опыта, добыча: {}.",
                    rewards.coins,
                    rewards.exp,
                    describe_loot(&rewards.loot)
                );
                self.log(summary);
            } else if outcome == Outcome::Defeat {
                self.stats.battles_lost += 1;
                self.log("Отряд потерпел поражение. Питомцы сильно устали…");
            }

            // хроника боя: пишем от лица одного из участников
            let now = now_secs();
            let leader = battle
                .squad
                .first()
                .and_then(|c| c.pet_id)
                .and_then(|id| self.pet(id).map(|p| p.display_name().to_string()));
            let foe = if battle.is_boss {
                "босса"
            } else {
                "местных тварей"
            };
            let mood = match outcome {
                Outcome::Victory => crate::pet::Mood::Happy,
                Outcome::Defeat => crate::pet::Mood::Sad,
                _ => crate::pet::Mood::Content,
            };
            let text = match outcome {
                Outcome::Victory => format!("вышел победителем из схватки с {}.", foe),
                Outcome::Defeat => format!("отступил, еле унеся лапы от {}.", foe),
                _ => format!("отошёл в сторону, не доведя дело до драки с {}.", foe),
            };
            let weather = crate::chronicle::weather_tail(self.event.as_ref(), now);
            self.chronicle.say_now(
                now,
                leader.as_deref(),
                text,
                NoteKind::Battle,
                mood,
                weather,
            );

            // последствия для ухода
            let penalty = if outcome == Outcome::Defeat {
                10.0
            } else {
                2.0
            };
            let pet_ids: Vec<u64> = battle.squad.iter().filter_map(|c| c.pet_id).collect();
            for id in pet_ids {
                if let Some(pet) = self.pet_mut(id) {
                    pet.care.vigor -= 8.0;
                    pet.care.health -= penalty;
                    pet.care.satiety -= 4.0;
                    pet.care.hydration -= 4.0;
                    if outcome == Outcome::Defeat {
                        pet.hate_meter = (pet.hate_meter + 2.0).min(100.0);
                    } else {
                        pet.battles_won += 1;
                        pet.bond = (pet.bond + 2.0).min(100.0);
                        if pet.stage <= 3 {
                            pet.juvenile_battles += 1;
                        }
                    }
                    pet.care.clamp();
                }
            }
            self.battle_rewards_applied = true;
        }
        self.battle = Some(battle);
    }

    // -------------------------------------------------------------- походы ---

    pub fn start_expedition(
        &mut self,
        kind_idx: usize,
        dur_idx: usize,
        members: Vec<u64>,
        now: u64,
    ) -> Result<String, String> {
        if members.is_empty() {
            return Err("Поход без питомцев невозможен.".into());
        }
        if members.len() > SQUAD_MAX {
            return Err(format!("В поход идёт не больше {} питомцев.", SQUAD_MAX));
        }
        let kind = EXPEDITIONS.get(kind_idx).ok_or("Нет такого маршрута")?;
        if dur_idx >= EXPEDITION_DURATIONS.len() {
            return Err("Нет такой длительности".into());
        }
        let mut members = members;
        let mut deduped: Vec<u64> = Vec::new();
        for id in members.drain(..) {
            if !deduped.contains(&id) {
                deduped.push(id);
            }
        }
        let members = deduped;
        if members.len() > SQUAD_MAX {
            return Err(format!("В поход идёт не больше {} питомцев.", SQUAD_MAX));
        }
        let busy = self.pets_on_expedition();
        let mut msg_names = Vec::new();
        for id in &members {
            let pet = self.pet(*id).ok_or("Питомец не найден")?;
            if busy.contains(id) {
                return Err(format!("{} уже в походе.", pet.display_name()));
            }
            pet.can_expedition()?;
            msg_names.push(pet.display_name().to_string());
        }
        let id = self.new_id();
        let seed = self.rng.next_u64();
        let exp = Expedition {
            id,
            kind: kind_idx,
            dur_idx,
            members: members.clone(),
            started: now,
            seed,
        };
        let line = format!(
            "Отряд «{}» отправился в поход «{}» на {}.",
            msg_names.join(", "),
            kind.name,
            crate::time::fmt_len(exp.total_duration())
        );
        self.expeditions.push(exp);
        self.log(line.clone());
        Ok(line)
    }

    pub fn claim_expedition(&mut self, exp_id: u64, now: u64) -> Result<String, String> {
        let pos = self
            .expeditions
            .iter()
            .position(|e| e.id == exp_id)
            .ok_or("Поход не найден")?;
        if !self.expeditions[pos].is_done(now) {
            return Err(format!(
                "Поход ещё не закончен: осталось {}.",
                crate::time::fmt_len(self.expeditions[pos].time_left(now))
            ));
        }
        let exp = self.expeditions.remove(pos);
        let member_ids = exp.members.clone();
        let pets: Vec<Pet> = member_ids
            .iter()
            .filter_map(|id| self.pet(*id).cloned())
            .collect();
        let refs: Vec<&Pet> = pets.iter().collect();
        let bonus = self.event_bonus();
        let mut outcome = exp.resolve(&refs, bonus);

        let bias = food_bias_for(
            &member_ids
                .iter()
                .filter_map(|id| self.pet(*id))
                .collect::<Vec<_>>(),
        );
        for (res, n) in &outcome.loot {
            if *res == Resource::Food {
                self.grant_food(*n, &bias);
            } else {
                self.player.inventory.add(*res, *n);
            }
        }
        self.player.inventory.add_coins(outcome.coins);
        self.stats.coins_earned += outcome.coins;
        for (potion, n) in &outcome.potions {
            self.player.inventory.add_potion(*potion, *n);
        }
        if let Some(artifact_id) = outcome.artifact {
            if self.player.inventory.add_artifact(artifact_id) {
                let name = crate::data::artifact(artifact_id)
                    .map(|a| a.name)
                    .unwrap_or("реликвия");
                outcome.lines.push(format!("Найдена реликвия «{}»!", name));
            } else {
                self.player.inventory.add_coins(400);
                outcome
                    .lines
                    .push("Реликвия уже была — торговец дал 400 монет.".to_string());
            }
        }
        if let Some(rarity) = outcome.egg {
            if self.eggs.len() < MAX_EGGS {
                let bonus = self.event_bonus();
                let egg = Egg::new(
                    self.new_id(),
                    rarity,
                    &mut self.rng,
                    now,
                    bonus.elements,
                    bonus.bias(),
                );
                let title = egg.title().to_string();
                self.eggs.push(egg);
                outcome.lines.push(format!("Найдено яйцо: {}!", title));
            } else {
                self.player.inventory.add_coins(egg_price(rarity));
                outcome
                    .lines
                    .push("Инкубатор был полон — яйцо продано торговцу.".to_string());
            }
        }
        // продукты с похода — прямо в кухонный запас
        for (idx, n) in &outcome.food {
            self.player.inventory.add_food(*idx, *n);
        }
        for (id, dmg) in &outcome.injuries {
            if let Some(pet) = self.pet_mut(*id) {
                pet.care.health -= *dmg;
                pet.care.clamp();
            }
        }
        for (id, n) in &outcome.hate_up {
            if let Some(pet) = self.pet_mut(*id) {
                pet.hate_meter = (pet.hate_meter + *n).min(100.0);
            }
        }
        for id in &member_ids {
            if let Some(pet) = self.pet_mut(*id) {
                pet.expeditions_done += 1;
                pet.expedition_secs += exp.total_duration();
                if pet.stage <= 3 {
                    pet.juvenile_expedition_secs += exp.total_duration();
                }
            }
            let mut lines = Vec::new();
            if let Some(pet) = self.pet_mut(*id) {
                let levels = pet.gain_exp(outcome.exp);
                if !levels.is_empty() {
                    lines.push(format!(
                        "{} достиг(ла) {} уровня!",
                        pet.display_name(),
                        levels.last().copied().unwrap()
                    ));
                    let learned = pet.refresh_abilities();
                    if !learned.is_empty() {
                        lines.push(format!("Новые приёмы: {}", learned.join(", ")));
                    }
                    if pet.is_ready_to_evolve() {
                        lines.push(format!("{}: доступна эволюция!", pet.display_name()));
                    }
                }
            }
            for line in lines {
                self.log(line);
            }
        }
        self.stats.expeditions += 1;
        let mut report = format!(
            "Поход завершён: +{} монет, добыча {}.",
            outcome.coins,
            describe_loot(&outcome.loot)
        );
        if !outcome.food.is_empty() {
            let total: u32 = outcome.food.iter().map(|(_, n)| *n).sum();
            let kinds: Vec<String> = outcome
                .food
                .iter()
                .take(4)
                .map(|(i, n)| format!("{} ×{}", FOODS[*i].name, n))
                .collect();
            report.push_str(&format!(
                " Продукты ({}): {}.",
                total,
                kinds.join(", ")
            ));
        }
        if !outcome.potions.is_empty() {
            let potions: Vec<String> = outcome
                .potions
                .iter()
                .map(|(p, n)| format!("{} ×{}", p.name(), n))
                .collect();
            report.push_str(&format!(" Найдены зелья: {}.", potions.join(", ")));
        }
        for line in &outcome.lines {
            report.push_str(&format!("\n{}", line));
        }
        self.log(report.clone());
        Ok(report)
    }

    pub fn cancel_expedition(&mut self, exp_id: u64) -> Result<String, String> {
        let pos = self
            .expeditions
            .iter()
            .position(|e| e.id == exp_id)
            .ok_or("Поход не найден")?;
        let exp = self.expeditions.remove(pos);
        for id in exp.members {
            if let Some(pet) = self.pet_mut(id) {
                pet.care.vigor -= 5.0;
                pet.care.clamp();
            }
        }
        let msg = "Отряд возвращён досрочно, без добычи.".to_string();
        self.log(msg.clone());
        Ok(msg)
    }

    // ---------------------------------------------------------- статистика ---

    pub fn vitals_line(&self) -> String {
        format!(
            "Питомцев: {}/{} · Яиц: {}/{} · Отряд: {}",
            self.pets.len(),
            MAX_PETS,
            self.eggs.len(),
            MAX_EGGS,
            self.active_squad_ref().map(|s| s.name.as_str()).unwrap_or("—")
        )
    }

    pub fn next_goal_hint(&self) -> String {
        if self.pets.is_empty() {
            if self.eggs_ready(now_secs()) > 0 {
                return "Яйцо готово! Загляните в «Инкубатор» и вылупите питомца.".into();
            }
            return "Дождитесь, когда яйцо в инкубаторе будет готово.".into();
        }
        if self.ready_to_evolve().iter().any(|_| true) {
            return "Кто-то готов к эволюции — экран «Питомцы».".into();
        }
        if self.squad_pets().is_empty() {
            return "Соберите отряд из питомцев на экране «Отряд».".into();
        }
        // непрочитанная почта — короткое дело, о ней стоит напомнить
        let unread = crate::letters::unread_count(&self.mail);
        if unread > 0 {
            return format!(
                "На почте {} непрочитанных — загляните в раздел «Почта».",
                unread
            );
        }
        if !self.treks.is_empty() {
            return "Отряд на дальней дороге — выбирайте тропу в «Далёкий поход».".into();
        }
        if self.player.inventory.count(Resource::Food) < 2 {
            return "Еда заканчивается — отправьте отряд по «Луговым тропам».".into();
        }
        let max_level = self.pets.iter().map(|p| p.level).max().unwrap_or(1);
        let locked = crate::data::ZONES.iter().find(|z| z.req_level > max_level);
        if let Some(z) = locked {
            return format!("Открывается зона «{}» — прокачайте питомцев.", z.name);
        }
        "Всё хорошо! Загляните в магазин и на арену.".into()
    }

    // ------------------------------------------------------- далёкие походы ---

    /// Можно ли отправить отряд в этот маршрут: уровень и снаряжение.
    pub fn route_status(&self, route_idx: usize) -> Result<(), String> {
        let route = crate::trek::ROUTES.get(route_idx).ok_or("Нет такого маршрута")?;
        let lvl = self.squad_avg_level();
        if lvl < route.min_level as f32 {
            return Err(format!(
                "Нужен средний уровень отряда {} — сейчас {:.0}.",
                route.min_level, lvl
            ));
        }
        if !self.kit.has(route.needs) {
            return Err(format!("Нужна вещь в сумке: {}.", route.needs.name()));
        }
        Ok(())
    }

    /// Отправиться в далёкий поход. Снаряжение не тратится на старт:
    /// оно нужно только для отдельных троп.
    pub fn start_trek(&mut self, route_idx: usize, now: u64) -> Result<String, String> {
        let route = crate::trek::ROUTES.get(route_idx).ok_or("Нет такого маршрута")?;
        self.route_status(route_idx)?;
        let busy = self.pets_on_expedition();
        let trek_ids: Vec<u64> = self.treks.iter().flat_map(|t| t.members.clone()).collect();
        let members: Vec<u64> = self
            .squad_members()
            .into_iter()
            .filter(|id| {
                if busy.contains(id) || trek_ids.contains(id) {
                    return false;
                }
                self.pet(*id).map(|p| p.can_expedition().is_ok()).unwrap_or(false)
            })
            .collect();
        if members.is_empty() {
            return Err("Отряду не из чего собрать поход: все заняты или устали.".into());
        }
        let id = self.new_id();
        let seed = self.rng.next_u64();
        let trek = Trek::new(id, route_idx, seed, members, now);
        self.treks.push(trek);
        let line = format!(
            "Отряд уходит в далёкий поход «{}» — {} этапов.",
            route.name, route.stages
        );
        self.log(line.clone());
        let weather = crate::chronicle::weather_tail(self.event.as_ref(), now);
        self.chronicle.say_now(
            now,
            None,
            format!("Отряд ушёл в далёкий поход «{}».", route.name),
            NoteKind::Road,
            crate::pet::Mood::Happy,
            weather,
        );
        Ok(line)
    }

    /// Пройти этап далёкого похода выбором `choice`.
    pub fn trek_step(&mut self, trek_id: u64, choice: usize, now: u64) -> Result<String, String> {
        let idx = self
            .treks
            .iter()
            .position(|t| t.id == trek_id)
            .ok_or("Поход не найден")?;
        if self.treks[idx].finished {
            return Err("Поход уже завершён.".into());
        }
        if choice >= self.treks[idx].options.len() {
            return Err("Нет такого варианта пути.".into());
        }
        let need = self.treks[idx].options[choice].needs;
        if let Some(need) = need {
            if !self.kit.take(need) {
                return Err(format!("Тут нужна вещь: {}. Её нет в сумке.", need.name()));
            }
        }
        let power = self.squad_avg_level().max(1.0) as u32;
        let (lines, stage, total, done, members) = {
            let trek = &mut self.treks[idx];
            let lines = trek.advance(choice, power);
            (lines, trek.stage, trek.total, trek.finished, trek.members.clone())
        };
        let mut text = format!("Этап {}/{}.", stage, total);
        for l in &lines {
            text.push('\n');
            text.push_str(l);
        }
        // отряд устаёт на дороге
        for id in &members {
            if let Some(pet) = self.pet_mut(*id) {
                pet.care.vigor = (pet.care.vigor - 3.0).max(0.0);
                pet.care.clamp();
            }
        }
        let weather = crate::chronicle::weather_tail(self.event.as_ref(), now);
        let voice = self
            .treks
            .iter()
            .find(|t| t.id == trek_id)
            .and_then(|t| t.members.first().copied())
            .and_then(|id| self.pet(id).map(|p| p.display_name().to_string()));
        for line in &lines {
            self.chronicle.say_now(
                now,
                voice.as_deref(),
                line.clone(),
                NoteKind::Road,
                crate::pet::Mood::Content,
                weather,
            );
        }
        if done {
            let report = self.finish_trek(trek_id, now)?;
            self.log(report.clone());
            return Ok(format!("{}\n{}", text, report));
        }
        Ok(text)
    }

    /// Завершить поход: выдать добычу и вернуть отряд.
    pub fn finish_trek(&mut self, trek_id: u64, now: u64) -> Result<String, String> {
        let pos = self
            .treks
            .iter()
            .position(|t| t.id == trek_id)
            .ok_or("Поход не найден")?;
        let trek = self.treks.remove(pos);
        let member_ids = trek.members.clone();
        let mut report = format!(
            "Далёкий поход «{}» завершён: +{} монет.",
            trek.title, trek.coins
        );
        for (res, n) in &trek.loot {
            if *res == Resource::Food {
                self.grant_food(*n, &[]);
            } else {
                self.player.inventory.add(*res, *n);
            }
        }
        self.player.inventory.add_coins(trek.coins);
        self.stats.coins_earned += trek.coins;
        for (idx, n) in &trek.food {
            self.player.inventory.add_food(*idx, *n);
        }
        if !trek.food.is_empty() {
            let total: u32 = trek.food.iter().map(|(_, n)| *n).sum();
            report.push_str(&format!("\nПродукты ({}):", total));
            for (idx, n) in trek.food.iter().take(6) {
                report.push_str(&format!("\n  {} ×{}", crate::data::food::food_name(*idx), n));
            }
        }
        if !trek.loot.is_empty() {
            report.push_str("\nДобыча:");
            for (res, n) in &trek.loot {
                report.push_str(&format!("\n  {} ×{}", res.name(), n));
            }
        }
        if !trek.gear_found.is_empty() {
            let mut seen: Vec<crate::trek::GearKind> = Vec::new();
            for g in &trek.gear_found {
                if !seen.contains(g) {
                    seen.push(*g);
                    self.kit.add(*g, 1);
                    report.push_str(&format!("\nНайдено снаряжение: {}", g.name()));
                }
            }
        }
        if let Some(artifact_id) = trek.artifact {
            if self.player.inventory.add_artifact(artifact_id) {
                let name = crate::data::artifact(artifact_id)
                    .map(|a| a.name)
                    .unwrap_or("реликвия");
                report.push_str(&format!("\nНайдена реликвия «{}»!", name));
            } else {
                self.player.inventory.add_coins(400);
                report.push_str("\nРеликвия уже была — торговец дал 400 монет.");
            }
        }
        if trek.egg && self.eggs.len() < MAX_EGGS {
            let bonus = self.event_bonus();
            let egg = Egg::new(
                self.new_id(),
                if self.rng.chance(35.0) {
                    crate::data::species::Rarity::Rare
                } else {
                    crate::data::species::Rarity::Common
                },
                &mut self.rng,
                now,
                bonus.elements,
                bonus.bias(),
            );
            let title = egg.title().to_string();
            self.eggs.push(egg);
            report.push_str(&format!("\nНайдено яйцо: {}", title));
        }
        let hurt = trek.hurt;
        for id in &member_ids {
            if let Some(pet) = self.pet_mut(*id) {
                pet.care.health = (pet.care.health - hurt * 0.4).max(0.0);
                pet.care.vigor = (pet.care.vigor - 8.0).max(0.0);
                pet.care.clamp();
                pet.expeditions_done += 1;
                pet.expedition_secs += 3 * crate::time::HOUR;
            }
            let mut extra = Vec::new();
            if let Some(pet) = self.pet_mut(*id) {
                let levels = pet.gain_exp(trek.exp.max(20));
                if !levels.is_empty() {
                    extra.push(format!(
                        "{} достиг(ла) {} уровня!",
                        pet.display_name(),
                        levels.last().copied().unwrap()
                    ));
                    let learned = pet.refresh_abilities();
                    if !learned.is_empty() {
                        extra.push(format!("Новые приёмы: {}", learned.join(", ")));
                    }
                }
            }
            for line in extra {
                report.push('\n');
                report.push_str(&line);
            }
        }
        self.stats.expeditions += 1;
        self.chronicle.say_now(
            now,
            None,
            format!("Отряд вернулся из далёкого похода «{}».", trek.title),
            NoteKind::Road,
            crate::pet::Mood::Happy,
            None,
        );
        Ok(report)
    }

    /// Отменить далёкий поход — отряд возвращается без добычи.
    pub fn cancel_trek(&mut self, trek_id: u64) -> Result<String, String> {
        let pos = self
            .treks
            .iter()
            .position(|t| t.id == trek_id)
            .ok_or("Поход не найден")?;
        let trek = self.treks.remove(pos);
        Ok(format!(
            "Отряд вернулся с полпути: «{}» прерван.",
            trek.title
        ))
    }

    /// Питомцы, свободные от всех видов походов.
    pub fn trek_ready(&self) -> bool {
        !self.treks.is_empty()
    }

    // -------------------------------------------------------- письма соседей ---

    /// Выбрать ответ на письмо. `idx` — номер варианта.
    pub fn answer_letter(&mut self, letter_id: u64, idx: usize, now: u64) -> Result<String, String> {
        let pos = self
            .mail
            .iter()
            .position(|l| l.id == letter_id)
            .ok_or("Письмо не найдено")?;
        if self.mail[pos].answered.is_some() {
            return Err("На это письмо уже отвечено.".into());
        }
        let replies = self.mail[pos].options();
        if idx >= replies.len() {
            return Err("Нет такого варианта ответа.".into());
        }
        let reply = replies[idx].clone();
        let from = self.mail[pos].from().to_string();
        let power = self.mail[pos].power;
        let mut out = format!("{}: «{}»", from, reply.label);
        match reply.effect {
            crate::letters::Effect::Nothing => {
                out.push_str("\nСосед пожал плечами и ушёл.");
            }
            crate::letters::Effect::Coins(n) => {
                self.player.inventory.add_coins(n);
                out.push_str(&format!("\nПолучено {} монет.", n));
            }
            crate::letters::Effect::Res(res, n) => {
                self.player.inventory.add(res, n);
                out.push_str(&format!("\nПолучено: {} {} шт.", res.name(), n));
            }
            crate::letters::Effect::Food(idx, n) => {
                self.player.inventory.add_food(idx, n);
                out.push_str(&format!(
                    "\nПолучено: {} ×{}",
                    crate::data::food::food_name(idx),
                    n
                ));
            }
            crate::letters::Effect::Exp(n) => {
                for pet in self.squads.iter().flat_map(|s| s.members.clone()).collect::<Vec<_>>() {
                    if let Some(pet) = self.pet_mut(pet) {
                        pet.gain_exp(n);
                    }
                }
                out.push_str(&format!("\nОпыт отряда: +{}.", n));
            }
            crate::letters::Effect::Bond(n) => {
                for id in self.squad_members() {
                    if let Some(pet) = self.pet_mut(id) {
                        pet.bond = (pet.bond + n).min(100.0);
                    }
                }
                out.push_str("\nОтряд стал ближе друг к другу.");
            }
            crate::letters::Effect::Hurt(n) => {
                for id in self.squad_members() {
                    if let Some(pet) = self.pet_mut(id) {
                        pet.care.health = (pet.care.health - n).max(1.0);
                        pet.care.clamp();
                    }
                }
                out.push_str("\nКто-то из отряда пострадал.");
            }
            crate::letters::Effect::LoanOut(res, n) => {
                if self.player.inventory.count(res) >= n {
                    self.player.inventory.take(res, n);
                    self.debts.push((now + 2 * crate::time::DAY, res, n * 2));
                    out.push_str(&format!(
                        "\nВы одолжили {} {} — вернут вдвое через два дня.",
                        n,
                        res.name()
                    ));
                } else {
                    out.push_str("\nОтдать было нечего, и разговор не состоялся.");
                }
            }
            crate::letters::Effect::FoodOut(idx, n) => {
                if self.player.inventory.take_food(idx, n) {
                    self.player.inventory.add_coins(120);
                    out.push_str("\nВы поделились едой — в ответ дали 120 монет.");
                } else {
                    out.push_str("\nТакой еды не нашлось, и вы развели руками.");
                }
            }
        }
        if let Some(l) = self.mail.get_mut(pos) {
            l.answered = Some(idx);
            l.read = true;
        }
        let _ = power;
        self.log(out.clone());
        Ok(out)
    }

    /// Приходят ли письма: не чаще раза в час, не больше трёх в сутки,
    /// и только если на почте меньше двух непрочитанных.
    pub fn deliver_letters(&mut self, now: u64) -> Vec<String> {
        let mut out = Vec::new();
        if now < self.next_letter_at {
            return out;
        }
        let day = now / crate::time::DAY;
        if day != self.letter_day {
            self.letter_day = day;
            self.letters_today = 0;
        }
        let unread = crate::letters::unread_count(&self.mail);
        if unread >= crate::letters::MAX_UNREAD || self.letters_today >= crate::letters::DAILY_MAX as u32 {
            // ждём, пока разберут почту; в новый час попробуем снова
            self.next_letter_at = now + crate::time::HOUR;
            return out;
        }
        self.letter_seed = self
            .letter_seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let power = self.squad_avg_level().max(1.0) as u32;
        let id = self.new_id();
        let letter = Letter::new(id, self.letter_seed, power, now);
        let title = letter.title();
        self.mail.push(letter);
        self.letters_today += 1;
        // следующее письмо — через случайный час из трёх
        let gap = self.rng.range(
            crate::time::HOUR as i64,
            (3 * crate::time::HOUR) as i64,
        ) as u64;
        self.next_letter_at = now + gap;
        out.push(format!("В почтовый ящик упало письмо: «{}».", title));
        out
    }

    /// Отметить письмо прочитанным.
    pub fn read_letter(&mut self, letter_id: u64) {
        if let Some(l) = self.mail.iter_mut().find(|l| l.id == letter_id) {
            l.read = true;
        }
    }

    /// Удалить разобранные письма.
    pub fn clear_answered_mail(&mut self) -> usize {
        let before = self.mail.len();
        self.mail
            .retain(|l| l.answered.is_none() && !l.read);
        before - self.mail.len()
    }

    /// Начислить возврат по займам, срок которых подошёл.
    fn settle_debts(&mut self, now: u64) -> Vec<String> {
        let mut out = Vec::new();
        let mut i = 0;
        let mut due: Vec<(Resource, u32)> = Vec::new();
        while i < self.debts.len() {
            if self.debts[i].0 <= now {
                let (_, res, n) = self.debts.remove(i);
                due.push((res, n));
            } else {
                i += 1;
            }
        }
        for (res, n) in due {
            self.player.inventory.add(res, n);
            out.push(format!(
                "Сосед вернул долг: {} ×{}.",
                res.name(),
                n
            ));
        }
        out
    }

}

/// Категории еды, которые отряд любит и к которым тяготеют роли.
pub fn food_bias_for(pets: &[&Pet]) -> Vec<(FoodCategory, f32)> {
    let mut bias: Vec<(FoodCategory, f32)> = Vec::new();
    for p in pets {
        if let Some((cat, _)) = bias.iter_mut().find(|(c, _)| *c == p.fav_category) {
            *cat = p.fav_category;
            // увеличиваем вес
            let _ = cat;
        }
        if let Some(entry) = bias.iter_mut().find(|(c, _)| *c == p.fav_category) {
            entry.1 += 1.5;
        } else {
            bias.push((p.fav_category, 1.5));
        }
        if let Some(role) = p.role {
            if let Some(cat) = role.food_bias() {
                if let Some(entry) = bias.iter_mut().find(|(c, _)| *c == cat) {
                    entry.1 += 3.0;
                } else {
                    bias.push((cat, 3.0));
                }
            }
        }
    }
    bias
}

pub fn describe_loot(loot: &[(Resource, u32)]) -> String {
    if loot.is_empty() {
        return "ничего".to_string();
    }
    loot.iter()
        .map(|(r, n)| format!("{} {}", n, r.name().to_lowercase()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Сколько опыта осталось до следующего уровня (для интерфейса).
pub fn exp_progress(pet: &Pet) -> (u32, u32) {
    (pet.exp, exp_needed(pet.level))
}

/// Проверка, что покупка возможна по цене.
pub fn affordable(coins: u64, price: u64) -> bool {
    coins >= price
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::species::SPECIES;

    #[test]
    fn sleeping_pet_gets_sleep_lines_not_idle_ones() {
        // Скриншот: питомец спит, а хроника рассказывает, как он разглядывает
        // мотылька. Спящему — только сонные реплики, и без повторов подряд.
        let mut gs = game_with_pets();
        gs.squads[0].members = vec![100];
        for p in gs.pets.iter_mut() {
            p.asleep = true;
        }
        gs.chronicle.clear();
        let mut now = 10_000;
        let mut kinds = 0;
        for _ in 0..12 {
            now += crate::chronicle::MIN_GAP;
            gs.chronicle_weather(now);
            let Some(last) = gs.chronicle.last_text().map(str::to_string) else {
                continue;
            };
            kinds += 1;
            assert!(
                crate::chronicle::sleep_lines().contains(&last.as_str()),
                "спящему досталась бодрая реплика: {last}"
            );
        }
        assert!(kinds >= 3, "хроника почти не писала: {kinds} записей");
    }

    #[test]
    fn chronicle_does_not_repeat_the_same_line() {
        // На скриншоте одна и та же фраза шла через одну. Проверяем именно
        // НОВЫЕ записи: если за шаг ничего не написалось, сравнивать нечего,
        // иначе «повтором» объявлялась предыдущая строка.
        let mut gs = game_with_pets();
        gs.squads[0].members = vec![100];
        gs.chronicle.clear();
        // Фиксированное зерно: иначе тест зависит от системного времени и
        // падает раз в несколько прогонов на неудачной последовательности.
        gs.rng = crate::rng::Rng::new(0x1234_5678);
        let mut now = 20_000;
        let mut recent: Vec<String> = Vec::new();
        for _ in 0..30 {
            now += crate::chronicle::MIN_GAP;
            let before = gs.chronicle.last_text().map(str::to_string);
            gs.chronicle_weather(now);
            let after = gs.chronicle.last_text().map(str::to_string);
            let Some(written) = after else { continue };
            if Some(&written) == before.as_ref() {
                continue;
            }
            assert!(
                !recent.contains(&written),
                "хроника повторила фразу в пределах шести записей: {written}"
            );
            recent.push(written);
            if recent.len() > 6 {
                recent.remove(0);
            }
        }
    }

    fn game_with_pets() -> GameState {
        let mut gs = GameState::new("Тестер");
        gs.eggs.clear();
        for (i, sp) in SPECIES.iter().take(6).enumerate() {
            let mut p = Pet::new(100 + i as u64, i, [6, 6, 6, 6], gs.last_tick);
            p.stage = 3;
            p.level = 10;
            p.refresh_abilities();
            gs.pets.push(p);
            let _ = sp;
        }
        gs.pets[0].id = 100;
        gs.squads[0].members = vec![100, 101, 102];
        for (id, n) in [("chicken", 5), ("carrot", 5), ("apple", 5), ("rice", 5)] {
            if let Some(i) = crate::data::food_index(id) {
                gs.player.inventory.add_food(i, n);
            }
        }
        gs
    }

    #[test]
    fn new_game_has_starter_egg() {
        let gs = GameState::new("Игрок");
        assert_eq!(gs.eggs.len(), 1);
        assert!(gs.pets.is_empty());
        assert!(gs.player.inventory.coins > 0);
    }

    #[test]
    fn starter_egg_hatches_into_pet() {
        let mut gs = GameState::new("Игрок");
        let now = gs.eggs[0].ready_at + 1;
        let id = gs.eggs[0].id;
        let msg = gs.hatch_egg(id, now).unwrap();
        assert!(msg.contains("Вылупился"));
        assert_eq!(gs.pets.len(), 1);
        assert!(gs.eggs.is_empty());
    }

    #[test]
    fn cannot_hatch_before_ready() {
        let mut gs = GameState::new("Игрок");
        let id = gs.eggs[0].id;
        assert!(gs.hatch_egg(id, 0).is_err());
    }

    #[test]
    fn care_consumes_resources() {
        let mut gs = game_with_pets();
        let food_before = gs.player.inventory.total_food();
        gs.pets[0].care.satiety = 10.0;
        gs.feed(100).unwrap();
        assert_eq!(gs.player.inventory.total_food(), food_before - 1);
        assert!(gs.pets[0].care.satiety > 10.0);
    }

    #[test]
    fn feeding_without_food_fails() {
        let mut gs = game_with_pets();
        let total = gs.player.inventory.total_food();
        gs.player.inventory.take_any_food(total, None);
        assert!(gs.feed(100).is_err());
        assert_eq!(gs.player.inventory.total_food(), 0);
    }

    #[test]
    fn scolding_raises_hate() {
        let mut gs = game_with_pets();
        let before = gs.pets[0].hate_meter;
        gs.scold(100).unwrap();
        assert!(gs.pets[0].hate_meter > before);
    }

    #[test]
    fn squad_capacity_is_limited() {
        let mut gs = game_with_pets();
        gs.squads[0].members.clear();
        gs.squad_add(100).unwrap();
        gs.squad_add(101).unwrap();
        gs.squad_add(102).unwrap();
        assert!(gs.squad_add(103).is_err());
    }

    #[test]
    fn training_grants_exp_and_costs() {
        let mut gs = game_with_pets();
        let food = gs.player.inventory.total_food();
        gs.pets[0].level = 1;
        gs.train(100).unwrap();
        assert!(gs.pets[0].level >= 2);
        assert_eq!(gs.player.inventory.total_food(), food - 2);
    }

    #[test]
    fn battle_is_playable_through_game_state() {
        let mut gs = game_with_pets();
        gs.start_battle(0, BattleKind::Mobs, now_secs()).unwrap();
        let mut guard = 0;
        while gs
            .battle
            .as_ref()
            .map(|b| b.finished.is_none())
            .unwrap_or(false)
            && guard < 100
        {
            let _ = gs.battle_ability(0);
            guard += 1;
        }
        let battle = gs.battle.as_ref().unwrap();
        assert!(battle.finished.is_some());
        assert!(gs.battle_rewards_applied);
        let coins = gs.player.inventory.coins;
        assert!(coins > 0);
    }

    #[test]
    fn expedition_flow_works() {
        let mut gs = game_with_pets();
        let now = now_secs();
        gs.start_expedition(0, 0, vec![100, 101], now).unwrap();
        assert!(
            gs.start_expedition(0, 0, vec![100], now).is_err(),
            "дважды в поход нельзя"
        );
        let id = gs.expeditions[0].id;
        assert!(gs.claim_expedition(id, now).is_err());
        let later = now + EXPEDITION_DURATIONS[0].0 + 5;
        let report = gs.claim_expedition(id, later).unwrap();
        assert!(report.contains("Поход завершён"));
        assert_eq!(gs.expeditions.len(), 0);
    }

    #[test]
    fn shop_buy_and_sell() {
        let mut gs = GameState::new("Тестер");
        let now = now_secs();
        gs.player.inventory.add_coins(5_000);
        let coins = gs.player.inventory.coins;
        let bought = gs.shop_buy(true, 0, now);
        assert!(bought.is_ok(), "{:?}", bought);
        assert!(gs.player.inventory.coins < coins);
        let food = gs.player.inventory.count(Resource::Food);
        gs.player.inventory.add(Resource::Food, 5);
        gs.shop_sell(Resource::Food, 5, now).unwrap();
        assert_eq!(gs.player.inventory.count(Resource::Food), food);
    }

    #[test]
    fn shop_rejects_bad_purchase_once_sold_out() {
        let mut gs = GameState::new("Тестер");
        let now = now_secs();
        gs.player.inventory.add_coins(100_000);
        let stock = gs.shop.hourly[0].stock;
        for _ in 0..stock {
            gs.shop_buy(true, 0, now).unwrap();
        }
        assert!(gs.shop_buy(true, 0, now).is_err());
    }

    #[test]
    fn tick_decays_care_and_logs_sickness() {
        let mut gs = game_with_pets();
        let start = gs.last_tick;
        gs.pets[0].care.satiety = 3.0;
        gs.pets[0].care.hydration = 3.0;
        gs.pets[0].care.hygiene = 3.0;
        let events = gs.tick(start + 6 * 3600);
        assert!(!events.is_empty());
        assert!(gs.pets[0].care.satiety < 3.0);
    }

    #[test]
    fn evolved_pet_requires_items() {
        let mut gs = game_with_pets();
        gs.pets[0].level = 18;
        gs.pets[0].stage = 4;
        gs.pets[0].battles_won = 20;
        gs.pets[0].born_at = gs.last_tick.saturating_sub(100 * 3600);
        gs.player.inventory.add(Resource::Core, 50);
        gs.player.inventory.take(
            Resource::Crystal,
            gs.player.inventory.count(Resource::Crystal),
        );
        let err = gs.evolve_pet(100).unwrap_err();
        assert!(err.contains("кристалл"), "сообщение: {}", err);
    }

    #[test]
    fn full_game_smoke_run_does_not_panic() {
        let mut gs = GameState::new("Смок");
        let start = gs.last_tick;
        // вылупляем стартовое яйцо
        let egg_id = gs.eggs[0].id;
        gs.hatch_egg(egg_id, start + 600).unwrap();
        let pet_id = gs.pets[0].id;
        gs.squad_add(pet_id).unwrap();
        for step in 0..40u64 {
            let now = start + step * 120;
            gs.tick(now);
            let _ = gs.feed(pet_id);
            let _ = gs.water(pet_id);
            let _ = gs.play(pet_id);
            let _ = gs.train(pet_id);
            let _ = gs.pat(pet_id);
            let _ = gs.start_battle(0, BattleKind::Mobs, now);
            let mut guard = 0;
            while gs
                .battle
                .as_ref()
                .map(|b| b.finished.is_none())
                .unwrap_or(false)
                && guard < 40
            {
                let _ = gs.battle_ability(0);
                guard += 1;
            }
            gs.close_battle();
            let _ = gs.start_expedition(0, 0, vec![pet_id], now);
            if let Some(e) = gs.expeditions.first() {
                let id = e.id;
                let _ = gs.claim_expedition(id, now + 20_000);
            }
        }
        assert!(!gs.pets.is_empty());
    }
}

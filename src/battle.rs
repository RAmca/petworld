//! Пошаговый бой отряда против мобов и боссов.
//!
//! Действует один активный питомец; если он падает — в бой вступает следующий
//! из отряда. Ненавидящие питомцы могут выйти из-под контроля и применить
//! не тот приём, который вы выбрали.

use crate::data::abilities::{self, AbilityDef, Effect};
use crate::data::items::{Potion, Resource};
use crate::data::species::Rarity;
use crate::data::zones::ZONES;
use crate::element::Element;
use crate::events::EventBonus;
use crate::pet::{AbilityInstance, Pet};
use crate::rng::Rng;

pub const MAX_ENERGY: i32 = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Victory,
    Defeat,
    Fled,
}

#[derive(Clone, Debug, Default)]
pub struct Rewards {
    pub coins: u64,
    pub exp: u32,
    pub loot: Vec<(Resource, u32)>,
    pub egg: Option<Rarity>,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Combatant {
    pub name: String,
    pub element: Element,
    pub max_hp: i32,
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub spd: i32,
    pub energy: i32,
    pub atk_mod: i32,
    pub def_mod: i32,
    pub mod_turns: u8,
    pub poison_turns: u8,
    pub poison_power: i32,
    pub stunned: bool,
    pub pet_id: Option<u64>,
    pub hate: bool,
    pub level: u32,
    pub abilities: Vec<AbilityInstance>,
    pub crit_bonus: f32,
    /// Множитель награды за победу над этим врагом.
    pub reward: f32,
    /// Вероятность «заменить» выбранный приём (для ненавидящих).
    pub chaos: f32,
    pub disobey: f32,
}

impl Combatant {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }

    pub fn atk_total(&self) -> i32 {
        (self.atk as f32 * (1.0 + self.atk_mod as f32 / 100.0)).max(1.0) as i32
    }

    pub fn def_total(&self) -> i32 {
        (self.def as f32 * (1.0 + self.def_mod as f32 / 100.0)).max(0.0) as i32
    }

    pub fn hp_bar(&self) -> (i32, i32) {
        (self.hp, self.max_hp)
    }

    pub fn from_pet(pet: &Pet) -> Combatant {
        let st = pet.stats();
        Combatant {
            name: pet.display_name().to_string(),
            element: pet.element(),
            max_hp: st.hp,
            hp: st.hp,
            atk: st.atk,
            def: st.def,
            spd: st.spd,
            energy: pet.start_energy(),
            atk_mod: 0,
            def_mod: 0,
            mod_turns: 0,
            poison_turns: 0,
            poison_power: 0,
            stunned: false,
            pet_id: Some(pet.id),
            hate: pet.hate,
            level: pet.level,
            abilities: pet.abilities.clone(),
            crit_bonus: pet.crit_bonus(),
            reward: 1.0,
            chaos: pet.chaos_chance(),
            disobey: pet.disobey_chance(),
        }
    }

    pub fn mobility(&self) -> String {
        self.name.clone()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleKind {
    Mobs,
    Boss,
    RareBoss,
}

impl BattleKind {
    pub fn is_boss(self) -> bool {
        matches!(self, BattleKind::Boss | BattleKind::RareBoss)
    }

    pub fn label(self) -> &'static str {
        match self {
            BattleKind::Mobs => "Бой",
            BattleKind::Boss => "БОСС",
            BattleKind::RareBoss => "РЕДКИЙ БОСС",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Battle {
    pub zone: usize,
    pub kind: BattleKind,
    pub is_boss: bool,
    pub rare_boss: bool,
    /// Шанс найти яйцо после победы (в процентах).
    pub egg_chance: f32,
    /// Бонусы текущего мирового события.
    pub event: EventBonus,
    pub squad: Vec<Combatant>,
    pub enemies: Vec<Combatant>,
    pub active: usize,
    pub round: u32,
    pub log: Vec<String>,
    pub finished: Option<Outcome>,
    pub rewards: Option<Rewards>,
    /// Приём, который выбран игроком в этом раунде (для интерфейса).
    pub last_used: Option<String>,
}

/// Какая стадия эволюции ожидается у игрока на этом уровне.
fn expected_stage(level: u32) -> f32 {
    match level {
        0..=3 => 0.30,
        4..=9 => 0.52,
        10..=17 => 0.76,
        _ => 1.0,
    }
}

/// Характеристики моба считаются от «эталонного» питомца того же уровня:
/// так сложность не проваливается на ранних стадиях и не становится смешной
/// на поздних, когда у игрока появляются мощные приёмы.
pub fn enemy_stats(
    mob_level: u32,
    hp_mul: f32,
    atk_mul: f32,
    def_mul: f32,
    spd_mul: f32,
) -> (i32, i32, i32, i32) {
    let lv = 1.0 + 0.07 * mob_level.saturating_sub(1) as f32;
    let stage = expected_stage(mob_level);
    let hp_ref = 205.0 * lv * stage;
    let atk_ref = 52.0 * lv * stage;
    let def_ref = 42.0 * lv * stage;
    let spd_ref = 46.0 * lv * stage;
    let power_growth = 0.68 + mob_level as f32 * 0.011;
    let hp = (atk_ref * 3.2 * hp_mul * power_growth) as i32;
    let atk = (hp_ref * 0.11 * atk_mul) as i32;
    let def = (def_ref * def_mul) as i32;
    let spd = (spd_ref * spd_mul) as i32;
    (hp.max(8), atk.max(3), def.max(0), spd.max(1))
}

/// Характеристики босса считаются от «эталонного» отряда, а не от мобов:
/// так босс остаётся сложным вызовом в любой зоне, а не лотереей.
pub fn boss_stats(
    level: u32,
    hp_mul: f32,
    atk_mul: f32,
    def_mul: f32,
    spd_mul: f32,
    rare: bool,
) -> (i32, i32, i32, i32) {
    let lv = 1.0 + 0.07 * level.saturating_sub(1) as f32;
    let stage = expected_stage(level);
    let hp_flavor = (hp_mul / 2.0).clamp(0.8, 1.4);
    let atk_flavor = (atk_mul / 1.2).clamp(0.85, 1.25);
    let def_flavor = (def_mul / 1.4).clamp(0.8, 1.2);
    let spd_flavor = (spd_mul / 1.0).clamp(0.75, 1.2);
    let rare_hp = if rare { 1.22 } else { 1.0 };
    let rare_atk = if rare { 1.08 } else { 1.0 };
    let hp = (205.0 * lv * stage * 2.3 * hp_flavor * rare_hp) as i32;
    let atk = (52.0 * lv * stage * 0.78 * atk_flavor * rare_atk) as i32;
    let def = (42.0 * lv * stage * 0.95 * def_flavor) as i32;
    let spd = (46.0 * lv * stage * 0.9 * spd_flavor) as i32;
    (hp.max(20), atk.max(4), def.max(0), spd.max(1))
}

impl Battle {
    #[allow(clippy::too_many_arguments)]
    fn make_enemy(
        name: String,
        element: Element,
        level: u32,
        hp: i32,
        atk: i32,
        def: i32,
        spd: i32,
        reward: f32,
    ) -> Combatant {
        Combatant {
            name,
            element,
            max_hp: hp,
            hp,
            atk,
            def,
            spd,
            energy: 100,
            atk_mod: 0,
            def_mod: 0,
            mod_turns: 0,
            poison_turns: 0,
            poison_power: 0,
            stunned: false,
            pet_id: None,
            hate: false,
            level,
            abilities: Vec::new(),
            crit_bonus: 0.0,
            reward,
            chaos: 0.0,
            disobey: 0.0,
        }
    }

    pub fn new(
        zone_idx: usize,
        kind: BattleKind,
        squad_pets: &[&Pet],
        rng: &mut Rng,
        event: EventBonus,
    ) -> Battle {
        let z = &ZONES[zone_idx];
        let squad: Vec<Combatant> = squad_pets.iter().map(|p| Combatant::from_pet(p)).collect();
        let mut enemies = Vec::new();
        let mut egg_chance = 0.0f32;

        match kind {
            BattleKind::Boss | BattleKind::RareBoss => {
                let boss = if kind == BattleKind::RareBoss {
                    &z.boss_rare
                } else {
                    &z.boss
                };
                let level = z.req_level + boss.level_offset;
                let (hp, atk, def, spd) = boss_stats(
                    level,
                    boss.hp_mul,
                    boss.atk_mul,
                    boss.def_mul,
                    boss.spd_mul,
                    kind == BattleKind::RareBoss,
                );
                egg_chance = boss.egg_chance;
                enemies.push(Self::make_enemy(
                    boss.name.to_string(),
                    boss.element,
                    level,
                    hp,
                    atk,
                    def,
                    spd,
                    boss.reward_mul,
                ));
            }
            BattleKind::Mobs => {
                let count = if z.req_level >= 10 && rng.chance(30.0) {
                    2
                } else {
                    1
                };
                for _ in 0..count {
                    let m = rng.pick(z.mobs);
                    let scale = if count == 2 { 0.72 } else { 1.0 };
                    let level = z.req_level + m.level_offset;
                    let (hp, atk, def, spd) = enemy_stats(
                        level,
                        m.hp_mul * scale,
                        m.atk_mul * scale,
                        m.def_mul * scale,
                        m.spd_mul,
                    );
                    enemies.push(Self::make_enemy(
                        m.name.to_string(),
                        m.element,
                        level,
                        hp,
                        atk,
                        def,
                        spd,
                        m.reward_mul,
                    ));
                }
            }
        }

        let mut battle = Battle {
            zone: zone_idx,
            kind,
            is_boss: kind.is_boss(),
            rare_boss: kind == BattleKind::RareBoss,
            egg_chance,
            event,
            squad,
            enemies,
            active: 0,
            round: 1,
            log: Vec::new(),
            finished: None,
            rewards: None,
            last_used: None,
        };
        let squad_names: Vec<String> = battle.squad.iter().map(|c| c.name.clone()).collect();
        let enemy_names: Vec<String> = battle.enemies.iter().map(|e| e.name.clone()).collect();
        let header = format!(
            "{}: отряд «{}» против врага: {}",
            kind.label(),
            squad_names.join(", "),
            enemy_names.join(" и ")
        );
        battle.push(header);
        if event.active {
            let names: Vec<&str> = event.elements.iter().map(|e| e.name()).collect();
            battle.push(format!(
                "Событие «{}»: {} бьют сильнее.",
                event.name,
                names.join(" и ")
            ));
        }
        battle
    }

    fn push(&mut self, line: impl Into<String>) {
        self.log.push(line.into());
        if self.log.len() > 200 {
            self.log.remove(0);
        }
    }

    pub fn zone(&self) -> &'static crate::data::Zone {
        &ZONES[self.zone]
    }

    pub fn active(&self) -> &Combatant {
        &self.squad[self.active]
    }

    pub fn active_mut(&mut self) -> &mut Combatant {
        &mut self.squad[self.active]
    }

    fn first_alive_enemy(&self) -> Option<usize> {
        self.enemies.iter().position(|e| e.alive())
    }

    fn alive_squad(&self) -> Vec<usize> {
        self.squad
            .iter()
            .enumerate()
            .filter(|(_, c)| c.alive())
            .map(|(i, _)| i)
            .collect()
    }

    fn ensure_active_alive(&mut self) {
        if !self.squad[self.active].alive() {
            if let Some(i) = self.squad.iter().position(|c| c.alive()) {
                self.active = i;
                let name = self.squad[i].name.clone();
                self.push(format!("На поле выходит {}", name));
            }
        }
    }

    /// Список доступных приёмов активного питомца.
    pub fn available_abilities(&self) -> Vec<(usize, &AbilityInstance, &'static AbilityDef)> {
        self.squad[self.active]
            .abilities
            .iter()
            .enumerate()
            .filter_map(|(i, inst)| abilities::ability(inst.id).map(|def| (i, inst, def)))
            .collect()
    }

    pub fn can_use(&self, inst: &AbilityInstance) -> bool {
        let def = inst.def();
        self.squad[self.active].energy >= def.cost
    }

    /// Игрок выбирает приём активного питомца. Раунд разрешается сразу.
    pub fn choose_ability(&mut self, ability_idx: usize, rng: &mut Rng) -> Result<(), String> {
        if self.finished.is_some() {
            return Err("Бой уже закончен".into());
        }
        if self.first_alive_enemy().is_none() {
            return Err("Нет цели".into());
        }
        let inst = self.squad[self.active]
            .abilities
            .get(ability_idx)
            .cloned()
            .ok_or_else(|| "Нет такого приёма".to_string())?;
        let def = inst.def();
        let energy = self.squad[self.active].energy;
        if energy < def.cost {
            return Err(format!(
                "Не хватает энергии: нужно {}, есть {}",
                def.cost, energy
            ));
        }

        // выход из-под контроля
        let chaos = self.squad[self.active].chaos;
        let disobey = self.squad[self.active].disobey;
        let mut used = inst.clone();
        if rng.chance(disobey * 100.0) {
            self.push(format!(
                "{} не слушается и пропускает ход!",
                self.squad[self.active].name
            ));
            self.end_round(rng);
            return Ok(());
        }
        if chaos > 0.0 && rng.chance(chaos * 100.0) {
            let pool: Vec<AbilityInstance> = self.squad[self.active].abilities.clone();
            if let Some(other) = pool.get(rng.pick_index(pool.len())) {
                if other.id != used.id && self.squad[self.active].energy >= other.def().cost {
                    self.push(format!(
                        "{} вне себя от ярости и применяет {}!",
                        self.squad[self.active].name,
                        other.def().name
                    ));
                    used = other.clone();
                }
            }
        }

        self.squad[self.active].energy -= used.def().cost;
        self.last_used = Some(used.def().name.to_string());
        let target = self.first_alive_enemy().unwrap();
        self.resolve_ability(&used, target, rng);
        self.end_round(rng);
        Ok(())
    }

    pub fn switch(&mut self, idx: usize, rng: &mut Rng) -> Result<(), String> {
        if self.finished.is_some() {
            return Err("Бой уже закончен".into());
        }
        if idx >= self.squad.len() || !self.squad[idx].alive() {
            return Err("Этот питомец не может выйти в бой".into());
        }
        if idx == self.active {
            return Err("Он уже на поле".into());
        }
        let old = self.squad[self.active].name.clone();
        let new = self.squad[idx].name.clone();
        self.active = idx;
        self.push(format!("{} уходит, в бой вступает {}", old, new));
        self.end_round(rng);
        Ok(())
    }

    /// Использовать зелье в бою (расход из инвентаря делает игра).
    pub fn use_potion(&mut self, potion: Potion, rng: &mut Rng) -> Result<(), String> {
        if self.finished.is_some() {
            return Err("Бой уже закончен".into());
        }
        match potion {
            Potion::Medkit => {
                let max = self.squad[self.active].max_hp;
                let heal = (max as f32 * 0.45) as i32;
                let name = self.squad[self.active].name.clone();
                self.squad[self.active].hp = (self.squad[self.active].hp + heal).min(max);
                self.squad[self.active].poison_turns = 0;
                self.push(format!(
                    "{} пользуется аптечкой: +{} ХП, яд снят",
                    name, heal
                ));
            }
            Potion::Vigor => {
                let name = self.squad[self.active].name.clone();
                self.squad[self.active].energy =
                    (self.squad[self.active].energy + 50).min(MAX_ENERGY);
                self.push(format!("{} выпивает эликсир бодрости: +50 энергии", name));
            }
            Potion::Tonic => {
                let name = self.squad[self.active].name.clone();
                self.squad[self.active].atk_mod = 0;
                self.squad[self.active].mod_turns = 0;
                let heal = (self.squad[self.active].max_hp as f32 * 0.2) as i32;
                self.squad[self.active].hp =
                    (self.squad[self.active].hp + heal).min(self.squad[self.active].max_hp);
                self.push(format!(
                    "{} приходит в себя: +{} ХП, эффекты сняты",
                    name, heal
                ));
            }
            _ => return Err("Это зелье нельзя применить в бою".into()),
        }
        self.end_round(rng);
        Ok(())
    }

    pub fn flee(&mut self, rng: &mut Rng) -> Result<(), String> {
        if self.finished.is_some() {
            return Err("Бой уже закончен".into());
        }
        if self.is_boss {
            return Err("От босса не сбежать".into());
        }
        let spd = self.squad[self.active].spd;
        let chance = (35.0 + spd as f32 * 0.4).clamp(20.0, 85.0);
        if rng.chance(chance) {
            self.push("Отряд отступает без потерь.");
            self.finished = Some(Outcome::Fled);
        } else {
            self.push("Отступление провалилось!");
            self.end_round(rng);
        }
        Ok(())
    }

    fn resolve_ability(&mut self, inst: &AbilityInstance, target: usize, rng: &mut Rng) {
        let def = inst.def();
        let mult = inst.power_mult();
        let user_name = self.squad[self.active].name.clone();
        let user_element = self.squad[self.active].element;
        let acc = def.acc;
        let effects = def.effects;

        let mut total_damage = 0;
        let mut lines: Vec<String> = Vec::new();

        for effect in effects {
            match *effect {
                Effect::Damage { power } => {
                    if !rng.chance(acc * 100.0) {
                        lines.push(format!("{} промахивается!", user_name));
                        continue;
                    }
                    let dmg = self.deal_damage(target, power, mult, rng, user_element);
                    total_damage += dmg;
                    lines.push(format!(
                        "{} применяет «{}»: урон {}",
                        user_name, def.name, dmg
                    ));
                }
                Effect::Multi { power, hits } => {
                    let mut sum = 0;
                    for _ in 0..hits {
                        if rng.chance(acc * 100.0) {
                            sum += self.deal_damage(target, power, mult, rng, user_element);
                        }
                    }
                    if sum == 0 {
                        lines.push(format!("{} промахивается!", user_name));
                    } else {
                        total_damage += sum;
                        lines.push(format!(
                            "{} применяет «{}»: {} удара, суммарный урон {}",
                            user_name, def.name, hits, sum
                        ));
                    }
                }
                Effect::Drain { power } => {
                    if !rng.chance(acc * 100.0) {
                        lines.push(format!("{} промахивается!", user_name));
                        continue;
                    }
                    let dmg = self.deal_damage(target, power, mult, rng, user_element);
                    total_damage += dmg;
                    let heal = dmg / 2;
                    let max = self.squad[self.active].max_hp;
                    self.squad[self.active].hp = (self.squad[self.active].hp + heal).min(max);
                    lines.push(format!(
                        "{} применяет «{}»: урон {}, лечение {}",
                        user_name, def.name, dmg, heal
                    ));
                }
                Effect::Heal { power } => {
                    let heal = (power as f32 * mult) as i32;
                    let max = self.squad[self.active].max_hp;
                    self.squad[self.active].hp = (self.squad[self.active].hp + heal).min(max);
                    lines.push(format!("{} восстанавливает {} ХП", user_name, heal));
                }
                Effect::HealAll { power } => {
                    let heal = (power as f32 * mult) as i32;
                    for c in self.squad.iter_mut() {
                        if c.alive() {
                            c.hp = (c.hp + heal).min(c.max_hp);
                        }
                    }
                    lines.push(format!("Отряд восстанавливает по {} ХП", heal));
                }
                Effect::BuffAtk { pct, turns } => {
                    self.squad[self.active].atk_mod = pct;
                    self.squad[self.active].mod_turns = turns;
                    lines.push(format!(
                        "{} становится сильнее (+{}% атаки)",
                        user_name, pct
                    ));
                }
                Effect::BuffDef { pct, turns } => {
                    self.squad[self.active].def_mod = pct;
                    self.squad[self.active].mod_turns = turns;
                    lines.push(format!("{} укрепляется (+{}% защиты)", user_name, pct));
                }
                Effect::DebuffDef { pct, turns } => {
                    self.enemies[target].def_mod = -pct;
                    self.enemies[target].mod_turns = turns;
                    lines.push(format!("Защита врага снижена на {}%", pct));
                }
                Effect::DebuffAtk { pct, turns } => {
                    self.enemies[target].atk_mod = -pct;
                    self.enemies[target].mod_turns = turns;
                    lines.push(format!("Атака врага снижена на {}%", pct));
                }
                Effect::Poison { power, turns } => {
                    self.enemies[target].poison_turns =
                        self.enemies[target].poison_turns.max(turns);
                    self.enemies[target].poison_power =
                        self.enemies[target].poison_power.max(power);
                    lines.push(format!("Враг отравлен ({} урона в ход)", power));
                }
                Effect::Stun { chance } => {
                    if rng.chance(chance) {
                        self.enemies[target].stunned = true;
                        lines.push("Враг оглушён!".to_string());
                    }
                }
                Effect::Energy { amount } => {
                    self.squad[self.active].energy =
                        (self.squad[self.active].energy + amount).min(MAX_ENERGY);
                    lines.push(format!("+{} энергии", amount));
                }
            }
        }

        for line in lines {
            self.push(line);
        }
        if total_damage > 0 {
            let weak = self.enemies[target].element.weak_to();
            if weak.contains(&user_element) {
                self.push("Это было очень эффективно!".to_string());
            }
        }
        if !self.enemies[target].alive() {
            let name = self.enemies[target].name.clone();
            self.push(format!("{} повержен!", name));
        }
    }

    fn deal_damage(
        &mut self,
        target: usize,
        power: i32,
        mult: f32,
        rng: &mut Rng,
        element: Element,
    ) -> i32 {
        let attacker_atk = self.squad[self.active].atk_total();
        let defender_def = self.enemies[target].def_total();
        let eff = element.effectiveness(self.enemies[target].element);
        let crit = rng.chance(8.0 + self.squad[self.active].crit_bonus);
        let variance = rng.frange(0.9, 1.1);
        let base = attacker_atk as f32 * (power as f32 / 60.0) * mult;
        let reduction = 1.0 - defender_def as f32 / (defender_def as f32 + 260.0);
        let event_mul = self.event.damage_multiplier(element);
        let mut dmg = base * reduction * eff * variance * event_mul;
        if crit {
            dmg *= 1.5;
        }
        let dmg = dmg.max(1.0) as i32;
        self.enemies[target].hp -= dmg;
        if crit {
            self.push("Критический удар!");
        }
        dmg
    }

    fn enemy_attack(&mut self, enemy_idx: usize, rng: &mut Rng) {
        if self.finished.is_some() {
            return;
        }
        let alive = self.alive_squad();
        if alive.is_empty() {
            return;
        }
        // обычно бьют активного, иногда — случайного
        let target = if rng.chance(70.0) && self.squad[self.active].alive() {
            self.active
        } else {
            alive[rng.pick_index(alive.len())]
        };
        let enemy_name = self.enemies[enemy_idx].name.clone();
        let enemy_element = self.enemies[enemy_idx].element;
        let is_boss = self.enemies[enemy_idx].name.contains("(босс)");
        let atk = self.enemies[enemy_idx].atk_total();
        let power = if is_boss && self.round % 3 == 0 {
            160.0
        } else {
            rng.frange(85.0, 125.0)
        };
        let def = self.squad[target].def_total();
        let eff = enemy_element.effectiveness(self.squad[target].element);
        let reduction = 1.0 - def as f32 / (def as f32 + 260.0);
        let dmg =
            (atk as f32 * power / 100.0 * reduction * eff * rng.frange(0.9, 1.1)).max(1.0) as i32;
        self.squad[target].hp -= dmg;
        let tname = self.squad[target].name.clone();
        if is_boss && self.round % 3 == 0 {
            self.push(format!(
                "{} обрушивает ярость на {}: урон {}",
                enemy_name, tname, dmg
            ));
        } else {
            self.push(format!("{} бьёт {}: урон {}", enemy_name, tname, dmg));
        }
        if !self.squad[target].alive() {
            self.push(format!("{} падает без сил!", tname));
        }
    }

    fn end_round(&mut self, rng: &mut Rng) {
        // яд на всех
        for i in 0..self.enemies.len() {
            if self.enemies[i].poison_turns > 0 && self.enemies[i].alive() {
                let dmg = self.enemies[i].poison_power;
                self.enemies[i].hp -= dmg;
                self.enemies[i].poison_turns -= 1;
                let name = self.enemies[i].name.clone();
                self.push(format!("Яд отнимает у {} {} ХП", name, dmg));
            }
        }
        for i in 0..self.squad.len() {
            if self.squad[i].poison_turns > 0 && self.squad[i].alive() {
                let dmg = self.squad[i].poison_power;
                self.squad[i].hp -= dmg;
                self.squad[i].poison_turns -= 1;
                let name = self.squad[i].name.clone();
                self.push(format!("Яд мучает {}: -{} ХП", name, dmg));
            }
            if self.squad[i].mod_turns > 0 {
                self.squad[i].mod_turns -= 1;
                if self.squad[i].mod_turns == 0 {
                    self.squad[i].atk_mod = 0;
                    self.squad[i].def_mod = 0;
                }
            }
            if self.squad[i].alive() {
                let bonus = self.event.energy_bonus(self.squad[i].element);
                self.squad[i].energy = (self.squad[i].energy + 12 + bonus).min(MAX_ENERGY);
            }
        }
        for i in 0..self.enemies.len() {
            if self.enemies[i].mod_turns > 0 {
                self.enemies[i].mod_turns -= 1;
                if self.enemies[i].mod_turns == 0 {
                    self.enemies[i].atk_mod = 0;
                    self.enemies[i].def_mod = 0;
                }
            }
        }

        self.ensure_active_alive();

        if self.enemies.iter().all(|e| !e.alive()) {
            self.finished = Some(Outcome::Victory);
            return;
        }
        if self.squad.iter().all(|c| !c.alive()) {
            self.finished = Some(Outcome::Defeat);
            return;
        }

        // ход врагов
        for i in 0..self.enemies.len() {
            if !self.enemies[i].alive() {
                continue;
            }
            if self.enemies[i].stunned {
                self.enemies[i].stunned = false;
                let name = self.enemies[i].name.clone();
                self.push(format!("{} оглушён и теряет ход", name));
                continue;
            }
            self.enemy_attack(i, rng);
            // босс бьёт дважды за раунд — держитесь
            if self.is_boss && self.finished.is_none() && self.enemies[i].alive() {
                self.enemy_attack(i, rng);
            }
            if self.squad.iter().all(|c| !c.alive()) {
                self.finished = Some(Outcome::Defeat);
                self.ensure_active_alive();
                return;
            }
        }

        self.ensure_active_alive();
        self.round += 1;
    }

    /// Рассчитать награды за победу. Вызывается один раз.
    pub fn compute_rewards(&mut self, rng: &mut Rng) {
        if self.rewards.is_some() || self.finished != Some(Outcome::Victory) {
            return;
        }
        let z = &ZONES[self.zone];
        let mut coins: u64 = 0;
        let mut exp: u32 = 0;
        let mut loot: Vec<(Resource, u32)> = Vec::new();
        let mut lines: Vec<String> = Vec::new();
        let mut egg: Option<Rarity> = None;

        // опыт и монеты за каждого побеждённого врага
        for enemy in &self.enemies {
            let lvl = enemy.level as f32;
            exp += ((10.0 + lvl * 9.0) * enemy.reward).round() as u32;
            coins += ((8.0 + lvl * 4.0) * enemy.reward).round() as u64;
        }

        // ядра роста: основной лут для эволюции
        for enemy in &self.enemies {
            let level = enemy.level as f32;
            let chance = if self.is_boss {
                100.0
            } else {
                28.0 + level * 0.15
            };
            if rng.chance(chance.min(95.0)) {
                let n = if self.is_boss {
                    rng.range(2, 4 + (level as i64 / 25)) as u32
                } else {
                    1
                };
                loot.push((crate::data::Resource::Core, n.max(1)));
            }
        }

        let table = if self.is_boss { z.boss_drops } else { z.drops };
        for d in table {
            if rng.chance(d.chance * 100.0) {
                let n = rng.range(d.min as i64, d.max as i64) as u32;
                loot.push((d.resource, n));
            }
        }

        if self.is_boss {
            let boss_name = self
                .enemies
                .first()
                .map(|e| e.name.clone())
                .unwrap_or_else(|| "Босс".to_string());
            lines.push(format!("{} повержен!", boss_name));
            if rng.chance(self.egg_chance) {
                egg = Some(roll_egg_grade(rng, if self.rare_boss { 1.6 } else { 1.0 }));
            }
        }

        // объединяем лут
        let mut merged: Vec<(Resource, u32)> = Vec::new();
        for (r, n) in loot {
            if let Some(entry) = merged.iter_mut().find(|(rr, _)| *rr == r) {
                entry.1 += n;
            } else {
                merged.push((r, n));
            }
        }
        lines.push(format!("Награда: +{} монет, +{} опыта", coins, exp));
        self.rewards = Some(Rewards {
            coins,
            exp,
            loot: merged,
            egg,
            lines,
        });
    }
}

/// Градация яйца, которое выпало с босса: чем выше `luck`, тем щедрее.
pub fn roll_egg_grade(rng: &mut Rng, luck: f32) -> Rarity {
    let luck = luck.max(0.1);
    let weights = [
        (70.0 / luck) as u32,
        (22.0 * luck) as u32,
        (6.0 * luck * luck) as u32,
        (1.5 * luck * luck) as u32,
    ];
    Rarity::ALL[rng.weighted_index(&weights)]
}

/// Удобная проверка зоны для интерфейса.
pub fn zone_req(zone_idx: usize) -> u32 {
    ZONES.get(zone_idx).map(|z| z.req_level).unwrap_or(1)
}

pub fn describe_zone(zone_idx: usize) -> String {
    ZONES
        .get(zone_idx)
        .map(|z| format!("{} [{}]", z.name, z.element.name()))
        .unwrap_or_default()
}

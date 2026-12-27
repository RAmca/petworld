//! Автоматический «пробег» игры без интерфейса.
//!
//! Используется в `--self-test` и в интеграционных тестах: случайные действия
//! на десятках игровых часов должны проходить без паник и без нарушения
//! инвариантов (отрицательные ресурсы, пустые способности и т.п.).

use crate::data::items::{Potion, Resource, EXPEDITIONS, EXPEDITION_DURATIONS};
use crate::game::{GameState, MAX_EGGS, MAX_PETS, SQUAD_MAX};
use crate::pet::{exp_needed, MAX_LEVEL, MAX_STAGE};
use crate::rng::Rng;
use crate::time::now_secs;

#[derive(Debug, Default)]
pub struct SimReport {
    pub steps: u64,
    pub battles: u32,
    pub battles_won: u32,
    pub expeditions: u32,
    pub eggs_hatched: u32,
    pub evolutions: u32,
    pub pets: usize,
    pub eggs: usize,
    pub coins: u64,
    pub max_level: u32,
    pub max_stage: u8,
    pub hate_pets: usize,
}

pub fn run_selftest(steps: u64, seed: u64) -> Result<SimReport, String> {
    let mut rng = Rng::new(seed);
    let mut gs = GameState::new("Автотест");
    let now0 = gs.last_tick;
    let mut now = now0;
    let mut report = SimReport::default();

    // немного стартовых ресурсов, чтобы действия были возможны
    gs.player.inventory.add_coins(2_000);
    for _ in 0..3 {
        gs.player.inventory.add(Resource::Food, 5);
        gs.player.inventory.add(Resource::Water, 5);
    }
    gs.player.inventory.add(Resource::Core, 20);
    for (id, n) in [
        ("chicken", 10),
        ("carrot", 10),
        ("apple", 10),
        ("rice", 10),
        ("honey", 5),
    ] {
        if let Some(i) = crate::data::food_index(id) {
            gs.player.inventory.add_food(i, n);
        }
    }
    if std::env::var("SIM_DEBUG").is_ok() {
        eprintln!("start cores: {}", gs.player.inventory.count(Resource::Core));
    }

    for step in 0..steps {
        now += 120 + (rng.range(0, 300) as u64);
        gs.tick(now);
        report.steps = step + 1;

        // --- вылупление ---
        let ready: Vec<u64> = gs
            .eggs
            .iter()
            .filter(|e| e.is_ready(now))
            .map(|e| e.id)
            .collect();
        for id in ready {
            if gs.hatch_egg(id, now).is_ok() {
                report.eggs_hatched += 1;
            }
        }
        // --- пополнение отряда ---
        if gs.squad_ids().len() < SQUAD_MAX {
            let candidates: Vec<u64> = gs
                .pets
                .iter()
                .filter(|p| !gs.squad_ids().contains(&p.id) && gs.pet_available(p.id))
                .map(|p| p.id)
                .collect();
            if let Some(id) = candidates.first().copied() {
                let _ = gs.squad_add(id);
            }
        }

        // «игрок» укладывает уставших спать и будит отдохнувших
        let rest_actions: Vec<u64> = gs
            .pets
            .iter()
            .filter(|p| (p.asleep && p.care.vigor > 85.0) || (!p.asleep && p.care.vigor < 22.0))
            .map(|p| p.id)
            .collect();
        for id in rest_actions {
            let _ = gs.toggle_sleep(id);
        }

        // алтарь: скрещивание взрослых и ритуалы стихии
        if gs.breeding_ready_at == 0 || now >= gs.breeding_ready_at {
            let adults: Vec<u64> = gs
                .pets
                .iter()
                .filter(|p| p.stage >= 4 && !gs.pets_on_expedition().contains(&p.id))
                .map(|p| p.id)
                .collect();
            if adults.len() >= 2 && gs.eggs.len() < MAX_EGGS && rng.chance(30.0) {
                let _ = gs.breed(adults[0], adults[1], now);
            }
        }
        if rng.chance(8.0) && (gs.event.is_none() || !gs.event.unwrap().is_active(now)) {
            let element = petworld_element(&mut rng);
            let _ = gs.summon_event(element, now);
        }

        // надеваем свободные реликвии
        let used: Vec<&'static str> = gs.pets.iter().filter_map(|p| p.artifact).collect();
        let free_artifacts: Vec<String> = gs
            .player
            .inventory
            .artifacts
            .iter()
            .filter(|id| {
                crate::data::artifact(id)
                    .map(|a| !used.contains(&a.id))
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        if let Some(id) = free_artifacts.first().cloned() {
            let target = gs.pets.iter().find(|p| p.artifact.is_none()).map(|p| p.id);
            if let Some(pid) = target {
                let _ = gs.equip_artifact(pid, &id);
            }
        }

        let pet_ids: Vec<u64> = gs.pets.iter().map(|p| p.id).collect();
        if let Some(pid) = pet_ids.get(rng.pick_index(pet_ids.len())).copied() {
            let action = rng.range(0, 11);
            match action {
                0 => {
                    let _ = gs.feed(pid);
                }
                1 => {
                    let _ = gs.water(pid);
                }
                2 => {
                    let _ = gs.play(pid);
                }
                3 => {
                    let _ = gs.pat(pid);
                }
                4 => {
                    let _ = gs.train(pid);
                }
                5 => {
                    if let Err(e) = gs.evolve_pet_at(pid, None, now) {
                        if std::env::var("SIM_DEBUG").is_ok() {
                            eprintln!(
                                "evolve {}: {} (cores {})",
                                pid,
                                e,
                                gs.player.inventory.count(Resource::Core)
                            );
                        }
                    }
                }
                6 => {
                    let idx = rng.pick_index(gs.pet(pid).map(|p| p.abilities.len()).unwrap_or(0));
                    let _ = gs.upgrade_ability(pid, idx);
                }
                7 => {
                    let _ = gs.scold(pid);
                }
                8 => {
                    let _ = gs.wash(pid);
                }
                9 => {
                    let _ = gs.toggle_sleep(pid);
                }
                10 => {
                    let potion =
                        *rng.pick(&[Potion::Medkit, Potion::Tonic, Potion::Snack, Potion::Vigor]);
                    let _ = gs.use_potion_on(pid, potion);
                }
                _ => {
                    // десятое действие — попытка купить яйцо в лавке
                    let _ = gs.shop_buy(false, 0, now);
                }
            }
        }

        // --- бой ---
        if gs.battle.is_none() && !gs.squad_pets().is_empty() && rng.chance(55.0) {
            let unlocked: Vec<usize> = crate::data::ZONES
                .iter()
                .enumerate()
                .filter(|(_, z)| gs.squad_avg_level() >= z.req_level as f32)
                .map(|(i, _)| i)
                .collect();
            if let Some(z) = unlocked.get(rng.pick_index(unlocked.len())).copied() {
                let roll = rng.range(0, 100);
                let kind = if roll < 12 {
                    crate::battle::BattleKind::RareBoss
                } else if roll < 38 {
                    crate::battle::BattleKind::Boss
                } else {
                    crate::battle::BattleKind::Mobs
                };
                if gs.start_battle(z, kind, now).is_ok() {
                    report.battles += 1;
                }
            }
        }
        let mut guard = 0;
        while gs
            .battle
            .as_ref()
            .map(|b| b.finished.is_none())
            .unwrap_or(false)
            && guard < 60
        {
            let pos = gs
                .battle
                .as_ref()
                .map(|b| b.available_abilities().len())
                .unwrap_or(1)
                .max(1);
            let pick = rng.pick_index(pos);
            let inst = gs
                .battle
                .as_ref()
                .and_then(|b| b.available_abilities().get(pick).map(|(i, _, _)| *i));
            if let Some(i) = inst {
                if gs.battle_ability(i).is_err() {
                    let _ = gs.battle_flee();
                }
            } else {
                let _ = gs.battle_flee();
            }
            guard += 1;
        }
        if gs.battle.is_some() {
            report.battles_won = gs.stats.battles_won;
            gs.close_battle();
        }

        // --- походы ---
        if rng.chance(30.0) && gs.expeditions.len() < 2 {
            let free: Vec<u64> = gs
                .pets
                .iter()
                .filter(|p| !gs.pets_on_expedition().contains(&p.id) && p.can_expedition().is_ok())
                .map(|p| p.id)
                .collect();
            if !free.is_empty() {
                let kind = rng.pick_index(EXPEDITIONS.len());
                let dur = rng.pick_index(EXPEDITION_DURATIONS.len());
                let take = (rng.pick_index(3) + 1).min(free.len());
                let members: Vec<u64> = free.into_iter().take(take).collect();
                if gs.start_expedition(kind, dur, members, now).is_ok() {
                    report.expeditions += 1;
                }
            }
        }
        let done: Vec<u64> = gs
            .expeditions
            .iter()
            .filter(|e| e.is_done(now))
            .map(|e| e.id)
            .collect();
        for id in done {
            let _ = gs.claim_expedition(id, now);
        }

        // --- магазин ---
        if rng.chance(20.0) {
            let _ = gs.shop_buy(true, rng.pick_index(6), now);
        }
        if rng.chance(20.0) {
            let _ = gs.shop_buy(false, rng.pick_index(5), now);
        }
        if rng.chance(15.0) {
            let res = *rng.pick(&Resource::ALL);
            let amount = gs.player.inventory.count(res) / 2;
            if amount > 0 {
                let _ = gs.shop_sell(res, amount, now);
            }
        }

        check_invariants(&gs)?;
    }

    report.pets = gs.pets.len();
    report.eggs = gs.eggs.len();
    report.coins = gs.player.inventory.coins;
    report.max_level = gs.pets.iter().map(|p| p.level).max().unwrap_or(0);
    report.max_stage = gs.pets.iter().map(|p| p.stage).max().unwrap_or(0);
    report.hate_pets = gs.pets.iter().filter(|p| p.hate).count();
    report.evolutions = gs.stats.evolutions;
    let _ = now_secs();
    Ok(report)
}

/// Проверка инвариантов состояния.
pub fn check_invariants(gs: &GameState) -> Result<(), String> {
    if gs.pets.len() > MAX_PETS {
        return Err(format!("слишком много питомцев: {}", gs.pets.len()));
    }
    if gs.eggs.len() > MAX_EGGS {
        return Err(format!("слишком много яиц: {}", gs.eggs.len()));
    }
    for p in &gs.pets {
        if p.level == 0 || p.level > MAX_LEVEL {
            return Err(format!(
                "неверный уровень {} у {}",
                p.level,
                p.display_name()
            ));
        }
        if p.stage < 2 || p.stage > MAX_STAGE {
            return Err(format!(
                "неверная стадия {} у {}",
                p.stage,
                p.display_name()
            ));
        }
        let care = [
            p.care.satiety,
            p.care.hydration,
            p.care.joy,
            p.care.hygiene,
            p.care.vigor,
            p.care.health,
        ];
        for v in care {
            if !v.is_finite() || !(0.0..=100.0).contains(&v) {
                return Err(format!(
                    "значение ухода вне диапазона: {} у {}",
                    v,
                    p.display_name()
                ));
            }
        }
        if !(0.0..=100.0).contains(&p.bond) || !(0.0..=100.0).contains(&p.hate_meter) {
            return Err("привязанность/ненависть вне диапазона".to_string());
        }
        if p.abilities.is_empty() {
            return Err(format!("у {} нет способностей", p.display_name()));
        }
        if p.exp >= exp_needed(p.level) && p.level < MAX_LEVEL {
            return Err(format!(
                "опыт не пересчитан в уровень у {}",
                p.display_name()
            ));
        }
        for a in &p.abilities {
            if a.level < 1 || a.level > 5 {
                return Err("уровень способности вне диапазона".to_string());
            }
            if crate::data::ability(a.id).is_none() {
                return Err(format!("неизвестная способность {}", a.id));
            }
        }
        let st = p.stats();
        if st.hp <= 0 || st.atk <= 0 {
            return Err(format!(
                "неположительные характеристики у {}",
                p.display_name()
            ));
        }
    }
    for squad in &gs.squads {
        if squad.members.len() > SQUAD_MAX {
            return Err("в отряде слишком много питомцев".to_string());
        }
        for id in &squad.members {
            if gs.pet(*id).is_none() {
                return Err("в отряде несуществующий питомец".to_string());
            }
        }
    }
    for exp in &gs.expeditions {
        if exp.members.is_empty() {
            return Err("пустой поход".to_string());
        }
        if exp.dur_idx >= EXPEDITION_DURATIONS.len() || exp.kind >= EXPEDITIONS.len() {
            return Err("неверные параметры похода".to_string());
        }
    }
    Ok(())
}

fn petworld_element(rng: &mut Rng) -> crate::element::Element {
    *rng.pick(&crate::element::Element::ALL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selftest_runs_clean() {
        for seed in [1u64, 7, 42] {
            let report = run_selftest(120, seed).expect("автопрогон не должен падать");
            assert!(report.steps >= 100);
        }
    }

    #[test]
    fn long_selftest_progresses() {
        let report = run_selftest(400, 2024).expect("долгий прогон");
        assert!(report.pets > 0, "должны появиться питомцы");
        assert!(report.max_level > 1, "питомцы должны качаться");
        assert!(report.max_stage >= 3, "должны быть эволюции");
    }
}

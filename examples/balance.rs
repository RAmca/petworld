//! Вспомогательная утилита баланса: `cargo run --example balance`.
//!
//! Прогоняет бои отряда из трёх питомцев против каждой зоны при разном
//! уровне и печатает процент побед. Не входит в поставку игры — нужен для
//! настройки чисел.

use petworld::battle::{Battle, BattleKind};
use petworld::data::ZONES;
use petworld::element::Element;
use petworld::events::EventBonus;
use petworld::pet::Pet;
use petworld::rng::Rng;

fn stage_for_level(level: u32) -> u8 {
    if level >= 18 {
        5
    } else if level >= 10 {
        4
    } else if level >= 4 {
        3
    } else {
        2
    }
}

fn squad_for(level: u32, zone_idx: usize) -> Vec<Pet> {
    let stage = stage_for_level(level);
    (0..3)
        .map(|i| {
            let element = Element::ALL[(zone_idx + i + 1) % Element::ALL.len()];
            let species = petworld::data::species_by_element(element)[0];
            let idx = petworld::data::species_index(species.id).unwrap();
            let mut p = Pet::new(i as u64 + 1, idx, [6, 6, 6, 6], 0);
            p.stage = stage;
            p.level = level;
            p.refresh_abilities();
            p
        })
        .collect()
}

/// Отряд из стихий, которые бьют босса сильнее.
fn counter_squad(level: u32, zone_idx: usize) -> Vec<Pet> {
    let boss_el = ZONES[zone_idx].boss.element;
    let stage = stage_for_level(level);
    let mut good: Vec<usize> = petworld::data::SPECIES
        .iter()
        .enumerate()
        .filter(|(_, sp)| sp.element.strong_against().contains(&boss_el) || sp.element == boss_el)
        .map(|(i, _)| i)
        .collect();
    if good.is_empty() {
        good = (0..petworld::data::SPECIES.len()).collect();
    }
    (0..3)
        .map(|i| {
            let species = good[i % good.len()];
            let mut p = Pet::new(i as u64 + 1, species, [6, 6, 6, 6], 0);
            p.stage = stage;
            p.level = level;
            p.refresh_abilities();
            p
        })
        .collect()
}

fn fight(zone_idx: usize, kind: BattleKind, pets: &[Pet], seed: u64) -> (bool, u32, f32) {
    let refs: Vec<&Pet> = pets.iter().collect();
    let mut rng = Rng::new(seed);
    let mut battle = Battle::new(zone_idx, kind, &refs, &mut rng, EventBonus::default());
    let mut guard = 0;
    while battle.finished.is_none() && guard < 300 {
        let list = battle.available_abilities();
        let energy = battle.squad[battle.active].energy;
        let mut best: Option<usize> = None;
        let mut best_dmg = -1i32;
        for (idx, _, def) in &list {
            if def.cost > energy {
                continue;
            }
            let mut dmg = 0;
            for e in def.effects {
                if let petworld::data::Effect::Damage { power } = e {
                    dmg = dmg.max(*power);
                }
                if let petworld::data::Effect::Multi { power, hits } = e {
                    dmg = dmg.max(*power * *hits as i32);
                }
            }
            if dmg > best_dmg {
                best_dmg = dmg;
                best = Some(*idx);
            }
        }
        if let Some(idx) = best {
            let _ = battle.choose_ability(idx, &mut rng);
        } else {
            let _ = battle.flee(&mut rng);
        }
        guard += 1;
    }
    let win = battle.finished == Some(petworld::battle::Outcome::Victory);
    let hp_left: i32 = battle.squad.iter().map(|c| c.hp.max(0)).sum();
    let hp_max: i32 = battle.squad.iter().map(|c| c.max_hp).sum();
    (win, battle.round, hp_left as f32 / hp_max as f32)
}

fn main() {
    println!("--- боссы, отряд подобран против стихии босса ---");
    for (zi, zone) in ZONES.iter().enumerate() {
        let boss_level = zone.req_level + zone.boss.level_offset;
        for gap in [0i32, 2, 4] {
            let level = (boss_level as i32 - gap).max(1) as u32;
            let pets = counter_squad(level, zi);
            let mut wins = 0;
            let n = 40;
            for seed in 0..n {
                if fight(zi, BattleKind::Boss, &pets, seed as u64 * 17 + 3).0 {
                    wins += 1;
                }
            }
            print!(
                "  {:<20} босс ур.{:>2} отряд ур.{:>2} (-{}) — {:>3.0}%  ",
                zone.name,
                boss_level,
                level,
                gap,
                wins as f32 * 100.0 / n as f32
            );
            if gap == 4 {
                println!();
            }
        }
    }

    println!();
    println!(
        "{:<24} {:>5} {:>8} {:>7} {:>7} {:>7}",
        "Зона", "ур.", "победы", "раунды", "ХП%", "босс"
    );
    for (zi, zone) in ZONES.iter().enumerate() {
        for (label, level) in [
            ("req", zone.req_level),
            ("req+3", zone.req_level + 3),
            ("req+6", zone.req_level + 6),
        ] {
            let pets = squad_for(level, zi);
            let mut wins = 0;
            let mut rounds = 0;
            let mut hp = 0.0;
            let n = 40;
            for seed in 0..n {
                let (w, r, h) = fight(zi, BattleKind::Mobs, &pets, seed as u64 * 7 + 11);
                if w {
                    wins += 1;
                }
                rounds += r;
                hp += h;
            }
            let mut bwin = 0;
            for seed in 0..n {
                if fight(zi, BattleKind::Boss, &pets, seed as u64 * 13 + 5).0 {
                    bwin += 1;
                }
            }
            println!(
                "{:<24} {:>5} {:>7.0}% {:>7.1} {:>6.0}% {:>6.0}%",
                format!("{} ({})", zone.name, label),
                level,
                wins as f32 * 100.0 / n as f32,
                rounds as f32 / n as f32,
                hp / n as f32 * 100.0,
                bwin as f32 * 100.0 / n as f32
            );
        }
    }
}

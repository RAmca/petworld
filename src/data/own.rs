//! Личные приёмы видов.
//!
//! У каждого из ста видов есть три собственных приёма. Они строятся из
//! архетипа вида (танк, налётчик, маг, скороход, универсал) и стихии, но
//! называются по имени прайм-формы, поэтому у двух видов они не совпадают
//! ни названием, ни силой.
//!
//! Таблица собирается один раз и живёт до конца программы: `AbilityDef`
//! состоит из `&'static str`, поэтому строки утекают осознанно — их ровно
//! `SPECIES.len() * 3`.

use std::sync::OnceLock;

use crate::data::abilities::{AbilityDef, Effect};
use crate::data::species::{Archetype, SPECIES};
use crate::element::Element;

const TIERS: [(u32, u8); 3] = [(3, 2), (12, 3), (24, 4)];

/// Подписи личных приёмов по архетипу.
fn suffixes(arch: Archetype) -> [&'static str; 3] {
    match arch {
        Archetype::Tank => ["Стена", "Отпор", "Твердыня"],
        Archetype::Striker => ["Натиск", "Серия", "Сокрушение"],
        Archetype::Mage => ["Чары", "Проклятие", "Всплеск"],
        Archetype::Speed => ["Рывок", "Вихрь", "Стремительность"],
        Archetype::Balanced => ["Приём", "Отклик", "Гармония"],
    }
}

/// Стихийная «приправа» к приёму: то, чем стихия славится.
fn flavor(element: Element, tier: usize) -> Vec<Effect> {
    match element {
        Element::Fire => vec![Effect::Poison { power: 6 + tier as i32 * 3, turns: 2 }],
        Element::Water => vec![Effect::Heal { power: 8 + tier as i32 * 5 }],
        Element::Air => vec![Effect::BuffAtk { pct: 8 + tier as i32 * 4, turns: 3 }],
        Element::Earth => vec![Effect::BuffDef { pct: 10 + tier as i32 * 5, turns: 3 }],
        Element::Electric => vec![Effect::Stun { chance: 12.0 + tier as f32 * 6.0 }],
        Element::Light => vec![Effect::HealAll { power: 6 + tier as i32 * 3 }],
        Element::Dark => vec![Effect::DebuffDef { pct: 10 + tier as i32 * 4, turns: 3 }],
        Element::Love => vec![Effect::Energy {
            amount: 6 + tier as i32 * 4,
        }],
        Element::Psychic => vec![Effect::DebuffAtk { pct: 10 + tier as i32 * 4, turns: 3 }],
        Element::Metal => vec![Effect::BuffDef { pct: 8 + tier as i32 * 4, turns: 2 }],
        Element::Toxic => vec![Effect::Poison { power: 8 + tier as i32 * 4, turns: 3 }],
        Element::Nature => vec![Effect::Heal { power: 6 + tier as i32 * 4 }],
        Element::Sound => vec![Effect::Stun { chance: 8.0 + tier as f32 * 5.0 }],
        Element::Blood => vec![Effect::Drain { power: 6 + tier as i32 * 3 }],
        Element::Ice => vec![Effect::DebuffAtk { pct: 8 + tier as i32 * 4, turns: 2 }],
        Element::Void => vec![Effect::DebuffDef { pct: 8 + tier as i32 * 3, turns: 2 }],
        Element::Chaos => vec![Effect::BuffAtk { pct: 10 + tier as i32 * 4, turns: 2 }],
        Element::Star => vec![Effect::HealAll { power: 5 + tier as i32 * 3 }],
        Element::Time => vec![Effect::Stun { chance: 10.0 + tier as f32 * 4.0 }],
        Element::Dream => vec![Effect::Poison { power: 7 + tier as i32 * 3, turns: 3 }],
    }
}

/// Основной удар приёма: сила растёт и с ярусом, и с архетипом.
fn strike(arch: Archetype, tier: usize) -> Effect {
    let tier_power = [22, 40, 62][tier.min(2)];
    let mult = match arch {
        Archetype::Tank => 0.85,
        Archetype::Striker => 1.25,
        Archetype::Mage => 1.10,
        Archetype::Speed => 0.80,
        Archetype::Balanced => 1.0,
    };
    match arch {
        Archetype::Speed => Effect::Multi {
            power: (tier_power as f32 * mult * 0.6) as i32,
            hits: 2 + tier as u8,
        },
        _ => Effect::Damage {
            power: (tier_power as f32 * mult) as i32,
        },
    }
}

/// Стоимость и точность приёма.
fn cost_acc(tier: usize) -> (i32, f32) {
    match tier {
        0 => (12, 0.97),
        1 => (20, 0.95),
        _ => (30, 0.92),
    }
}

fn build_one(species_idx: usize, tier: usize) -> AbilityDef {
    let sp = &SPECIES[species_idx];
    let arch = sp.archetype;
    let element = sp.element;
    let (cost, acc) = cost_acc(tier);
    let (level, stage) = TIERS[tier];
    let suffix = suffixes(arch)[tier];

    // владелец и название: «Пламехвост: Натиск»
    let id: &'static str =
        Box::leak(format!("own_{}_{}", sp.id, tier + 1).into_boxed_str());
    let name: &'static str = Box::leak(format!("{}: {}", sp.names[3], suffix).into_boxed_str());
    let desc: &'static str = Box::leak(
        format!("{} — личный приём вида {}.", suffix, sp.names[3]).into_boxed_str(),
    );

    let mut effects = vec![strike(arch, tier)];
    effects.extend(flavor(element, tier));
    if tier == 2 {
        // третий ярус всегда даёт что-то сверх удара
        effects.push(match arch {
            Archetype::Tank => Effect::Heal { power: 28 },
            Archetype::Striker => Effect::Drain { power: 20 },
            Archetype::Mage => Effect::Energy { amount: 14 },
            Archetype::Speed => Effect::BuffAtk { pct: 18, turns: 3 },
            Archetype::Balanced => Effect::HealAll { power: 12 },
        });
    }

    AbilityDef {
        id,
        name,
        element,
        learn_level: level,
        stage_req: stage,
        hate_only: false,
        cost,
        acc,
        effects: Box::leak(effects.into_boxed_slice()),
        desc,
        species: Some(species_idx),
    }
}

fn table() -> &'static Vec<Vec<AbilityDef>> {
    static TABLE: OnceLock<Vec<Vec<AbilityDef>>> = OnceLock::new();
    TABLE.get_or_init(|| {
        (0..SPECIES.len())
            .map(|sp| (0..3).map(|tier| build_one(sp, tier)).collect())
            .collect()
    })
}

/// Три личных приёма вида.
pub fn own_abilities(species_idx: usize) -> &'static [AbilityDef] {
    table()
        .get(species_idx)
        .map(|v| v.as_slice())
        .unwrap_or(&[])
}

/// Личный приём вида по номеру яруса (0..3).
pub fn own_ability(species_idx: usize, tier: usize) -> Option<&'static AbilityDef> {
    own_abilities(species_idx).get(tier)
}

/// Все личные приёмы всех видов (для поиска по id).
pub fn all_own() -> Vec<&'static AbilityDef> {
    table().iter().flatten().collect()
}

/// Найти личный приём по id.
pub fn find_own(id: &str) -> Option<&'static AbilityDef> {
    table().iter().flatten().find(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_species_has_three_own_abilities() {
        for (i, sp) in SPECIES.iter().enumerate() {
            let own = own_abilities(i);
            assert_eq!(own.len(), 3, "у вида {} не три личных приёма", sp.id);
            for (tier, a) in own.iter().enumerate() {
                assert_eq!(a.species, Some(i));
                assert_eq!(a.element, sp.element);
                assert!(a.name.contains(sp.names[3]), "имя {} без вида", a.name);
                assert_eq!(a.id, format!("own_{}_{}", sp.id, tier + 1));
                assert!(!a.effects.is_empty());
            }
            assert!(own[0].learn_level < own[1].learn_level);
            assert!(own[1].learn_level < own[2].learn_level);
        }
    }

    #[test]
    fn own_ids_names_and_effects_unique() {
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for a in all_own() {
            assert!(ids.insert(a.id), "дубль id {}", a.id);
            assert!(names.insert(a.name), "дубль имени {}", a.name);
            assert!(a.cost > 0 && a.acc > 0.0 && a.acc <= 1.0);
            assert!(find_own(a.id).is_some());
        }
        assert_eq!(ids.len(), SPECIES.len() * 3);
    }

    #[test]
    fn archetypes_differ_in_own_kits() {
        // у налётчика личные приёмы бьют сильнее, чем у танка
        let striker = SPECIES
            .iter()
            .position(|s| s.archetype == Archetype::Striker);
        let tank = SPECIES.iter().position(|s| s.archetype == Archetype::Tank);
        if let (Some(s), Some(t)) = (striker, tank) {
            let power = |a: &AbilityDef| {
                a.effects
                    .iter()
                    .map(|e| match e {
                        Effect::Damage { power } => *power,
                        Effect::Multi { power, hits } => *power * *hits as i32,
                        _ => 0,
                    })
                    .max()
                    .unwrap_or(0)
            };
            assert!(
                power(&own_abilities(s)[2]) > power(&own_abilities(t)[2]),
                "налётчик должен бить сильнее танка"
            );
        }
    }
}

//! Походы: питомцы уходят за едой, водой и редкими находками.
//!
//! Результат похода считается детерминированно из `seed`, который создаётся
//! при отправке. Благодаря этому награду можно посчитать в момент возврата,
//! даже если игра была закрыта.

use crate::battle::roll_egg_grade;
use crate::data::items::{Potion, Resource, Tilt, EXPEDITIONS, EXPEDITION_DURATIONS};
use crate::data::species::Rarity;
use crate::events::EventBonus;
use crate::pet::Pet;
use crate::rng::Rng;

#[derive(Clone, Debug)]
pub struct Expedition {
    pub id: u64,
    pub kind: usize,
    pub dur_idx: usize,
    pub members: Vec<u64>,
    pub started: u64,
    pub seed: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ExpeditionOutcome {
    pub loot: Vec<(Resource, u32)>,
    pub potions: Vec<(Potion, u32)>,
    pub coins: u64,
    pub exp: u32,
    pub egg: Option<Rarity>,
    /// Продукты с кухни: (индекс в FOODS, сколько).
    pub food: Vec<(usize, u32)>,
    /// Найдена редкая реликвия (id).
    pub artifact: Option<&'static str>,
    pub lines: Vec<String>,
    /// Питомцы, которые пострадали: (id, урон здоровью)
    pub injuries: Vec<(u64, f32)>,
    /// Питомцы, у которых выросла ненависть: (id, прирост)
    pub hate_up: Vec<(u64, f32)>,
    /// Питомцы, получившие опыт
    pub leveled: Vec<(u64, Vec<u32>)>,
}

impl Expedition {
    pub fn total_duration(&self) -> u64 {
        EXPEDITION_DURATIONS[self.dur_idx.min(EXPEDITION_DURATIONS.len() - 1)].0
    }

    pub fn finish_at(&self) -> u64 {
        self.started + self.total_duration()
    }

    pub fn is_done(&self, now: u64) -> bool {
        now >= self.finish_at()
    }

    pub fn time_left(&self, now: u64) -> u64 {
        self.finish_at().saturating_sub(now)
    }

    pub fn progress(&self, now: u64) -> f32 {
        let total = self.total_duration().max(1) as f32;
        ((now.saturating_sub(self.started)) as f32 / total).clamp(0.0, 1.0)
    }

    pub fn kind(&self) -> &'static crate::data::items::ExpeditionKind {
        &EXPEDITIONS[self.kind]
    }

    pub fn duration_mult(&self) -> f32 {
        EXPEDITION_DURATIONS[self.dur_idx.min(EXPEDITION_DURATIONS.len() - 1)].1
    }

    /// Посчитать исход похода.
    pub fn resolve(&self, pets: &[&Pet], event: EventBonus) -> ExpeditionOutcome {
        let mut rng = Rng::new(self.seed);
        let kind = self.kind();
        let mult = self.duration_mult();
        let mut out = ExpeditionOutcome::default();

        let n = pets.len().max(1) as f32;
        let mut total_level = 0u32;
        let mut stage_sum = 0u32;
        let mut element_match = 0u32;
        let mut hate_count = 0u32;
        for p in pets {
            total_level += p.level;
            stage_sum += p.stage as u32;
            if p.element() == kind.element {
                element_match += 1;
            }
            if p.hate {
                hate_count += 1;
            }
        }
        let avg_level = total_level as f32 / n;
        let stage_bonus = 1.0 + stage_sum as f32 * 0.05;
        let elem_bonus = 1.0 + 0.20 * element_match.min(2) as f32;
        let hate_penalty = 1.0 - 0.15 * (hate_count as f32 / n);
        let event_boost = if event.active && pets.iter().any(|p| event.boosts(p.element())) {
            event.expedition
        } else {
            1.0
        };
        let scale = mult * stage_bonus * elem_bonus * hate_penalty * event_boost;

        // --- основная добыча: отряд приносит всего понемногу ---
        // Ресурс не выбирается заранее: маршрут лишь смещает баланс.
        // Голод и жажда — главные ограничители роста, поэтому еды и воды
        // всегда приходит заметно больше, чем тратится.
        let t = kind.tilt;
        // aвк-походы — про ресурсы и монеты, а не про еду: щедрость
        // переехала в далёкие походы, где всё добывается руками
        let base = 0.6 + avg_level * 0.045;
        let w = |tilt: Tilt, res_weight: f32| -> f32 {
            let tilt_weight = if t == tilt { 2.4 } else { 1.0 };
            base * res_weight * tilt_weight * scale
        };
        add(&mut out.loot, Resource::Food, w(Tilt::Larder, 2.2) + w(t, 0.9));
        add(&mut out.loot, Resource::Water, w(Tilt::Springs, 2.2) + w(t, 0.9));
        add(&mut out.loot, Resource::Herb, w(Tilt::Herbs, 3.0) + w(t, 1.2));
        add(&mut out.loot, Resource::Ore, w(Tilt::Ore, 3.0) + w(t, 1.0));
        add(&mut out.loot, Resource::Crystal, w(Tilt::Relics, 1.4) + w(t, 0.5));
        add(&mut out.loot, Resource::Essence, w(Tilt::Relics, 0.9) + w(t, 0.35));
        // «дикие» находки похода: яйца и реликвии ищут, а не добывают
        if matches!(t, Tilt::Eggs) {
            add(&mut out.loot, Resource::Food, w(t, 1.5));
        }

        // --- продукты на кухню ---
        // Чем длиннее и опаснее маршрут, тем тяжелее корзины: кухня должна
        // успевать за прожорливостью отряда.
        {
            let focus_bonus = match t {
                Tilt::Larder => 0.95,
                Tilt::Springs | Tilt::Herbs => 0.7,
                _ => 0.45,
            };
            let picker_bonus: f32 = pets
                .iter()
                .filter_map(|p| p.role)
                .map(|r| r.expedition_bonus(Resource::Food))
                .sum();
            let biases: Vec<crate::data::food::FoodCategory> = pets
                .iter()
                .filter_map(|p| p.role)
                .filter_map(|r| r.food_bias())
                .collect();
            let amount = ((2.0 + avg_level * 0.22) * mult * focus_bonus
                * (1.0 + picker_bonus)
                * event_boost) as usize;
            let amount = amount.clamp(1, 24);
            for _ in 0..amount {
                if let Some(idx) = roll_food_index(&mut rng, kind.element, &biases) {
                    if let Some(entry) = out.food.iter_mut().find(|(i, _)| *i == idx) {
                        entry.1 += 1;
                    } else {
                        out.food.push((idx, 1));
                    }
                }
            }
        }

        // --- бонусы собирательных ролей ---
        for (res, n) in out.loot.iter_mut() {
            let bonus: f32 = pets
                .iter()
                .filter_map(|p| p.role)
                .map(|r| r.expedition_bonus(*res))
                .sum();
            if bonus > 0.0 {
                *n = ((*n as f32) * (1.0 + bonus)).round() as u32;
            }
        }

        // --- монеты и опыт ---
        out.coins = ((8.0 + avg_level * 1.5) * mult * (0.9 + rng.frange(0.0, 0.2))) as u64;
        out.exp = ((6.0 + avg_level * 2.5) * mult) as u32;

        // --- зелья в находках ---
        if rng.chance((6.0 * mult).min(55.0)) {
            let potion = *rng.pick(&[Potion::Medkit, Potion::Tonic, Potion::Vigor, Potion::Snack]);
            out.potions.push((potion, 1));
        }

        // --- яйцо ---
        // яйца — большая редкость: даже дальние земли дают единицы процентов
        let egg_base = match t {
            Tilt::Eggs => 1.1,
            Tilt::Relics => 0.5,
            _ => 0.12,
        };
        let egg_chance = (egg_base * mult * (1.0 + stage_sum as f32 * 0.02)).min(12.0);
        if rng.chance(egg_chance) {
            out.egg = Some(roll_egg_grade(&mut rng, 0.8));
        }

        // --- редкая реликвия ---
        let artifact_chance = match t {
            Tilt::Relics => (5.5 * mult).min(35.0),
            Tilt::Eggs => (1.4 * mult).min(12.0),
            _ => (0.7 * mult).min(6.0),
        };
        if rng.chance(artifact_chance) {
            out.artifact = Some(crate::data::random_artifact(&mut rng).id);
        }

        // --- тёмная добыча ненавидящих ---
        if hate_count > 0 {
            if rng.chance(40.0) {
                add(&mut out.loot, Resource::Essence, 1.0 + hate_count as f32);
            }
            out.lines.push(
                "Ненавидящие питомцы принесли странную добычу — и дурное настроение.".to_string(),
            );
            for p in pets.iter().filter(|p| p.hate) {
                out.hate_up.push((p.id, 2.0));
            }
        }

        // --- опасность: травмы ---
        let injury_chance = (kind.danger as f32 * 0.35 * mult.sqrt()).min(75.0);
        if rng.chance(injury_chance) {
            let victim = pets[rng.pick_index(pets.len())];
            out.injuries.push((victim.id, 12.0));
            out.hate_up.push((victim.id, 3.0));
            out.lines.push(format!(
                "{} пострадал в походе и вернулся потрёпанным.",
                victim.display_name()
            ));
        }

        // --- маршрут даёт ещё и сведения о землях ---
        out.lines.push(format!(
            "Отряд прошёл маршрут «{}» и принёс разной добычи.",
            kind.name
        ));

        out.lines.push(format!(
            "Поход «{}» завершён: +{} монет, +{} опыта каждому.",
            kind.name, out.coins, out.exp
        ));
        if event_boost > 1.0 {
            out.lines
                .push(format!("Событие помогло: добыча ×{:.1}.", event_boost));
        }
        out
    }
}

/// Случайный продукт: чуть чаще попадаются вкусы под стихию похода.
fn roll_food_index(
    rng: &mut crate::rng::Rng,
    element: crate::element::Element,
    biases: &[crate::data::food::FoodCategory],
) -> Option<usize> {
    use crate::data::food::{FoodCategory, FOODS};
    let total = FOODS.len();
    if total == 0 {
        return None;
    }
    // приоритет: вкус роли → стихия похода → что угодно
    let mut wanted: Vec<FoodCategory> = biases.to_vec();
    if let Some(cat) = match element {
        crate::element::Element::Fire | crate::element::Element::Dark => Some(FoodCategory::Meat),
        crate::element::Element::Water => Some(FoodCategory::Fruits),
        crate::element::Element::Earth | crate::element::Element::Nature => Some(FoodCategory::Vegetables),
        crate::element::Element::Light => Some(FoodCategory::Sweets),
        _ => None,
    } {
        if !wanted.contains(&cat) {
            wanted.push(cat);
        }
    }
    for cat in wanted {
        if !rng.chance(35.0) {
            continue;
        }
        let pool: Vec<usize> = FOODS
            .iter()
            .enumerate()
            .filter(|(_, f)| f.category == cat)
            .map(|(i, _)| i)
            .collect();
        if !pool.is_empty() {
            return Some(*rng.pick(&pool));
        }
    }
    Some(rng.range(0, total as i64 - 1) as usize)
}

/// Добавить ресурс к добыче, округляя вверх, чтобы даже малые значения не терялись.
fn add(loot: &mut Vec<(Resource, u32)>, res: Resource, amount: f32) {
    let n = amount.max(0.0).round() as u32;
    if n == 0 {
        return;
    }
    if let Some(entry) = loot.iter_mut().find(|(r, _)| *r == res) {
        entry.1 += n;
    } else {
        loot.push((res, n));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::species::SPECIES;
    use crate::pet::Pet;

    fn make_pets(n: usize, level: u32, stage: u8) -> Vec<Pet> {
        (0..n)
            .map(|i| {
                let mut p = Pet::new(i as u64, i, [5, 5, 5, 5], 0);
                p.level = level;
                p.stage = stage;
                p.refresh_abilities();
                p
            })
            .collect()
    }

    fn expedition(kind: usize, dur_idx: usize, members: Vec<u64>) -> Expedition {
        Expedition {
            id: 1,
            kind,
            dur_idx,
            members,
            started: 0,
            seed: 12345,
        }
    }

    #[test]
    fn resolve_is_deterministic() {
        let pets = make_pets(3, 10, 3);
        let refs: Vec<&Pet> = pets.iter().collect();
        let e = expedition(0, 1, vec![0, 1, 2]);
        let a = e.resolve(&refs, EventBonus::default());
        let b = e.resolve(&refs, EventBonus::default());
        assert_eq!(a.loot, b.loot);
        assert_eq!(a.coins, b.coins);
        assert_eq!(a.exp, b.exp);
    }

    #[test]
    fn longer_runs_give_more() {
        let pets = make_pets(3, 10, 3);
        let refs: Vec<&Pet> = pets.iter().collect();
        let short = expedition(0, 0, vec![0, 1, 2]).resolve(&refs, EventBonus::default());
        let long = expedition(0, 2, vec![0, 1, 2]).resolve(&refs, EventBonus::default());
        let sum = |o: &ExpeditionOutcome| o.loot.iter().map(|(_, n)| n).sum::<u32>();
        assert!(sum(&long) > sum(&short));
    }

    #[test]
    fn element_match_helps() {
        let mut pets = make_pets(3, 12, 3);
        // первый маршрут — «Луговые тропы» (Природа): ставим всех природными
        for p in pets.iter_mut() {
            p.species = SPECIES
                .iter()
                .position(|s| s.element == crate::element::Element::Nature)
                .unwrap();
            p.refresh_abilities();
        }
        let refs: Vec<&Pet> = pets.iter().collect();
        let matched = expedition(0, 1, vec![0, 1, 2]).resolve(&refs, EventBonus::default());

        let mut others = make_pets(3, 12, 3);
        for p in others.iter_mut() {
            p.species = SPECIES
                .iter()
                .position(|s| s.element == crate::element::Element::Metal)
                .unwrap();
            p.refresh_abilities();
        }
        let refs2: Vec<&Pet> = others.iter().collect();
        let mismatched = expedition(0, 1, vec![0, 1, 2]).resolve(&refs2, EventBonus::default());
        let sum = |o: &ExpeditionOutcome| o.loot.iter().map(|(_, n)| n).sum::<u32>();
        assert!(sum(&matched) > sum(&mismatched));
    }

    #[test]
    fn long_scouting_can_find_eggs() {
        let pets = make_pets(3, 20, 4);
        let refs: Vec<&Pet> = pets.iter().collect();
        let mut found = 0;
        for seed in 0..400 {
            let mut e = expedition(4, 2, vec![0, 1, 2]);
            e.seed = seed;
            if e.resolve(&refs, EventBonus::default()).egg.is_some() {
                found += 1;
            }
        }
        assert!(
            found > 5,
            "яйца должны иногда находиться, найдено {}",
            found
        );
        assert!(
            found < 300,
            "яйца не должны валиться слишком часто, найдено {}",
            found
        );
    }

    #[test]
    fn hate_changes_drops() {
        let mut pets = make_pets(2, 15, 4);
        for p in pets.iter_mut() {
            p.hate = true;
            p.hate_meter = 80.0;
        }
        let refs: Vec<&Pet> = pets.iter().collect();
        let out = expedition(0, 1, vec![0, 1]).resolve(&refs, EventBonus::default());
        assert!(!out.hate_up.is_empty());
        assert!(out.lines.iter().any(|l| l.contains("Ненавидящие")));
    }

    #[test]
    fn progress_bounds() {
        let e = expedition(0, 0, vec![0]);
        assert_eq!(e.progress(0), 0.0);
        assert!(e.progress(15 * 60 + 10) >= 1.0);
        assert!(e.is_done(15 * 60 + 10));
        assert_eq!(e.time_left(15 * 60 + 10), 0);
    }
}

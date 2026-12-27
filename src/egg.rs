//! Яйца (гача) и инкубатор.
//!
//! Яйцо — это «слепая» коробка и большая редкость. Заранее известно только его
//! качество; вид питомца и индивидуальные значения открываются при вылуплении.
//! Даже обычное яйцо может дать легендарного питомца — просто шанс крошечный.

use crate::data::food::{category_start, FoodCategory};
use crate::data::species::{self, Rarity};
use crate::element::Element;
use crate::pet::{Pet, Sex};
use crate::rng::Rng;

#[derive(Clone, Debug)]
pub struct Egg {
    pub id: u64,
    /// Градация яйца: обычное / редкое / древнее / звёздное.
    pub rarity: Rarity,
    pub species: usize,
    pub ivs: [u8; 4],
    pub shiny: bool,
    pub laid_at: u64,
    pub ready_at: u64,
    pub sex: Sex,
    pub lineage: f32,
    pub parents: Option<(u64, u64)>,
    pub parent_names: Option<(String, String)>,
    pub fav_category: FoodCategory,
    pub fav_item: u8,
    /// Пустое яйцо из алтаря: при вылуплении не даёт питомца.
    pub barren: bool,
}

impl Egg {
    /// Создать яйцо: вид выбирается из всех видов с учётом их собственной
    /// редкости, качества яйца и текущего события (favored/bias).
    pub fn new(
        id: u64,
        grade: Rarity,
        rng: &mut Rng,
        now: u64,
        favored: &[Element],
        bias: f32,
    ) -> Egg {
        let species_idx = species::roll_species(rng, grade, favored, bias);
        let cap = grade.iv_cap();
        let mut ivs = [0u8; 4];
        for v in ivs.iter_mut() {
            *v = rng.range(0, cap as i64) as u8;
        }
        let shiny = rng.chance(2.0);
        if shiny {
            for v in ivs.iter_mut() {
                *v = (*v + 1).min(10);
            }
        }
        Egg {
            id,
            rarity: grade,
            species: species_idx,
            ivs,
            shiny,
            laid_at: now,
            ready_at: now + grade.hatch_minutes() * 60,
            sex: if rng.chance(50.0) {
                Sex::Female
            } else {
                Sex::Male
            },
            lineage: 0.0,
            parents: None,
            parent_names: None,
            fav_category: FoodCategory::ALL[rng.pick_index(FoodCategory::ALL.len())],
            fav_item: 0,
            barren: false,
        }
        .with_favorite_item(rng)
    }

    fn with_favorite_item(mut self, rng: &mut Rng) -> Egg {
        let start = category_start(self.fav_category);
        self.fav_item = (start + rng.pick_index(10)) as u8;
        self
    }

    /// Яйцо без учёта событий.
    pub fn wild(id: u64, grade: Rarity, rng: &mut Rng, now: u64) -> Egg {
        Egg::new(id, grade, rng, now, &[], 1.0)
    }

    pub fn is_ready(&self, now: u64) -> bool {
        now >= self.ready_at
    }

    pub fn time_left(&self, now: u64) -> u64 {
        self.ready_at.saturating_sub(now)
    }

    /// Прогресс высиживания 0..1.
    pub fn progress(&self, now: u64) -> f32 {
        let total = (self.ready_at.saturating_sub(self.laid_at)).max(1) as f32;
        let done = (now.saturating_sub(self.laid_at)) as f32;
        (done / total).clamp(0.0, 1.0)
    }

    pub fn title(&self) -> &'static str {
        self.rarity.egg_name()
    }

    /// Вылупление: создаёт питомца.
    pub fn hatch(&self, pet_id: u64) -> Pet {
        let mut pet = Pet::new(pet_id, self.species, self.ivs, self.laid_at);
        pet.shiny = self.shiny;
        pet.sex = self.sex;
        pet.lineage = self.lineage;
        pet.parents = self.parents;
        pet.parent_names = self.parent_names.clone();
        pet.fav_category = self.fav_category;
        pet.fav_item = self.fav_item;
        pet
    }

    /// Ускорить высиживание на `secs` секунд.
    pub fn speed_up(&mut self, secs: u64) {
        self.ready_at = self.ready_at.saturating_sub(secs).max(self.laid_at);
    }
}

/// Счётчики гачи с гарантией: каждые 5 круток — яйцо не хуже редкого,
/// каждые 25 — не хуже древнего. Гача дорогая, но предсказуемая.
#[derive(Clone, Debug, Default)]
pub struct Gacha {
    pub pulls: u32,
    pub since_rare: u32,
    pub since_epic: u32,
}

impl Gacha {
    pub fn roll_grade(&mut self, rng: &mut Rng) -> Rarity {
        let weights = [42u32, 40, 15, 3];
        let mut idx = rng.weighted_index(&weights);
        if self.since_epic >= 24 {
            idx = idx.max(2);
        } else if self.since_rare >= 4 {
            idx = idx.max(1);
        }
        let grade = Rarity::ALL[idx];
        self.pulls += 1;
        match grade {
            Rarity::Common => {
                self.since_rare += 1;
                self.since_epic += 1;
            }
            Rarity::Rare => {
                self.since_rare = 0;
                self.since_epic += 1;
            }
            Rarity::Epic | Rarity::Legendary => {
                self.since_rare = 0;
                self.since_epic = 0;
            }
        }
        grade
    }

    /// Сколько круток осталось до гарантии редкого яйца.
    pub fn until_rare(&self) -> u32 {
        5u32.saturating_sub(self.since_rare)
    }

    /// Сколько круток осталось до гарантии древнего яйца.
    pub fn until_epic(&self) -> u32 {
        25u32.saturating_sub(self.since_epic)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egg_rolls_a_real_species_of_any_rarity() {
        let mut rng = Rng::new(5);
        let mut rarities = std::collections::HashSet::new();
        for i in 0..300 {
            let egg = Egg::wild(i, Rarity::Common, &mut rng, 1000);
            assert!(egg.species < crate::data::SPECIES.len());
            rarities.insert(crate::data::SPECIES[egg.species].rarity);
            assert!(egg.ready_at > 1000);
        }
        assert!(
            rarities.len() >= 2,
            "из обычных яиц должны выпадать разные редкости видов"
        );
    }

    #[test]
    fn hatching_creates_pet_of_species() {
        let mut rng = Rng::new(6);
        let egg = Egg::wild(7, Rarity::Epic, &mut rng, 0);
        let pet = egg.hatch(42);
        assert_eq!(pet.id, 42);
        assert_eq!(pet.species, egg.species);
        assert_eq!(pet.stage, 2);
        assert_eq!(pet.level, 1);
        assert_eq!(pet.ivs, egg.ivs);
        assert_eq!(pet.shiny, egg.shiny);
    }

    #[test]
    fn progress_and_speed_up() {
        let mut rng = Rng::new(7);
        let mut egg = Egg::wild(1, Rarity::Common, &mut rng, 0);
        assert!(egg.progress(0) <= 0.01);
        assert!(!egg.is_ready(60));
        egg.speed_up(10 * 3600);
        assert!(egg.is_ready(0));
        assert!(egg.progress(100) >= 1.0);
    }

    #[test]
    fn event_bias_makes_element_more_likely() {
        let mut rng = Rng::new(88);
        let mut bias_hits = 0;
        let mut plain_hits = 0;
        for _ in 0..1500 {
            let biased = Egg::new(1, Rarity::Rare, &mut rng, 0, &[Element::Ice], 4.0);
            if crate::data::SPECIES[biased.species].element == Element::Ice {
                bias_hits += 1;
            }
            let plain = Egg::wild(1, Rarity::Rare, &mut rng, 0);
            if crate::data::SPECIES[plain.species].element == Element::Ice {
                plain_hits += 1;
            }
        }
        assert!(
            bias_hits > plain_hits * 2,
            "событие должно смещать выбор вида: {} против {}",
            bias_hits,
            plain_hits
        );
    }

    #[test]
    fn pity_guarantees_rare_egg() {
        let mut rng = Rng::new(8);
        let mut gacha = Gacha::default();
        let mut got_rare = false;
        for _ in 0..5 {
            if gacha.roll_grade(&mut rng) >= Rarity::Rare {
                got_rare = true;
            }
        }
        assert!(
            got_rare,
            "5 круток без редкого яйца — гарантия должна сработать"
        );
    }

    #[test]
    fn pity_guarantees_epic_egg() {
        let mut rng = Rng::new(9);
        let mut gacha = Gacha::default();
        let mut got_epic = false;
        for _ in 0..25 {
            if gacha.roll_grade(&mut rng) >= Rarity::Epic {
                got_epic = true;
            }
        }
        assert!(
            got_epic,
            "25 круток без древнего яйца — гарантия должна сработать"
        );
    }

    #[test]
    fn grades_have_increasing_hatch_time() {
        let mut prev = 0;
        for r in Rarity::ALL {
            assert!(r.hatch_minutes() > prev);
            prev = r.hatch_minutes();
        }
    }
}

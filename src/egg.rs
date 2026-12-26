//! Яйца (гача) и инкубатор.
//!
//! Яйцо — это «слепая» коробка: при покупке/находке сразу известно только его
//! качество, а вид питомца и индивидуальные значения открываются при вылуплении.

use crate::data::species::{self, Rarity};
use crate::pet::Pet;
use crate::rng::Rng;

#[derive(Clone, Debug)]
pub struct Egg {
    pub id: u64,
    pub rarity: Rarity,
    pub species: usize,
    pub ivs: [u8; 4],
    pub shiny: bool,
    pub laid_at: u64,
    pub ready_at: u64,
}

impl Egg {
    pub fn new(id: u64, rarity: Rarity, rng: &mut Rng, now: u64) -> Egg {
        let pool = species::of_rarity(rarity);
        let species_idx = if pool.is_empty() {
            rng.pick_index(species::SPECIES.len())
        } else {
            let pick = rng.pick(&pool);
            species::species_index(pick.id).unwrap_or(0)
        };
        let cap = rarity.iv_cap();
        let mut ivs = [0u8; 4];
        for v in ivs.iter_mut() {
            *v = rng.range(0, cap as i64) as u8;
        }
        let shiny = rng.chance(2.5);
        if shiny {
            for v in ivs.iter_mut() {
                *v = (*v + 1).min(10);
            }
        }
        Egg {
            id,
            rarity,
            species: species_idx,
            ivs,
            shiny,
            laid_at: now,
            ready_at: now + rarity.hatch_minutes() * 60,
        }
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
        pet
    }

    /// Ускорить высиживание на `secs` секунд.
    pub fn speed_up(&mut self, secs: u64) {
        self.ready_at = self.ready_at.saturating_sub(secs).max(self.laid_at);
    }
}

/// Счётчики гачи с гарантией: 10 круток без редкого — редкое гарантировано,
/// 40 без эпика — эпическое.
#[derive(Clone, Debug, Default)]
pub struct Gacha {
    pub pulls: u32,
    pub since_rare: u32,
    pub since_epic: u32,
}

impl Gacha {
    pub fn roll(&mut self, rng: &mut Rng) -> Rarity {
        let weights = [
            Rarity::Common.egg_weight(),
            Rarity::Rare.egg_weight(),
            Rarity::Epic.egg_weight(),
            Rarity::Legendary.egg_weight(),
        ];
        let mut idx = rng.weighted_index(&weights);
        if self.since_epic >= 39 {
            idx = idx.max(2);
        } else if self.since_rare >= 9 {
            idx = idx.max(1);
        }
        let rarity = Rarity::ALL[idx];
        self.pulls += 1;
        match rarity {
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
        rarity
    }

    /// Сколько круток осталось до гарантии редкого.
    pub fn until_rare(&self) -> u32 {
        10u32.saturating_sub(self.since_rare)
    }

    /// Сколько круток осталось до гарантии эпического.
    pub fn until_epic(&self) -> u32 {
        40u32.saturating_sub(self.since_epic)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egg_reveals_matching_rarity() {
        let mut rng = Rng::new(5);
        for rarity in Rarity::ALL {
            let egg = Egg::new(1, rarity, &mut rng, 1000);
            assert_eq!(egg.rarity, rarity);
            assert_eq!(
                species::SPECIES[egg.species].rarity,
                rarity,
                "вид не той редкости"
            );
            for iv in egg.ivs {
                assert!(iv <= 10);
            }
            assert!(egg.ready_at >= 1000 + rarity.hatch_minutes() * 60);
        }
    }

    #[test]
    fn hatching_creates_pet_of_species() {
        let mut rng = Rng::new(6);
        let egg = Egg::new(7, Rarity::Epic, &mut rng, 0);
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
        let mut egg = Egg::new(1, Rarity::Common, &mut rng, 0);
        assert!(egg.progress(0) <= 0.01);
        assert!(!egg.is_ready(60));
        egg.speed_up(3600);
        assert!(egg.is_ready(0));
        assert!(egg.progress(100) >= 1.0);
    }

    #[test]
    fn pity_guarantees_rare() {
        let mut rng = Rng::new(8);
        let mut gacha = Gacha::default();
        let mut got_rare = false;
        for _ in 0..10 {
            let r = gacha.roll(&mut rng);
            if r >= Rarity::Rare {
                got_rare = true;
            }
        }
        assert!(
            got_rare,
            "10 круток без редкого — гарантия должна сработать"
        );
    }

    #[test]
    fn pity_guarantees_epic() {
        let mut rng = Rng::new(9);
        let mut gacha = Gacha::default();
        let mut got_epic = false;
        for _ in 0..40 {
            let r = gacha.roll(&mut rng);
            if r >= Rarity::Epic {
                got_epic = true;
            }
        }
        assert!(got_epic, "40 круток без эпика — гарантия должна сработать");
    }
}

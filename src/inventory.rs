//! Кошелёк, ресурсы, зелья и игрушки.

use crate::data::food::{DISHES, FOODS};
use crate::data::items::{Potion, Resource};
use crate::data::TOYS;

#[derive(Clone, Debug)]
pub struct Inventory {
    pub coins: u64,
    res: [u32; Resource::COUNT],
    potions: [u32; Potion::ALL.len()],
    /// Уникальные игрушки: одна и та же игрушка не покупается дважды.
    pub toys: Vec<String>,
    /// Уникальные реликвии (находки из походов и боссов).
    pub artifacts: Vec<String>,
    foods: [u32; FOODS.len()],
    dishes: [u32; DISHES.len()],
}

impl Default for Inventory {
    fn default() -> Self {
        Inventory {
            coins: 0,
            res: [0; Resource::COUNT],
            potions: [0; Potion::ALL.len()],
            toys: Vec::new(),
            artifacts: Vec::new(),
            foods: [0; FOODS.len()],
            dishes: [0; DISHES.len()],
        }
    }
}

impl Inventory {
    pub fn starting() -> Inventory {
        let mut inv = Inventory {
            coins: 200,
            ..Inventory::default()
        };
        inv.res[Resource::Water.idx()] = 8;
        inv.res[Resource::Herb.idx()] = 2;
        inv.res[Resource::Ore.idx()] = 1;
        inv
    }

    pub fn count(&self, res: Resource) -> u32 {
        self.res[res.idx()]
    }

    pub fn add(&mut self, res: Resource, amount: u32) {
        self.res[res.idx()] = self.res[res.idx()].saturating_add(amount);
    }

    pub fn take(&mut self, res: Resource, amount: u32) -> bool {
        if self.count(res) < amount {
            return false;
        }
        self.res[res.idx()] -= amount;
        true
    }

    pub fn total_resources(&self) -> u32 {
        self.res.iter().sum()
    }

    pub fn spend_coins(&mut self, amount: u64) -> bool {
        if self.coins < amount {
            return false;
        }
        self.coins -= amount;
        true
    }

    pub fn add_coins(&mut self, amount: u64) {
        self.coins = self.coins.saturating_add(amount);
    }

    pub fn potion_count(&self, potion: Potion) -> u32 {
        self.potions[potion.idx()]
    }

    pub fn add_potion(&mut self, potion: Potion, amount: u32) {
        self.potions[potion.idx()] = self.potions[potion.idx()].saturating_add(amount);
    }

    pub fn use_potion(&mut self, potion: Potion) -> bool {
        if self.potion_count(potion) == 0 {
            return false;
        }
        self.potions[potion.idx()] -= 1;
        true
    }

    pub fn food_count(&self, idx: usize) -> u32 {
        self.foods.get(idx).copied().unwrap_or(0)
    }

    pub fn add_food(&mut self, idx: usize, amount: u32) {
        if let Some(slot) = self.foods.get_mut(idx) {
            *slot = slot.saturating_add(amount);
        }
    }

    pub fn take_food(&mut self, idx: usize, amount: u32) -> bool {
        match self.foods.get_mut(idx) {
            Some(slot) if *slot >= amount => {
                *slot -= amount;
                true
            }
            _ => false,
        }
    }

    pub fn total_food(&self) -> u32 {
        self.foods.iter().sum()
    }

    /// Съесть любые продукты (для тренировок и готовки).
    pub fn take_any_food(
        &mut self,
        amount: u32,
        category: Option<crate::data::FoodCategory>,
    ) -> u32 {
        let mut left = amount;
        for (i, f) in FOODS.iter().enumerate() {
            if left == 0 {
                break;
            }
            if let Some(c) = category {
                if f.category != c {
                    continue;
                }
            }
            let take = self.foods[i].min(left);
            self.foods[i] -= take;
            left -= take;
        }
        amount - left
    }

    pub fn dish_count(&self, idx: usize) -> u32 {
        self.dishes.get(idx).copied().unwrap_or(0)
    }

    pub fn add_dish(&mut self, idx: usize, amount: u32) {
        if let Some(slot) = self.dishes.get_mut(idx) {
            *slot = slot.saturating_add(amount);
        }
    }

    pub fn take_dish(&mut self, idx: usize) -> bool {
        match self.dishes.get_mut(idx) {
            Some(slot) if *slot > 0 => {
                *slot -= 1;
                true
            }
            _ => false,
        }
    }

    pub fn total_dishes(&self) -> u32 {
        self.dishes.iter().sum()
    }

    pub fn has_toy(&self, id: &str) -> bool {
        self.toys.iter().any(|t| t == id)
    }

    /// Возвращает false, если такая игрушка уже есть.
    pub fn add_toy(&mut self, id: &str) -> bool {
        if self.has_toy(id) {
            return false;
        }
        if TOYS.iter().any(|t| t.id == id) {
            self.toys.push(id.to_string());
            true
        } else {
            false
        }
    }

    pub fn has_artifact(&self, id: &str) -> bool {
        self.artifacts.iter().any(|a| a == id)
    }

    /// Возвращает false, если такая реликвия уже есть.
    pub fn add_artifact(&mut self, id: &str) -> bool {
        if self.has_artifact(id) {
            return false;
        }
        if crate::data::artifact(id).is_some() {
            self.artifacts.push(id.to_string());
            true
        } else {
            false
        }
    }

    /// Суммарный пассивный бонус настроения от всех игрушек.
    pub fn toy_bonus(&self) -> f32 {
        self.toys
            .iter()
            .filter_map(|id| TOYS.iter().find(|t| t.id == id))
            .map(|t| t.passive)
            .sum::<f32>()
            .min(0.5)
    }

    /// Приблизительная стоимость всего добра — для рейтинга игрока.
    pub fn net_worth(&self) -> u64 {
        let mut worth = self.coins;
        for r in Resource::ALL {
            worth += self.count(r) as u64 * r.sell_price();
        }
        for p in Potion::ALL {
            worth += self.potion_count(p) as u64 * p.price();
        }
        for id in &self.toys {
            if let Some(t) = TOYS.iter().find(|t| t.id == id) {
                worth += t.price;
            }
        }
        for id in &self.artifacts {
            if let Some(a) = crate::data::artifact(id) {
                worth += a.price / 2;
            }
        }
        worth += self.total_food() as u64 * 5;
        worth += self.total_dishes() as u64 * 25;
        worth
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_inventory_is_playable() {
        let inv = Inventory::starting();
        assert!(inv.coins > 0);
        assert!(inv.count(Resource::Water) > 0);
    }

    #[test]
    fn resources_cannot_go_negative() {
        let mut inv = Inventory::default();
        assert!(!inv.take(Resource::Food, 1));
        inv.add(Resource::Food, 2);
        assert!(inv.take(Resource::Food, 2));
        assert!(!inv.take(Resource::Food, 1));
        assert_eq!(inv.count(Resource::Food), 0);
    }

    #[test]
    fn toys_are_unique_and_boost_joy() {
        let mut inv = Inventory::default();
        assert!(inv.add_toy("ball"));
        assert!(!inv.add_toy("ball"));
        assert!(!inv.add_toy("nonexistent"));
        let before = inv.toy_bonus();
        inv.add_toy("music");
        assert!(inv.toy_bonus() > before);
    }

    #[test]
    fn potions_are_consumed() {
        let mut inv = Inventory::default();
        assert!(!inv.use_potion(Potion::Medkit));
        inv.add_potion(Potion::Medkit, 2);
        assert!(inv.use_potion(Potion::Medkit));
        assert_eq!(inv.potion_count(Potion::Medkit), 1);
    }
}

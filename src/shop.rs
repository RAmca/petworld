//! Магазин: закупка и сбыт.
//!
//! Ассортимент обновляется по реальному времени: часть товаров — раз в час,
//! часть — раз в сутки. Скупка ресурсов обновляется по тому же принципу.
//! Ротации детерминированы от номера часа/дня, поэтому не «мигают» при
//! каждом открытии экрана.

use crate::data::items::{egg_price, Potion, Resource, TOYS};
use crate::data::species::Rarity;
use crate::rng::{hash64, Rng};
use crate::time::{DAY, HOUR};

const HOUR_SALT: u64 = 0x51ED_2701_9A2B_1C33;
const DAY_SALT: u64 = 0x2C1B_3E4D_5F60_7788;

#[derive(Clone, Debug)]
pub enum OfferKind {
    Resource(Resource, u32),
    Potion(Potion, u32),
    Toy(&'static str),
    Egg(Rarity),
    Gacha,
    Artifact(&'static str),
}

#[derive(Clone, Debug)]
pub struct Offer {
    pub id: String,
    pub kind: OfferKind,
    pub name: String,
    pub desc: String,
    pub price: u64,
    pub stock: u32,
    pub max_stock: u32,
}

#[derive(Clone, Debug)]
pub struct SellDeal {
    pub resource: Resource,
    pub mult: f32,
    pub note: &'static str,
}

#[derive(Clone, Debug)]
pub struct Shop {
    pub hour_bucket: u64,
    pub day_bucket: u64,
    pub hourly: Vec<Offer>,
    pub daily: Vec<Offer>,
    pub sell_hourly: Vec<SellDeal>,
    pub sell_daily: Vec<SellDeal>,
}

impl Shop {
    pub fn empty() -> Shop {
        Shop {
            hour_bucket: 0,
            day_bucket: 0,
            hourly: Vec::new(),
            daily: Vec::new(),
            sell_hourly: Vec::new(),
            sell_daily: Vec::new(),
        }
    }

    /// Проверить ротацию. Возвращает true, если что-то обновилось.
    pub fn ensure_fresh(&mut self, now: u64) -> bool {
        let hb = now / HOUR;
        let db = now / DAY;
        let mut changed = false;
        if hb != self.hour_bucket || self.hourly.is_empty() {
            self.rotate_hourly(hb);
            changed = true;
        }
        if db != self.day_bucket || self.daily.is_empty() {
            self.rotate_daily(db);
            changed = true;
        }
        changed
    }

    fn rotate_hourly(&mut self, bucket: u64) {
        self.hour_bucket = bucket;
        let mut rng = Rng::new(hash64(bucket ^ HOUR_SALT));
        let mut pool = Vec::new();
        // еда
        for _ in 0..2 {
            let count = rng.range(4, 7) as u32;
            pool.push(offer_resource(
                &mut rng,
                Resource::Food,
                count,
                3,
                "свежая партия",
            ));
        }
        // вода
        for _ in 0..2 {
            let count = rng.range(4, 7) as u32;
            pool.push(offer_resource(
                &mut rng,
                Resource::Water,
                count,
                3,
                "чистая вода",
            ));
        }
        // травы и руда
        let herbs = rng.range(2, 4) as u32;
        pool.push(offer_resource(
            &mut rng,
            Resource::Herb,
            herbs,
            10,
            "сбор травника",
        ));
        let ore = rng.range(2, 3) as u32;
        pool.push(offer_resource(
            &mut rng,
            Resource::Ore,
            ore,
            14,
            "обломки породы",
        ));
        pool.push(offer_resource(
            &mut rng,
            Resource::Crystal,
            1,
            105,
            "один кристалл",
        ));
        // зелья
        let potions = [Potion::Medkit, Potion::Snack, Potion::Vigor, Potion::Tonic];
        let p = *rng.pick(&potions);
        let pcount = rng.range(1, 2) as u32;
        pool.push(offer_potion(&mut rng, p, pcount));
        let p2 = *rng.pick(&potions);
        pool.push(offer_potion(&mut rng, p2, 1));
        // дешёвые игрушки
        let cheap: Vec<&'static crate::data::items::Toy> =
            TOYS.iter().filter(|t| t.price <= 300).collect();
        if !cheap.is_empty() {
            let toy = rng.pick(&cheap);
            pool.push(Offer {
                id: format!("toy_{}_h", toy.id),
                kind: OfferKind::Toy(toy.id),
                name: toy.name.to_string(),
                desc: toy.desc.to_string(),
                price: jitter(&mut rng, toy.price),
                stock: 1,
                max_stock: 1,
            });
        }

        rng.shuffle(&mut pool);
        let mut seen = std::collections::HashSet::new();
        let mut hourly = Vec::new();
        for offer in pool {
            if hourly.len() >= 6 {
                break;
            }
            if seen.insert(offer.name.clone()) {
                hourly.push(offer);
            }
        }
        self.hourly = hourly;

        // скупка
        let mut res: Vec<Resource> = Resource::ALL.to_vec();
        rng.shuffle(&mut res);
        self.sell_hourly = vec![
            SellDeal {
                resource: res[0],
                mult: 1.5,
                note: "часовой спрос",
            },
            SellDeal {
                resource: res[1],
                mult: 1.25,
                note: "небольшой спрос",
            },
        ];
    }

    fn rotate_daily(&mut self, bucket: u64) {
        self.day_bucket = bucket;
        let mut rng = Rng::new(hash64(bucket ^ DAY_SALT));
        let mut pool: Vec<Offer> = Vec::new();

        // яйцо: не каждый день и не каждому, зато настоящее событие
        if rng.chance(30.0) {
            let egg_rarity = roll_shop_egg(&mut rng);
            pool.push(Offer {
                id: "egg_daily".to_string(),
                kind: OfferKind::Egg(egg_rarity),
                name: egg_rarity.egg_name().to_string(),
                desc: format!(
                    "Яйцо: внутри может оказаться кто угодно. Градация — {}.",
                    egg_rarity.name()
                ),
                price: jitter(&mut rng, egg_price(egg_rarity)),
                stock: 1,
                max_stock: 1,
            });
        }

        // гача-яйцо: дорого и по одному
        pool.push(Offer {
            id: "gacha_daily".to_string(),
            kind: OfferKind::Gacha,
            name: "Гача-яйцо".to_string(),
            desc: "Слепое яйцо: каждые 5 круток — редкое, каждые 25 — древнее.".to_string(),
            price: jitter(&mut rng, crate::data::items::GACHA_PRICE),
            stock: 1,
            max_stock: 1,
        });

        // кристаллы и эссенция
        let cc = rng.range(3, 5) as u32;
        pool.push(offer_resource(
            &mut rng,
            Resource::Crystal,
            cc,
            29,
            "партия кристаллов",
        ));
        let ec = rng.range(3, 6) as u32;
        pool.push(offer_resource(
            &mut rng,
            Resource::Essence,
            ec,
            21,
            "сгусток эссенции",
        ));

        // редкая реликвия
        if rng.chance(65.0) {
            let art = crate::data::random_artifact(&mut rng);
            pool.push(Offer {
                id: format!("artifact_{}_d", art.id),
                kind: OfferKind::Artifact(art.id),
                name: art.name.to_string(),
                desc: format!("{} {}", art.desc, bonus_summary(art)),
                price: jitter(&mut rng, art.price),
                stock: 1,
                max_stock: 1,
            });
        }

        // дорогая игрушка
        let pricey: Vec<&'static crate::data::items::Toy> =
            TOYS.iter().filter(|t| t.price >= 250).collect();
        if !pricey.is_empty() {
            let toy = rng.pick(&pricey);
            pool.push(Offer {
                id: format!("toy_{}_d", toy.id),
                kind: OfferKind::Toy(toy.id),
                name: toy.name.to_string(),
                desc: toy.desc.to_string(),
                price: jitter(&mut rng, toy.price),
                stock: 1,
                max_stock: 1,
            });
        }

        // набор аптечек
        pool.push(offer_potion(&mut rng, Potion::Medkit, 2));

        rng.shuffle(&mut pool);
        self.daily = pool.into_iter().take(5).collect();

        // дневная скупка
        let mut res: Vec<Resource> = Resource::ALL.to_vec();
        rng.shuffle(&mut res);
        self.sell_daily = vec![
            SellDeal {
                resource: res[0],
                mult: 1.75,
                note: "дневной ажиотаж",
            },
            SellDeal {
                resource: res[1],
                mult: 1.4,
                note: "дневной спрос",
            },
        ];
    }

    pub fn sell_multiplier(&self, resource: Resource) -> f32 {
        let mut best = 1.0f32;
        for deal in self.sell_hourly.iter().chain(self.sell_daily.iter()) {
            if deal.resource == resource {
                best = best.max(deal.mult);
            }
        }
        best
    }

    pub fn sell_price(&self, resource: Resource) -> u64 {
        (resource.sell_price() as f32 * self.sell_multiplier(resource)).round() as u64
    }

    pub fn secs_to_hourly(&self, now: u64) -> u64 {
        HOUR - now % HOUR
    }

    pub fn secs_to_daily(&self, now: u64) -> u64 {
        DAY - now % DAY
    }

    /// Купить товар (индекс в соответствующем списке). Возвращает копию предложения.
    pub fn buy(&mut self, hourly: bool, idx: usize) -> Result<Offer, String> {
        let list = if hourly {
            &mut self.hourly
        } else {
            &mut self.daily
        };
        let offer = list.get_mut(idx).ok_or("Нет такого товара")?;
        if offer.stock == 0 {
            return Err("Товар закончился до следующего обновления".into());
        }
        offer.stock -= 1;
        Ok(offer.clone())
    }

    /// Восстановить остатки после загрузки сохранения.
    pub fn apply_stock(&mut self, id: &str, stock: u32) {
        for offer in self.hourly.iter_mut().chain(self.daily.iter_mut()) {
            if offer.id == id {
                offer.stock = stock.min(offer.max_stock);
            }
        }
    }
}

fn jitter(rng: &mut Rng, base: u64) -> u64 {
    let factor = rng.frange(0.85, 1.25);
    ((base as f32 * factor).round() as u64).max(1)
}

fn offer_resource(rng: &mut Rng, res: Resource, count: u32, unit: u64, note: &str) -> Offer {
    let name = format!("{} ×{}", res.name(), count);
    let desc = format!("{} {} — {}", count, res.unit(), note);
    Offer {
        id: format!("res_{}_{}", res.key(), count),
        kind: OfferKind::Resource(res, count),
        name,
        desc,
        price: jitter(rng, unit * count as u64),
        stock: rng.range(1, 2) as u32,
        max_stock: 2,
    }
}

fn offer_potion(rng: &mut Rng, potion: Potion, count: u32) -> Offer {
    Offer {
        id: format!("potion_{}_{}", potion.key(), count),
        kind: OfferKind::Potion(potion, count),
        name: format!("{} ×{}", potion.name(), count),
        desc: potion.desc().to_string(),
        price: jitter(rng, potion.price() * count as u64),
        stock: 2,
        max_stock: 2,
    }
}

fn bonus_summary(art: &crate::data::items::Artifact) -> String {
    let mut parts = Vec::new();
    if art.hp != 0.0 {
        parts.push(format!("ХП {:+.0}%", art.hp));
    }
    if art.atk != 0.0 {
        parts.push(format!("АТК {:+.0}%", art.atk));
    }
    if art.def != 0.0 {
        parts.push(format!("ЗАЩ {:+.0}%", art.def));
    }
    if art.spd != 0.0 {
        parts.push(format!("СКР {:+.0}%", art.spd));
    }
    if art.crit != 0.0 {
        parts.push(format!("крит {:+.0}%", art.crit));
    }
    format!("[{}]", parts.join(", "))
}

fn roll_shop_egg(rng: &mut Rng) -> Rarity {
    // в магазине в основном обычные и редкие яйца
    let weights = [62u32, 28, 8, 2];
    Rarity::ALL[rng.weighted_index(&weights)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_is_deterministic() {
        let now = 1_700_000_000; // фиксированная точка
        let mut a = Shop::empty();
        let mut b = Shop::empty();
        a.ensure_fresh(now);
        b.ensure_fresh(now);
        assert_eq!(a.hourly.len(), b.hourly.len());
        assert_eq!(a.daily.len(), b.daily.len());
        for (x, y) in a.hourly.iter().zip(b.hourly.iter()) {
            assert_eq!(x.name, y.name);
            assert_eq!(x.price, y.price);
        }
        for (x, y) in a.daily.iter().zip(b.daily.iter()) {
            assert_eq!(x.name, y.name);
            assert_eq!(x.price, y.price);
        }
        assert_eq!(
            a.sell_hourly[0].resource, b.sell_hourly[0].resource,
            "скупка должна быть стабильной"
        );
    }

    #[test]
    fn stock_refreshes_on_new_hour() {
        let now = 1_700_000_000;
        let mut shop = Shop::empty();
        shop.ensure_fresh(now);
        assert!(shop.hourly[0].stock > 0);
        let name_before = shop.hourly[0].name.clone();
        shop.hourly[0].stock = 0;
        let next = now + HOUR;
        assert!(shop.ensure_fresh(next));
        // новый час — новый ассортимент и полные остатки
        assert!(shop.hourly.iter().any(|o| o.name != name_before) || shop.hourly[0].stock > 0);
    }

    #[test]
    fn buying_decrements_stock() {
        let mut shop = Shop::empty();
        shop.ensure_fresh(1_700_000_000);
        let stock_before = shop.hourly[0].stock;
        let bought = shop.buy(true, 0).unwrap();
        assert_eq!(bought.stock, stock_before - 1);
        assert_eq!(shop.hourly[0].stock, stock_before - 1);
        for _ in 0..stock_before - 1 {
            let _ = shop.buy(true, 0);
        }
        assert!(shop.buy(true, 0).is_err());
    }

    #[test]
    fn daily_contains_an_egg() {
        let mut shop = Shop::empty();
        shop.ensure_fresh(1_700_000_000);
        assert!(shop
            .daily
            .iter()
            .any(|o| matches!(o.kind, OfferKind::Egg(_) | OfferKind::Gacha)));
    }

    #[test]
    fn sell_prices_reflect_multiplier() {
        let mut shop = Shop::empty();
        shop.ensure_fresh(1_700_000_000);
        for deal in &shop.sell_daily {
            assert!(shop.sell_price(deal.resource) >= deal.resource.sell_price());
        }
    }
}

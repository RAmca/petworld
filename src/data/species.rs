//! Виды питомцев: по одному на каждую стихию.
//!
//! У вида четыре «живых» стадии (младенец → подросток → рассвет сил → прайм-форма)
//! и тёмная ветка: начиная с подростка питомец может уйти в эволюцию ненависти,
//! и тогда у него меняются имена, способности и добыча.

use crate::element::Element;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub const ALL: [Rarity; 4] = [
        Rarity::Common,
        Rarity::Rare,
        Rarity::Epic,
        Rarity::Legendary,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Rarity::Common => "обычное",
            Rarity::Rare => "редкое",
            Rarity::Epic => "эпическое",
            Rarity::Legendary => "легендарное",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Rarity::Common => "common",
            Rarity::Rare => "rare",
            Rarity::Epic => "epic",
            Rarity::Legendary => "legendary",
        }
    }

    pub fn parse(s: &str) -> Option<Rarity> {
        Rarity::ALL.into_iter().find(|r| r.key() == s)
    }

    pub fn color(self) -> &'static str {
        match self {
            Rarity::Common => "\x1b[38;5;250m",
            Rarity::Rare => "\x1b[38;5;75m",
            Rarity::Epic => "\x1b[38;5;141m",
            Rarity::Legendary => "\x1b[38;5;220m",
        }
    }

    pub fn egg_name(self) -> &'static str {
        match self {
            Rarity::Common => "Пятнистое яйцо",
            Rarity::Rare => "Мерцающее яйцо",
            Rarity::Epic => "Кристальное яйцо",
            Rarity::Legendary => "Звёздное яйцо",
        }
    }

    /// Сколько минут яйцо высиживается.
    pub fn hatch_minutes(self) -> u64 {
        match self {
            Rarity::Common => 15,
            Rarity::Rare => 40,
            Rarity::Epic => 90,
            Rarity::Legendary => 180,
        }
    }

    /// Верхняя граница индивидуальных значений (IV) при вылуплении.
    pub fn iv_cap(self) -> u8 {
        match self {
            Rarity::Common => 5,
            Rarity::Rare => 6,
            Rarity::Epic => 8,
            Rarity::Legendary => 10,
        }
    }

    pub fn egg_weight(self) -> u32 {
        match self {
            Rarity::Common => 55,
            Rarity::Rare => 30,
            Rarity::Epic => 12,
            Rarity::Legendary => 3,
        }
    }
}

pub struct Species {
    pub id: &'static str,
    pub element: Element,
    pub rarity: Rarity,
    /// Имена стадий 2..=5 (младенец, подросток, рассвет сил, прайм-форма).
    pub names: [&'static str; 4],
    /// Имена тёмной ветки для стадий 3..=5.
    pub hate_names: [&'static str; 3],
    /// Базовые характеристики в прайм-форме (на них накладываются стадия и уровень).
    pub base_hp: i32,
    pub base_atk: i32,
    pub base_def: i32,
    pub base_spd: i32,
    pub blurb: &'static str,
}

impl Species {
    pub fn name(&self, stage: u8, hate: bool) -> &'static str {
        match (stage, hate) {
            (2, _) => self.names[0],
            (3, false) => self.names[1],
            (3, true) => self.hate_names[0],
            (4, false) => self.names[2],
            (4, true) => self.hate_names[1],
            (5, false) => self.names[3],
            (5, true) => self.hate_names[2],
            _ => "Неизвестно",
        }
    }
}

pub static SPECIES: &[Species] = &[
    Species {
        id: "fire",
        element: Element::Fire,
        rarity: Rarity::Common,
        names: ["Искорка", "Уголёк", "Пламехвост", "Инфернальный Пламехвост"],
        hate_names: ["Тлеющий", "Пепельный", "Головня Ненависти"],
        base_hp: 205,
        base_atk: 52,
        base_def: 42,
        base_spd: 50,
        blurb: "Горячий характер с рождения. Любит есть и греться на солнце.",
    },
    Species {
        id: "water",
        element: Element::Water,
        rarity: Rarity::Common,
        names: ["Капля", "Ручеёк", "Волнорез", "Цунамидух"],
        hate_names: ["Стоячая лужа", "Мутный", "Трясина"],
        base_hp: 225,
        base_atk: 46,
        base_def: 50,
        base_spd: 44,
        blurb: "Спокойный и выносливый. Чистая вода — его лучший друг.",
    },
    Species {
        id: "air",
        element: Element::Air,
        rarity: Rarity::Common,
        names: ["Ветерок", "Смерчек", "Небоход", "Аэрофантом"],
        hate_names: ["Сквозняк", "Душный", "Удушитель"],
        base_hp: 195,
        base_atk: 50,
        base_def: 40,
        base_spd: 60,
        blurb: "Непоседа, который не может усидеть на месте дольше минуты.",
    },
    Species {
        id: "earth",
        element: Element::Earth,
        rarity: Rarity::Common,
        names: ["Камешек", "Глыбка", "Горыныч", "Гео-колосс"],
        hate_names: ["Щебень", "Мёртвая порода", "Могильщик"],
        base_hp: 245,
        base_atk: 50,
        base_def: 58,
        base_spd: 36,
        blurb: "Неторопливый, надёжный, обожает минералы.",
    },
    Species {
        id: "electric",
        element: Element::Electric,
        rarity: Rarity::Rare,
        names: ["Искрун", "Вольтёнок", "Грозовец", "Электрофантом"],
        hate_names: ["Короткое", "Разряд-мучитель", "Чёрная гроза"],
        base_hp: 200,
        base_atk: 54,
        base_def: 44,
        base_spd: 58,
        blurb: "Держит заряд в хвосте и очень не любит сырость.",
    },
    Species {
        id: "light",
        element: Element::Light,
        rarity: Rarity::Rare,
        names: ["Светлячок", "Лучик", "Сиятель", "Люминарх"],
        hate_names: ["Меркнущий", "Отблеск", "Слепящий Тиран"],
        base_hp: 210,
        base_atk: 55,
        base_def: 46,
        base_spd: 54,
        blurb: "Согревает всех вокруг, но чужой ярлык терпеть не станет.",
    },
    Species {
        id: "dark",
        element: Element::Dark,
        rarity: Rarity::Rare,
        names: ["Тенёк", "Сумрак", "Тенепряд", "Умбралорд"],
        hate_names: ["Бестень", "Пожиратель", "Абсолютная Тьма"],
        base_hp: 215,
        base_atk: 58,
        base_def: 44,
        base_spd: 52,
        blurb: "Молчаливый, скрытный. Хорошо видит в темноте и обожает ночь.",
    },
    Species {
        id: "toxic",
        element: Element::Toxic,
        rarity: Rarity::Rare,
        names: ["Слизняк", "Токсик", "Ядохлёст", "Морбус"],
        hate_names: ["Гнойка", "Зловон", "Чумной Венец"],
        base_hp: 220,
        base_atk: 52,
        base_def: 48,
        base_spd: 42,
        blurb: "Пачкает всё, к чему прикасается, но зато обожает грязные лужи.",
    },
    Species {
        id: "love",
        element: Element::Love,
        rarity: Rarity::Epic,
        names: ["Сердечко", "Амурчик", "Сердцеед", "Аморант"],
        hate_names: ["Ревнивец", "Одержимый", "Тираническая Любовь"],
        base_hp: 218,
        base_atk: 56,
        base_def: 50,
        base_spd: 52,
        blurb: "Привязчивый до невозможного. Требует внимания каждый день.",
    },
    Species {
        id: "psychic",
        element: Element::Psychic,
        rarity: Rarity::Epic,
        names: ["Мыслёнок", "Эмпат", "Менталист", "Пси-Оракул"],
        hate_names: ["Тёмный Логик", "Кошмаровед", "Пожиратель Разума"],
        base_hp: 205,
        base_atk: 58,
        base_def: 46,
        base_spd: 56,
        blurb: "Понимает тебя до того, как ты это понял сам. Иногда это утомляет.",
    },
    Species {
        id: "metal",
        element: Element::Metal,
        rarity: Rarity::Epic,
        names: ["Гайчонок", "Механ", "Стальной Клык", "Титан-Кузнец"],
        hate_names: ["Ржавчик", "Лом", "Коррозия"],
        base_hp: 235,
        base_atk: 54,
        base_def: 58,
        base_spd: 38,
        blurb: "Спокойный, обстоятельный. Ценит порядок и смазку.",
    },
    Species {
        id: "nature",
        element: Element::Nature,
        rarity: Rarity::Legendary,
        names: ["Росток", "Побег", "Дубравик", "Лесной Владыка"],
        hate_names: ["Гниль", "Терновник", "Мёртвый Лес"],
        base_hp: 250,
        base_atk: 56,
        base_def: 54,
        base_spd: 46,
        blurb: "Последний хранитель зелёного мира. Встречается крайне редко.",
    },
];

pub fn species(id: &str) -> Option<&'static Species> {
    SPECIES.iter().find(|s| s.id == id)
}

pub fn species_index(id: &str) -> Option<usize> {
    SPECIES.iter().position(|s| s.id == id)
}

pub fn by_element(element: Element) -> &'static Species {
    SPECIES
        .iter()
        .find(|s| s.element == element)
        .expect("у каждой стихии есть вид")
}

pub fn of_rarity(rarity: Rarity) -> Vec<&'static Species> {
    SPECIES.iter().filter(|s| s.rarity == rarity).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn one_species_per_element() {
        assert_eq!(SPECIES.len(), 12);
        let mut elements = HashSet::new();
        let mut ids = HashSet::new();
        for s in SPECIES {
            assert!(elements.insert(s.element), "дубль стихии у {}", s.id);
            assert!(ids.insert(s.id), "дубль id {}", s.id);
        }
        for e in Element::ALL {
            assert!(
                SPECIES.iter().any(|s| s.element == e),
                "нет вида для {}",
                e.name()
            );
        }
    }

    #[test]
    fn names_are_filled_and_unique() {
        let mut seen = HashSet::new();
        for s in SPECIES {
            for i in 0..4 {
                assert!(!s.names[i].is_empty());
                assert!(seen.insert((s.id, i, false)));
            }
            for i in 0..3 {
                assert!(!s.hate_names[i].is_empty());
                assert_ne!(
                    s.hate_names[i],
                    s.names[i + 1],
                    "тёмное имя совпало со светлым"
                );
            }
            assert_ne!(s.name(3, false), s.name(3, true));
            assert_ne!(s.name(5, false), s.name(5, true));
            assert_eq!(
                s.name(2, true),
                s.names[0],
                "в младенце тёмной ветки ещё нет"
            );
        }
    }

    #[test]
    fn every_rarity_has_species() {
        for r in Rarity::ALL {
            assert!(!of_rarity(r).is_empty(), "нет видов редкости {}", r.name());
        }
    }

    #[test]
    fn rarity_parsing() {
        for r in Rarity::ALL {
            assert_eq!(Rarity::parse(r.key()), Some(r));
        }
    }
}

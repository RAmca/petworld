//! Мировые события: погода, знамения и прочие капризы мира.
//!
//! Событие усиливает одну-две стихии: их питомцы бьют сильнее, получают больше
//! опыта, быстрее восстанавливают энергию, а яйца, открытые во время события,
//! чаще дают питомцев этой стихии. Походы тоже приносят больше.

use crate::element::Element;
use crate::rng::Rng;
use crate::time::MINUTE;

#[derive(Clone, Copy, Debug)]
pub struct EventDef {
    pub id: &'static str,
    pub name: &'static str,
    pub elements: &'static [Element],
    pub desc: &'static str,
}

pub static EVENTS: &[EventDef] = &[
    EventDef {
        id: "rain",
        name: "Дождь",
        elements: &[Element::Water, Element::Ice],
        desc: "Тёплый ливень: вода и лёд бьют сильнее, а опыт капает щедрее.",
    },
    EventDef {
        id: "heat",
        name: "Жара",
        elements: &[Element::Fire],
        desc: "Воздух плавится. Огонь получает всё, остальные — тепловой удар.",
    },
    EventDef {
        id: "storm",
        name: "Гроза",
        elements: &[Element::Electric, Element::Air],
        desc: "Небо трещит по швам. Электричество и воздух на пике формы.",
    },
    EventDef {
        id: "sun",
        name: "Солнцестояние",
        elements: &[Element::Light],
        desc: "Самый длинный день. Свет особенно ярок и особенно добр.",
    },
    EventDef {
        id: "moon",
        name: "Полнолуние",
        elements: &[Element::Dark, Element::Psychic],
        desc: "Луна огромная. Тьма и психология шепчут громче обычного.",
    },
    EventDef {
        id: "bloom",
        name: "Цветение",
        elements: &[Element::Nature, Element::Love],
        desc: "Всё цветёт, включая то, что цвести не должно. Природа и любовь сильны.",
    },
    EventDef {
        id: "love_tide",
        name: "Прилив любви",
        elements: &[Element::Love, Element::Light],
        desc: "Сердца бьются в такт. Любовь и свет поддерживают друг друга.",
    },
    EventDef {
        id: "psi_storm",
        name: "Пси-шторм",
        elements: &[Element::Psychic],
        desc: "Мысли соседей слышно без приборов. Психология на взводе.",
    },
    EventDef {
        id: "metal_hum",
        name: "Металлический гул",
        elements: &[Element::Metal, Element::Earth],
        desc: "Где-то в глубине поёт руда. Металл и земля отзываются.",
    },
    EventDef {
        id: "fumes",
        name: "Испарения",
        elements: &[Element::Toxic],
        desc: "Воздух сладковатый и явно нездоровый. Токсичность чувствует себя дома.",
    },
    EventDef {
        id: "sandstorm",
        name: "Пыльная буря",
        elements: &[Element::Earth, Element::Air],
        desc: "Песок забивает всё. Земля и воздух делят власть.",
    },
    EventDef {
        id: "echo",
        name: "Эхо мира",
        elements: &[Element::Sound],
        desc: "Каждый звук возвращается дважды. Звук звучит громче всех.",
    },
    EventDef {
        id: "blood_moon",
        name: "Кровавая луна",
        elements: &[Element::Blood, Element::Dark],
        desc: "Луна красная, и это никому не нравится. Кровь и тьма набирают силу.",
    },
    EventDef {
        id: "frost",
        name: "Ледостав",
        elements: &[Element::Ice, Element::Water],
        desc: "Вода замерзает на лету. Лёд и вода бьют особенно больно.",
    },
    EventDef {
        id: "eclipse",
        name: "Затмение",
        elements: &[Element::Void, Element::Dark],
        desc: "Солнце гаснет, и пустота с тьмой чувствуют себя как дома.",
    },
    EventDef {
        id: "chaos_surge",
        name: "Всплеск хаоса",
        elements: &[Element::Chaos],
        desc: "Законы мира временно не действуют. Хаос ликует.",
    },
    EventDef {
        id: "starfall",
        name: "Звёздопад",
        elements: &[Element::Star, Element::Light],
        desc: "Небо падает звёздами. Звёзды и свет бьют ярче.",
    },
    EventDef {
        id: "time_distortion",
        name: "Искажение времени",
        elements: &[Element::Time, Element::Psychic],
        desc: "Секунды растягиваются. Время и психология получают власть.",
    },
    EventDef {
        id: "dream_mist",
        name: "Сонный туман",
        elements: &[Element::Dream, Element::Sound],
        desc: "Туман шепчет колыбельные. Сон и звук убаюкивают всех.",
    },
    EventDef {
        id: "gale",
        name: "Ураганный ветер",
        elements: &[Element::Air, Element::Sound],
        desc: "Ветер сносит слова. Воздух и звук сливаются в один порыв.",
    },
];

pub const EVENT_CHANCE: f32 = 55.0;
pub const EVENT_MIN_SECS: u64 = 20 * MINUTE;
pub const EVENT_MAX_SECS: u64 = 70 * MINUTE;
pub const EVENT_ROLL_MIN_SECS: u64 = 50 * MINUTE;
pub const EVENT_ROLL_MAX_SECS: u64 = 150 * MINUTE;

/// Боевые и хозяйственные множители события.
pub const DMG_BONUS: f32 = 1.35;
pub const XP_BONUS: f32 = 1.6;
pub const ENERGY_BONUS: i32 = 8;
pub const HATCH_BIAS: f32 = 4.0;
pub const EXPEDITION_BONUS: f32 = 1.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldEvent {
    pub kind: usize,
    pub started: u64,
    pub ends: u64,
}

impl WorldEvent {
    pub fn new(kind: usize, now: u64, rng: &mut Rng) -> WorldEvent {
        let duration = rng.range(EVENT_MIN_SECS as i64, EVENT_MAX_SECS as i64) as u64;
        WorldEvent {
            kind: kind % EVENTS.len(),
            started: now,
            ends: now + duration,
        }
    }

    pub fn def(&self) -> &'static EventDef {
        &EVENTS[self.kind % EVENTS.len()]
    }

    pub fn is_active(&self, now: u64) -> bool {
        now < self.ends
    }

    pub fn remaining(&self, now: u64) -> u64 {
        self.ends.saturating_sub(now)
    }

    pub fn progress(&self, now: u64) -> f32 {
        let total = (self.ends.saturating_sub(self.started)).max(1) as f32;
        (now.saturating_sub(self.started) as f32 / total).clamp(0.0, 1.0)
    }

    pub fn boosts(&self, element: Element) -> bool {
        self.def().elements.contains(&element)
    }
}

/// «Снимок» события для боя и других расчётов с временными бонусами.
#[derive(Clone, Copy, Debug)]
pub struct EventBonus {
    pub active: bool,
    pub name: &'static str,
    pub elements: &'static [Element],
    pub dmg: f32,
    pub xp: f32,
    pub energy: i32,
    pub hatch_bias: f32,
    pub expedition: f32,
}

impl Default for EventBonus {
    fn default() -> Self {
        EventBonus {
            active: false,
            name: "",
            elements: &[],
            dmg: 1.0,
            xp: 1.0,
            energy: 0,
            hatch_bias: 1.0,
            expedition: 1.0,
        }
    }
}

impl EventBonus {
    pub fn for_event(event: Option<&WorldEvent>, now: u64) -> EventBonus {
        match event {
            Some(e) if e.is_active(now) => EventBonus {
                active: true,
                name: e.def().name,
                elements: e.def().elements,
                dmg: DMG_BONUS,
                xp: XP_BONUS,
                energy: ENERGY_BONUS,
                hatch_bias: HATCH_BIAS,
                expedition: EXPEDITION_BONUS,
            },
            _ => EventBonus::default(),
        }
    }

    pub fn boosts(&self, element: Element) -> bool {
        self.active && self.elements.contains(&element)
    }

    pub fn damage_multiplier(&self, element: Element) -> f32 {
        if self.boosts(element) {
            self.dmg
        } else {
            1.0
        }
    }

    pub fn energy_bonus(&self, element: Element) -> i32 {
        if self.boosts(element) {
            self.energy
        } else {
            0
        }
    }

    /// Как часто событие подкидывает свою стихию в яйца.
    pub fn bias(&self) -> f32 {
        if self.active {
            self.hatch_bias
        } else {
            1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn twenty_events_with_unique_ids() {
        assert_eq!(EVENTS.len(), 20);
        let mut ids = HashSet::new();
        for e in EVENTS {
            assert!(ids.insert(e.id), "дубль события {}", e.id);
        }
    }

    #[test]
    fn every_element_is_covered_by_events() {
        let mut covered = HashSet::new();
        for e in EVENTS {
            for el in e.elements {
                covered.insert(*el);
            }
        }
        for el in Element::ALL {
            assert!(covered.contains(&el), "стихия {} без события", el.name());
        }
    }

    #[test]
    fn event_expires_and_gives_bonus() {
        let mut rng = Rng::new(1);
        let e = WorldEvent::new(0, 1000, &mut rng);
        assert!(e.is_active(1000));
        assert!(!e.is_active(e.ends + 1));
        assert_eq!(e.remaining(1000), e.ends - 1000);
        let bonus = EventBonus::for_event(Some(&e), 1000);
        assert!(bonus.active);
        assert_eq!(bonus.damage_multiplier(Element::Water), DMG_BONUS);
        assert_eq!(bonus.damage_multiplier(Element::Fire), 1.0);
        assert_eq!(bonus.energy_bonus(Element::Ice), ENERGY_BONUS);
        assert_eq!(bonus.energy_bonus(Element::Fire), 0);
    }

    #[test]
    fn expired_event_has_no_bonus() {
        let mut rng = Rng::new(2);
        let e = WorldEvent::new(3, 1000, &mut rng);
        let bonus = EventBonus::for_event(Some(&e), e.ends + 10);
        assert!(!bonus.active);
        assert_eq!(bonus.damage_multiplier(Element::Light), 1.0);
        assert_eq!(bonus.bias(), 1.0);
    }
}

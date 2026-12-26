//! Пятнадцать стихий и то, как они бьют друг друга.
//!
//! Матрица намеренно неполная и «циклическая»: у каждой стихии есть несколько
//! сильных целей, а урон бывает обычным (×1.0), усиленным (×1.5) и ослабленным (×0.7).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Element {
    Fire,
    Water,
    Air,
    Earth,
    Electric,
    Light,
    Dark,
    Love,
    Psychic,
    Metal,
    Toxic,
    Nature,
    Sound,
    Blood,
    Ice,
    Void,
    Chaos,
    Star,
    Time,
    Dream,
}

impl Element {
    /// Порядок важен: первые двенадцать — «старые» стихии, чтобы не ломать
    /// сохранения и индексы предыдущих версий.
    pub const ALL: [Element; 20] = [
        Element::Fire,
        Element::Water,
        Element::Air,
        Element::Earth,
        Element::Electric,
        Element::Light,
        Element::Dark,
        Element::Love,
        Element::Psychic,
        Element::Metal,
        Element::Toxic,
        Element::Nature,
        Element::Sound,
        Element::Blood,
        Element::Ice,
        Element::Void,
        Element::Chaos,
        Element::Star,
        Element::Time,
        Element::Dream,
    ];

    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn from_idx(i: usize) -> Element {
        Element::ALL[i % Element::ALL.len()]
    }

    pub fn parse(s: &str) -> Option<Element> {
        Element::ALL.iter().copied().find(|e| e.key() == s)
    }

    /// Машинный ключ (для сейвов и конфигов).
    pub fn key(self) -> &'static str {
        match self {
            Element::Fire => "fire",
            Element::Water => "water",
            Element::Air => "air",
            Element::Earth => "earth",
            Element::Electric => "electric",
            Element::Light => "light",
            Element::Dark => "dark",
            Element::Love => "love",
            Element::Psychic => "psychic",
            Element::Metal => "metal",
            Element::Toxic => "toxic",
            Element::Nature => "nature",
            Element::Sound => "sound",
            Element::Blood => "blood",
            Element::Ice => "ice",
            Element::Void => "void",
            Element::Chaos => "chaos",
            Element::Star => "star",
            Element::Time => "time",
            Element::Dream => "dream",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Element::Fire => "Огонь",
            Element::Water => "Вода",
            Element::Air => "Воздух",
            Element::Earth => "Земля",
            Element::Electric => "Электричество",
            Element::Light => "Свет",
            Element::Dark => "Тьма",
            Element::Love => "Любовь",
            Element::Psychic => "Психология",
            Element::Metal => "Металл",
            Element::Toxic => "Токсичность",
            Element::Nature => "Природность",
            Element::Sound => "Звук",
            Element::Blood => "Кровь",
            Element::Ice => "Лёд",
            Element::Void => "Пустота",
            Element::Chaos => "Хаос",
            Element::Star => "Звёзды",
            Element::Time => "Время",
            Element::Dream => "Сон",
        }
    }

    /// Короткая метка для таблиц и списков.
    pub fn symbol(self) -> &'static str {
        match self {
            Element::Fire => "ОГН",
            Element::Water => "ВОД",
            Element::Air => "ВОЗ",
            Element::Earth => "ЗЕМ",
            Element::Electric => "ЭЛК",
            Element::Light => "СВТ",
            Element::Dark => "ТЬМ",
            Element::Love => "ЛЮБ",
            Element::Psychic => "ПСИ",
            Element::Metal => "МЕТ",
            Element::Toxic => "ТОК",
            Element::Nature => "ПРИ",
            Element::Sound => "ЗВК",
            Element::Blood => "КРВ",
            Element::Ice => "ЛДД",
            Element::Void => "ПСТ",
            Element::Chaos => "ХАО",
            Element::Star => "ЗВЗ",
            Element::Time => "ВРМ",
            Element::Dream => "СОН",
        }
    }

    /// ANSI-цвет стихии.
    pub fn color(self) -> &'static str {
        match self {
            Element::Fire => "\x1b[38;5;208m",
            Element::Water => "\x1b[38;5;39m",
            Element::Air => "\x1b[38;5;159m",
            Element::Earth => "\x1b[38;5;137m",
            Element::Electric => "\x1b[38;5;226m",
            Element::Light => "\x1b[38;5;230m",
            Element::Dark => "\x1b[38;5;99m",
            Element::Love => "\x1b[38;5;212m",
            Element::Psychic => "\x1b[38;5;177m",
            Element::Metal => "\x1b[38;5;250m",
            Element::Toxic => "\x1b[38;5;118m",
            Element::Nature => "\x1b[38;5;77m",
            Element::Sound => "\x1b[38;5;183m",
            Element::Blood => "\x1b[38;5;160m",
            Element::Ice => "\x1b[38;5;117m",
            Element::Void => "\x1b[38;5;55m",
            Element::Chaos => "\x1b[38;5;196m",
            Element::Star => "\x1b[38;5;227m",
            Element::Time => "\x1b[38;5;180m",
            Element::Dream => "\x1b[38;5;219m",
        }
    }

    /// Стихии, по которым эта бьёт сильнее.
    pub fn strong_against(self) -> &'static [Element] {
        use Element::*;
        match self {
            Fire => &[Nature, Metal, Ice],
            Water => &[Fire, Earth],
            Air => &[Earth, Toxic],
            Earth => &[Electric, Metal, Sound],
            Electric => &[Water, Air],
            Light => &[Dark, Toxic, Blood, Void],
            Dark => &[Psychic, Love],
            Love => &[Toxic, Metal],
            Psychic => &[Love, Earth],
            Metal => &[Air, Nature],
            Toxic => &[Nature, Water, Blood, Electric],
            Nature => &[Water, Earth],
            Sound => &[Psychic, Metal, Ice],
            Blood => &[Love, Nature],
            Ice => &[Water, Nature, Air],
            Void => &[Psychic, Dream],
            Chaos => &[Metal, Sound],
            Star => &[Dark, Void, Chaos],
            Time => &[Blood, Nature, Star],
            Dream => &[Psychic, Time],
        }
    }

    /// Стихии, которые бьют эту сильнее (обратная сторона `strong_against`).
    pub fn weak_to(self) -> Vec<Element> {
        Element::ALL
            .iter()
            .copied()
            .filter(|e| e.strong_against().contains(&self))
            .collect()
    }

    /// Множитель урона атакующей стихии по защищающейся.
    pub fn effectiveness(self, defender: Element) -> f32 {
        if self.strong_against().contains(&defender) {
            1.5
        } else if defender.strong_against().contains(&self) {
            0.7
        } else {
            1.0
        }
    }

    /// Символ стихии для арта (одна ячейка).
    pub fn glyph(self) -> &'static str {
        match self {
            Element::Fire => "△",
            Element::Water => "≈",
            Element::Air => "≋",
            Element::Earth => "▲",
            Element::Electric => "ϟ",
            Element::Light => "✦",
            Element::Dark => "◑",
            Element::Love => "♥",
            Element::Psychic => "◎",
            Element::Metal => "⚙",
            Element::Toxic => "☣",
            Element::Nature => "❧",
            Element::Sound => "♪",
            Element::Blood => "♦",
            Element::Ice => "❄",
            Element::Void => "∅",
            Element::Chaos => "⚡",
            Element::Star => "★",
            Element::Time => "⏳",
            Element::Dream => "☾",
        }
    }
}

impl std::fmt::Display for Element {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_elements_are_unique() {
        for (i, a) in Element::ALL.iter().enumerate() {
            for b in &Element::ALL[i + 1..] {
                assert_ne!(a.key(), b.key());
                assert_ne!(a.name(), b.name());
                assert_ne!(a.symbol(), b.symbol());
            }
        }
        assert_eq!(Element::ALL.len(), 20);
    }

    #[test]
    fn no_mutual_advantages() {
        for a in Element::ALL {
            for b in Element::ALL {
                if a == b {
                    continue;
                }
                let ab = a.strong_against().contains(&b);
                let ba = b.strong_against().contains(&a);
                assert!(
                    !(ab && ba),
                    "взаимное преимущество {} / {}",
                    a.name(),
                    b.name()
                );
            }
        }
    }

    #[test]
    fn every_element_has_strengths() {
        for a in Element::ALL {
            assert!(
                !a.strong_against().is_empty(),
                "{} без сильных сторон",
                a.name()
            );
        }
    }

    #[test]
    fn every_new_element_fits_the_matrix() {
        for e in [
            Element::Sound,
            Element::Blood,
            Element::Ice,
            Element::Void,
            Element::Chaos,
            Element::Star,
            Element::Time,
            Element::Dream,
        ] {
            assert!(!e.weak_to().is_empty(), "у {} нет слабостей", e.name());
            assert!(!e.strong_against().is_empty());
        }
        // лёд бьёт воду и природу, но плавится от огня
        assert_eq!(Element::Ice.effectiveness(Element::Water), 1.5);
        assert_eq!(Element::Fire.effectiveness(Element::Ice), 1.5);
        // звук ломает металл, но глохнет от земли
        assert_eq!(Element::Sound.effectiveness(Element::Metal), 1.5);
        assert_eq!(Element::Earth.effectiveness(Element::Sound), 1.5);
        // кровь сильна против любви, но свет её очищает
        assert_eq!(Element::Blood.effectiveness(Element::Love), 1.5);
        assert_eq!(Element::Light.effectiveness(Element::Blood), 1.5);
    }

    #[test]
    fn effectiveness_is_symmetric_for_weakness() {
        for a in Element::ALL {
            for b in Element::ALL {
                if a == b {
                    continue;
                }
                if a.strong_against().contains(&b) {
                    assert_eq!(a.effectiveness(b), 1.5);
                    assert_eq!(b.effectiveness(a), 0.7);
                }
            }
        }
    }

    #[test]
    fn serde_like_roundtrip() {
        for e in Element::ALL {
            assert_eq!(Element::parse(e.key()), Some(e));
        }
        assert_eq!(Element::parse("nonsense"), None);
    }
}

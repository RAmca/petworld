//! Земли мира: тридцать регионов, по одному на арену.
//!
//! Регион — это не отдельная боевая единица, а «обёртка» над зоной: у него
//! есть рельеф для декоративной карты, короткое описание и набор мест,
//! которые рисуются вокруг карты. Всё остальное (мобы, боссы, дроп) живёт
//! в зоне, поэтому данные не дублируются.

use crate::data::zones::ZONES;
use crate::element::Element;

/// Рельеф определяет, какими символами рисуется земля на карте.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Meadow,
    Ash,
    Water,
    Peaks,
    Caves,
    Forest,
    Town,
    Temple,
    Swamp,
    Ice,
    Canyon,
    Blood,
    Sea,
    Rift,
    Lava,
    Sky,
    Sands,
    Dream,
    Chaos,
    Void,
    Crystal,
    Star,
}

impl Terrain {
    /// Символы «почвы» региона — ими заполняется поле вокруг названия.
    pub fn glyphs(self) -> &'static str {
        match self {
            Terrain::Meadow => "·,·",
            Terrain::Ash => "·.·",
            Terrain::Water => "~≈~",
            Terrain::Peaks => "▲△▲",
            Terrain::Caves => "⌂⌄⌂",
            Terrain::Forest => "♣♠♣",
            Terrain::Town => "□▪□",
            Terrain::Temple => "┬┼┬",
            Terrain::Swamp => "≈·≈",
            Terrain::Ice => "❄*❄",
            Terrain::Canyon => "/\\/",
            Terrain::Blood => "•·•",
            Terrain::Sea => "≈~≈",
            Terrain::Rift => "╱╲╱",
            Terrain::Lava => "≈▲≈",
            Terrain::Sky => "·°·",
            Terrain::Sands => "·~·",
            Terrain::Dream => "·✧·",
            Terrain::Chaos => "?§?",
            Terrain::Void => "·○·",
            Terrain::Crystal => "◇◆◇",
            Terrain::Star => "·✦·",
        }
    }

    /// Один символ-метка региона в таблице списка.
    pub fn mark(self) -> &'static str {
        match self {
            Terrain::Meadow => "❀",
            Terrain::Ash => "≋",
            Terrain::Water => "≈",
            Terrain::Peaks => "▲",
            Terrain::Caves => "⌂",
            Terrain::Forest => "♣",
            Terrain::Town => "□",
            Terrain::Temple => "┬",
            Terrain::Swamp => "≡",
            Terrain::Ice => "❄",
            Terrain::Canyon => "/",
            Terrain::Blood => "•",
            Terrain::Sea => "~",
            Terrain::Rift => "╱",
            Terrain::Lava => "△",
            Terrain::Sky => "°",
            Terrain::Sands => "~",
            Terrain::Dream => "✧",
            Terrain::Chaos => "§",
            Terrain::Void => "○",
            Terrain::Crystal => "◇",
            Terrain::Star => "✦",
        }
    }
}

/// Регион карты. `zone` — индекс в `ZONES`.
pub struct Region {
    pub zone: usize,
    pub terrain: Terrain,
    /// Короткая фраза о земле — показывается под картой.
    pub blurb: &'static str,
}

impl Region {
    pub fn zone(&self) -> &'static crate::data::zones::Zone {
        &ZONES[self.zone]
    }
    pub fn name(&self) -> &'static str {
        ZONES[self.zone].name
    }
    pub fn element(&self) -> Element {
        ZONES[self.zone].element
    }
    pub fn level(&self) -> u32 {
        ZONES[self.zone].req_level
    }
    pub fn color(&self) -> &'static str {
        self.element().color()
    }
}

macro_rules! region {
    ($zone:literal, $terrain:ident, $blurb:literal) => {
        Region {
            zone: $zone,
            terrain: Terrain::$terrain,
            blurb: $blurb,
        }
    };
}

/// Порядок регионов на карте — от безопасных к смертельным.
pub static REGIONS: &[Region] = &[
    region!(0, Meadow, "Тёплые травы, где новичок делает первый шаг."),
    region!(1, Ash, "Серый пепел и запах старого пожара."),
    region!(2, Water, "Чистые ручьи, солёные слёзы, первые находки."),
    region!(3, Peaks, "Гром бьёт в камень, ветер сбивает с ног."),
    region!(4, Caves, "Кристаллы в темноте стоят дороже золота."),
    region!(5, Forest, "Сумрак между стволами, чьи-то глаза в кустах."),
    region!(6, Town, "Заводы гремят, механизмы не спят."),
    region!(7, Temple, "Светлые колонны помнят имена старых героев."),
    region!(8, Swamp, "Топь дышит и шепчет по ночам."),
    region!(9, Ice, "Перевалы скользкие, дыхание превращается в лёд."),
    region!(10, Canyon, "Камни поют, если ударить в нужную точку."),
    region!(11, Blood, "Тропы багровые — по ним не стоит идти одному."),
    region!(12, Forest, "Лесное сердце, где деревья старше мира."),
    region!(13, Sea, "Шторм не кончается никогда, но моряки не сдаются."),
    region!(14, Rift, "Разлом в мир, откуда никто не возвращается прежним."),
    region!(15, Water, "Озёра отражают не то, что ты хочешь увидеть."),
    region!(16, Lava, "Плазма гудит над камнем, воздух режет глаза."),
    region!(17, Forest, "Грибы выше деревьев, споры в каждом вдохе."),
    region!(18, Ash, "Белые кости вместо травы и ветер вместо голоса."),
    region!(19, Star, "Звёзды лежат на земле, как рассыпанные монеты."),
    region!(20, Sands, "Песок течёт вверх по склону — время здесь своё."),
    region!(21, Dream, "Долины, где сон и явь меняются местами."),
    region!(22, Chaos, "Ничего нельзя предсказать дважды подряд."),
    region!(23, Void, "Врата в ничто, и ничто смотрит в ответ."),
    region!(24, Crystal, "Хрусталь звенит от каждого шага."),
    region!(25, Town, "Тёмный базар торгует всем, что нельзя называть вслух."),
    region!(26, Lava, "Острова плывут по расплавленному морю."),
    region!(27, Sky, "Острова в небе, а под ними — только облака."),
    region!(28, Ice, "Глубина льда хранит чужие тайны."),
    region!(29, Temple, "Сердце мира бьётся, и ты это слышишь."),
];

/// Подпись рельефа для строки статуса.
pub fn terrain_name(t: Terrain) -> &'static str {
    match t {
        Terrain::Meadow => "Луга",
        Terrain::Ash => "Пепел",
        Terrain::Water => "Вода",
        Terrain::Peaks => "Скалы",
        Terrain::Caves => "Пещеры",
        Terrain::Forest => "Лес",
        Terrain::Town => "Город",
        Terrain::Temple => "Храм",
        Terrain::Swamp => "Топь",
        Terrain::Ice => "Лёд",
        Terrain::Canyon => "Каньон",
        Terrain::Blood => "Кровавые тропы",
        Terrain::Sea => "Море",
        Terrain::Rift => "Разлом",
        Terrain::Lava => "Лава",
        Terrain::Sky => "Небеса",
        Terrain::Sands => "Пески",
        Terrain::Dream => "Сон",
        Terrain::Chaos => "Хаос",
        Terrain::Void => "Пустота",
        Terrain::Crystal => "Хрусталь",
        Terrain::Star => "Звёзды",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_cover_every_zone() {
        assert_eq!(REGIONS.len(), ZONES.len());
        for (i, r) in REGIONS.iter().enumerate() {
            assert_eq!(r.zone, i, "регион должен ссылаться на свою зону по порядку");
            assert!(!r.blurb.is_empty());
        }
    }

    #[test]
    fn terrain_glyphs_are_multibyte_safe() {
        for t in [
            Terrain::Meadow,
            Terrain::Ice,
            Terrain::Void,
            Terrain::Crystal,
            Terrain::Star,
            Terrain::Chaos,
        ] {
            assert!(t.glyphs().chars().count() >= 3);
            assert_eq!(t.mark().chars().count(), 1);
        }
    }
}

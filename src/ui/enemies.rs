//! Иконки врагов для арены и боя.
//!
//! Мобы в данных описаны только именами и стихиями, поэтому силуэт подбирается
//! по ключевым словам в имени (жук — насекомое, волк — зверь, дух — призрак),
//! а если ни одно слово не подошло — по стихии. Каждый силуэт выровнен по общей
//! оси и использует `@` для глаза, `%` для рта — как и арт питомцев.

use crate::data::zones::Mob;
use crate::element::Element;
use crate::ui::fmt::c;

/// Семейство силуэтов. Отдельный тип, чтобы подбор по имени был тестируемым.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Bug,
    Beast,
    Bird,
    Fish,
    Slime,
    Ghost,
    Golem,
    Plant,
    Undead,
    Humanoid,
    Machine,
    Dragon,
    Orb,
    Serpent,
    Crystal,
    Beast2,
}

impl Shape {
    /// Какой силуэт рисовать: сначала по имени, потом по стихии.
    pub fn for_mob(name: &str, element: Element) -> Shape {
        shape_by_name(name).unwrap_or_else(|| shape_by_element(element))
    }

    /// Один символ для списков и карт.
    pub fn mark(self) -> &'static str {
        match self {
            Shape::Bug => "⌁",
            Shape::Beast => "☗",
            Shape::Bird => "⌄",
            Shape::Fish => "≺",
            Shape::Slime => "◕",
            Shape::Ghost => "☁",
            Shape::Golem => "▣",
            Shape::Plant => "❀",
            Shape::Undead => "☠",
            Shape::Humanoid => "☻",
            Shape::Machine => "⚙",
            Shape::Dragon => "⍟",
            Shape::Orb => "◉",
            Shape::Serpent => "∿",
            Shape::Crystal => "◆",
            Shape::Beast2 => "✦",
        }
    }

    pub fn art(self) -> &'static [&'static str] {
        match self {
            Shape::Bug => &[
                "   \\|/",
                "  \\ @ @ /",
                " __%__",
                "/(_____)\\",
                "  |   |",
                " (__|__)",
            ],
            Shape::Beast => &[
                "  /\\  /\\",
                " /  \\/  \\",
                "| @    @ |",
                "|   %    |",
                " \\  ^^  /",
                "  '----'",
                "  |/  \\|",
            ],
            Shape::Bird => &[
                "   ___",
                "  /   \\__",
                " |  @ @  \\",
                "  \\  %   /",
                "   `---'",
                "    | |",
                "   /   \\",
            ],
            Shape::Fish => &[
                "      ,--,",
                "  ___/ @ @\\",
                " <____ %  ,>",
                "     \\___/",
                "      `--'",
            ],
            Shape::Slime => &[
                "   ,-----,",
                "  /  @ @  \\",
                " |    %    |",
                " |         |",
                " \\_______/",
            ],
            Shape::Ghost => &[
                "   .---.",
                "  / @ @ \\",
                " |   %   |",
                " |       |",
                " |  |  |  |",
                " '--'--'--'",
            ],
            Shape::Golem => &[
                "  ______",
                " /  __  \\",
                "| |@  @| |",
                "| |_%%_| |",
                " \\______/",
                "_/|    |\\_",
                "  |____|",
            ],
            Shape::Plant => &[
                "   \\|/",
                " ---*---",
                "   /|\\",
                "  / @ @ \\",
                " |   %   |",
                "  \\_____/",
            ],
            Shape::Undead => &[
                "  .---.",
                " / @ @ \\",
                " |  %  |",
                " | |_| |",
                "  \\___/",
                "  || ||",
            ],
            Shape::Humanoid => &[
                "   ,--,",
                "  ( @ @ )",
                "   \\ % /",
                "  --|-|--",
                "    | |",
                "   /   \\",
            ],
            Shape::Machine => &[
                "  ,-----,",
                " | [@] [@]",
                " |   %   |",
                " |  ---  |",
                " '--___--'",
                "   |   |",
                "  _|   |_",
            ],
            Shape::Dragon => &[
                "  /\\  ___  /\\",
                " /  \\/ @ \\/  \\",
                " |  %  \\  |",
                " |  \\__/  |",
                "  \\______/",
                "  //    \\\\",
                " //      \\\\",
            ],
            Shape::Orb => &[
                "   .---.",
                "  / @ @ \\",
                " |   %   |",
                "  \\     /",
                "   '---'",
                "  ·  ·  ·",
            ],
            Shape::Serpent => &[
                "    __",
                "  _/  \\_",
                " / @   @ \\",
                " \\   %   /",
                "  \\_____/",
                "   /   \\",
                "  (     )",
                "   \\___/",
            ],
            Shape::Crystal => &[
                "   /\\",
                "  /  \\",
                " / @  \\",
                "/   %  \\",
                "\\      /",
                " \\    /",
                "  \\  /",
                "   \\/",
            ],
            Shape::Beast2 => &[
                " \\ \\  |  / /",
                "  \\ \\ | / /",
                "   \\ \\|/ /",
                "    \\ @ /",
                "    | % |",
                "   /|   |\\",
                "  / |   | \\",
            ],
        }
    }
}

/// Ключевые слова по-русски: имя моба приходит отсюда же, из данных.
fn shape_by_name(name: &str) -> Option<Shape> {
    let low = name.to_lowercase();
    const TABLE: &[(&str, Shape)] = &[
        // насекомые и слизни
        ("жук", Shape::Bug),
        ("паук", Shape::Bug),
        ("мурав", Shape::Bug),
        ("оса", Shape::Bug),
        ("пчел", Shape::Bug),
        ("кома", Shape::Bug),
        ("слиз", Shape::Slime),
        ("медуз", Shape::Ghost),
        ("краб", Shape::Bug),
        ("скорпион", Shape::Bug),
        // звери
        ("волк", Shape::Beast),
        ("пёс", Shape::Beast),
        ("пес", Shape::Beast),
        ("лис", Shape::Beast),
        ("кот", Shape::Beast),
        ("мыш", Shape::Beast),
        ("крыс", Shape::Beast),
        ("обезьян", Shape::Beast),
        ("ёж", Shape::Beast),
        ("еж", Shape::Beast),
        ("медвед", Shape::Beast),
        ("зверь", Shape::Beast2),
        ("охотник", Shape::Beast2),
        // птицы
        ("птиц", Shape::Bird),
        ("ворон", Shape::Bird),
        ("сова", Shape::Bird),
        ("орёл", Shape::Bird),
        ("орел", Shape::Bird),
        ("гриф", Shape::Bird),
        ("куриц", Shape::Bird),
        ("крик", Shape::Bird),
        // рыбы и морские
        ("рыб", Shape::Fish),
        ("щук", Shape::Fish),
        ("акул", Shape::Fish),
        ("осьминог", Shape::Serpent),
        ("угорь", Shape::Serpent),
        ("зме", Shape::Serpent),
        ("змей", Shape::Serpent),
        ("дракон", Shape::Dragon),
        ("червь", Shape::Serpent),
        // духи
        ("дух", Shape::Ghost),
        ("призрак", Shape::Ghost),
        ("тень", Shape::Ghost),
        ("фантом", Shape::Ghost),
        ("предок", Shape::Ghost),
        ("сновид", Shape::Orb),
        ("эхо", Shape::Orb),
        ("глаз", Shape::Orb),
        ("око", Shape::Orb),
        ("шар", Shape::Orb),
        ("ядро", Shape::Orb),
        ("сердц", Shape::Orb),
        ("звезда", Shape::Orb),
        // нежить
        ("скелет", Shape::Undead),
        ("костя", Shape::Undead),
        ("мертв", Shape::Undead),
        ("гнил", Shape::Undead),
        ("мёртв", Shape::Undead),
        ("ликт", Shape::Undead),
        // големы и камни
        ("голем", Shape::Golem),
        ("камен", Shape::Golem),
        ("камн", Shape::Golem),
        ("дуб", Shape::Plant),
        ("древен", Shape::Plant),
        ("дерев", Shape::Plant),
        ("лес", Shape::Plant),
        ("цвет", Shape::Plant),
        ("гриб", Shape::Plant),
        ("спор", Shape::Plant),
        ("лиан", Shape::Plant),
        ("корень", Shape::Plant),
        ("кактус", Shape::Plant),
        // люди
        ("разбойник", Shape::Humanoid),
        ("стражник", Shape::Humanoid),
        ("воин", Shape::Humanoid),
        ("рыцар", Shape::Humanoid),
        ("жрец", Shape::Humanoid),
        ("маг", Shape::Humanoid),
        ("ведьм", Shape::Humanoid),
        ("шаман", Shape::Humanoid),
        ("торговец", Shape::Humanoid),
        ("мастер", Shape::Humanoid),
        ("жнец", Shape::Humanoid),
        ("страж", Shape::Humanoid),
        ("паладин", Shape::Humanoid),
        ("титан", Shape::Golem),
        ("великан", Shape::Golem),
        // механизмы
        ("робот", Shape::Machine),
        ("механ", Shape::Machine),
        ("машин", Shape::Machine),
        ("завод", Shape::Machine),
        ("шестер", Shape::Machine),
        ("дрон", Shape::Machine),
        ("кристалл", Shape::Crystal),
        ("хрустал", Shape::Crystal),
        ("льдин", Shape::Crystal),
        ("лёд", Shape::Crystal),
        ("лед", Shape::Crystal),
    ];
    TABLE
        .iter()
        .find(|(word, _)| low.contains(word))
        .map(|(_, shape)| *shape)
}

fn shape_by_element(element: Element) -> Shape {
    match element {
        Element::Fire => Shape::Dragon,
        Element::Water => Shape::Fish,
        Element::Air => Shape::Bird,
        Element::Earth => Shape::Golem,
        Element::Electric => Shape::Orb,
        Element::Light => Shape::Humanoid,
        Element::Dark => Shape::Ghost,
        Element::Love => Shape::Orb,
        Element::Psychic => Shape::Orb,
        Element::Metal => Shape::Machine,
        Element::Toxic => Shape::Slime,
        Element::Nature => Shape::Plant,
        Element::Sound => Shape::Orb,
        Element::Blood => Shape::Undead,
        Element::Ice => Shape::Crystal,
        Element::Void => Shape::Ghost,
        Element::Chaos => Shape::Beast2,
        Element::Star => Shape::Orb,
        Element::Time => Shape::Crystal,
        Element::Dream => Shape::Ghost,
    }
}

/// Готовые строки иконки врага: цвет стихии и подставленные глаз/рот.
pub fn mob_icon(mob: &Mob, compact: bool) -> Vec<String> {
    sprite(Shape::for_mob(mob.name, mob.element), mob.element, compact)
}

/// Иконка по произвольному имени (боссы живут отдельным типом).
pub fn named_icon(name: &str, element: Element, compact: bool) -> Vec<String> {
    sprite(Shape::for_mob(name, element), element, compact)
}

fn sprite(shape: Shape, element: Element, compact: bool) -> Vec<String> {
    let mut lines: Vec<&'static str> = shape.art().to_vec();
    if compact {
        // компактный вариант: только верхняя половина силуэта
        let keep = (lines.len() + 1) / 2;
        lines.truncate(keep.max(3));
    }
    // `@` — глаза, `%` — рот: каждая пара стоит на своём месте в силуэте
    let mut out = Vec::with_capacity(lines.len());
    for line in &lines {
        let s = line.replace('@', "o").replace('%', "w");
        out.push(c(s, element.color()));
    }
    if !compact {
        out.push(c(element.glyph(), element.color()));
    }
    out
}

/// Широкая карточка врага: иконка слева, имя и слайдер справа.
pub fn mob_card(mob: &Mob) -> Vec<String> {
    let icon = mob_icon(mob, false);
    let width = icon
        .iter()
        .map(|l| crate::ui::fmt::visible_len(l))
        .max()
        .unwrap_or(0);
    icon.into_iter()
        .map(|line| crate::ui::fmt::pad_right(&line, width))
        .collect()
}

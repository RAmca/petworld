//! ASCII-арт питомцев.
//!
//! Один шаблон на стадию, а глаза и рот подставляются по настроению:
//! так питомец «живёт» без десятков картинок. Все строки выровнены по общей
//! оси, поэтому силуэт не «пляшет» при смене настроения.

use crate::data::species::Archetype;
use crate::element::Element;
use crate::pet::{Mood, Pet};
use crate::ui::fmt::{c, GOLD, MAGENTA, RESET};

/// Глаза и рот для настроения.
pub fn face(mood: Mood) -> (&'static str, &'static str) {
    match mood {
        Mood::Happy => ("^", "‿"),
        Mood::Content => ("o", "-"),
        Mood::Sad => ("·", "\\"),
        Mood::Sick => ("-", "~"),
        Mood::Asleep => ("u", "o"),
        Mood::Hateful => ("▼", "▽"),
    }
}

fn template(stage: u8) -> &'static [&'static str] {
    // @ — глаз, % — рот. Одним символом удобнее выравнивать арт.
    match stage {
        // младенец — маленький круглый комок
        2 => &[
            "      ,---.",
            "     /     \\",
            "     | @ @ |",
            "     |  %  |",
            "      \\     /",
            "      `-----'",
        ],
        // подросток — ушки
        3 => &[
            "    /\\   /\\",
            "   /  \\_/  \\",
            "   |  @ @  |",
            "   |   %   |",
            "    \\     /",
            "     `-----'",
        ],
        // в рассвете сил — рога
        4 => &[
            "  /\\       /\\",
            " |   @ @   |",
            "  \\    %    /",
            "   \\  ---  /",
            "    `-----'",
        ],
        // прайм-форма — крылья
        _ => &[
            "  \\  /\\   /\\  /",
            "   \\/  \\_/  \\/",
            "   |   @ @   |",
            "    \\    %    /",
            "     \\  ---  /",
            "      `------'",
        ],
    }
}

/// Прайм-форма получает силуэт по архетипу: танки широкие, маги высокие,
/// штурмовики колючие, скоростные — крылатые.
fn prime_template(archetype: Archetype) -> &'static [&'static str] {
    match archetype {
        Archetype::Tank => &[
            "   /\\_______/\\",
            "  /  _______  \\",
            " |  | @   @ |  |",
            " |  |   %   |  |",
            "  \\  '-----'  /",
            "   '--.___.--'",
            "   /_/     \\_\\",
        ],
        Archetype::Striker => &[
            "    /\\   /\\",
            "   /  \\_/  \\",
            "  /  @   @  \\",
            " <   \\ % /   >",
            "  \\  /---\\  /",
            "   \\/     \\/",
            "   /|     |\\",
        ],
        Archetype::Mage => &[
            "      /\\",
            "     /  \\",
            "    / @  @ \\",
            "   |    %   |",
            "   |  _____ |",
            "  /| /     \\|\\",
            " / |/       \\| \\",
        ],
        Archetype::Speed => &[
            "  \\ /\\     /\\ /",
            "   V  \\___/  V",
            "     | @ @ |",
            "      \\ % /",
            "     /'---'\\",
            "    /       \\",
            "   '-._____.-'",
        ],
        Archetype::Balanced => &[
            "    /\\_____/\\",
            "   /  _____  \\",
            "  |  | @ @ |  |",
            "  |  |  %  |  |",
            "   \\  '---'  /",
            "    '--___--'",
            "    /|     |\\",
        ],
    }
}

/// Личный гребень вида: комбинация стихии и номера вида делает силуэт уникальным.
fn crest_line(element: Element, seed: usize) -> String {
    let g = element.glyph();
    match seed % 6 {
        0 => format!(" {}   {} ", g, g),
        1 => format!("  {}{}{}  ", g, g, g),
        2 => format!(" {}···{} ", g, g),
        3 => format!("  \\{}/  ", g),
        4 => format!("  {} {}  ", g, g),
        _ => format!(" ·{}·{}· ", g, g),
    }
}

fn template_for(archetype: Archetype, stage: u8) -> &'static [&'static str] {
    if stage >= 5 {
        prime_template(archetype)
    } else {
        template(stage)
    }
}

pub fn color_for(pet: &Pet) -> &'static str {
    if pet.hate {
        MAGENTA
    } else if pet.shiny {
        GOLD
    } else {
        pet.element().color()
    }
}

/// Готовые строки арта (уже покрашенные).
pub fn sprite(pet: &Pet) -> Vec<String> {
    let (eye, mouth) = face(pet.mood());
    let color = color_for(pet);
    let mut out = vec![c(crest_line(pet.element(), pet.species), color)];
    out.extend(
        template_for(pet.species().archetype, pet.stage)
            .iter()
            .map(|line| {
                let replaced = line.replace('@', eye).replace('%', mouth);
                if crate::ui::fmt::color_enabled() {
                    format!("{}{}{}", color, replaced, RESET)
                } else {
                    replaced
                }
            }),
    );
    out
}

/// Арт питомца по «сырым» данным (для экранов, где Pet под рукой нет).
pub fn sprite_for(element: Element, stage: u8, mood: Mood, hate: bool, shiny: bool) -> Vec<String> {
    let (eye, mouth) = face(mood);
    let color = if hate {
        MAGENTA
    } else if shiny {
        GOLD
    } else {
        element.color()
    };
    let mut out = vec![c(
        crest_line(element, element.idx() + stage as usize),
        color,
    )];
    out.extend(
        template(stage)
            .iter()
            .map(|line| c(line.replace('@', eye).replace('%', mouth), color)),
    );
    out
}

/// Неокрашенный арт (для зума и анимаций).
pub fn plain_sprite(pet: &Pet) -> Vec<String> {
    let (eye, mouth) = face(pet.mood());
    let mut out = vec![crest_line(pet.element(), pet.species)];
    out.extend(
        template_for(pet.species().archetype, pet.stage)
            .iter()
            .map(|line| line.replace('@', eye).replace('%', mouth)),
    );
    out
}

/// Арт с двойным увеличением: каждый символ превращается в «пиксель» 2×2.
pub fn zoom_sprite(pet: &Pet) -> Vec<String> {
    let color = color_for(pet);
    let mut out = Vec::new();
    for line in plain_sprite(pet) {
        let mut doubled = String::new();
        for ch in line.chars() {
            doubled.push(ch);
            doubled.push(ch);
        }
        let row = c(&doubled, color);
        out.push(row.clone());
        out.push(row);
    }
    out
}

/// Арт с «дыханием»: питомец моргает раз в несколько кадров.
pub fn animated_sprite(pet: &Pet, frame: u64) -> Vec<String> {
    let blinking = frame % 14 == 7 && pet.mood() != Mood::Asleep;
    let color = color_for(pet);
    let (eye, mouth) = face(pet.mood());
    let eye_char = if blinking { "-" } else { eye };
    let mut out = vec![c(crest_line(pet.element(), pet.species), color)];
    out.extend(
        template_for(pet.species().archetype, pet.stage)
            .iter()
            .map(|line| {
                let replaced = line.replace('@', eye_char).replace('%', mouth);
                c(replaced, color)
            }),
    );
    out
}

/// Блок арта с миганием, выровненный по центру.
pub fn animated_block(pet: &Pet, width: usize, frame: u64) -> Vec<String> {
    let lines = animated_sprite(pet, frame);
    let art_width = lines
        .iter()
        .map(|l| crate::ui::fmt::visible_len(l))
        .max()
        .unwrap_or(0);
    let canvas = width.max(art_width);
    let mut out: Vec<String> = lines
        .iter()
        .map(|l| crate::ui::fmt::center(&crate::ui::fmt::pad_right(l, art_width), canvas))
        .collect();
    out.push(String::new());
    out.push(crate::ui::fmt::center(&caption(pet), canvas));
    out
}

/// Блок увеличенного арта.
pub fn zoom_block(pet: &Pet, width: usize) -> Vec<String> {
    let lines = zoom_sprite(pet);
    let art_width = lines
        .iter()
        .map(|l| crate::ui::fmt::visible_len(l))
        .max()
        .unwrap_or(0);
    let canvas = width.max(art_width);
    let mut out: Vec<String> = lines
        .iter()
        .map(|l| crate::ui::fmt::center(&crate::ui::fmt::pad_right(l, art_width), canvas))
        .collect();
    out.push(String::new());
    out.push(crate::ui::fmt::center(&caption(pet), canvas));
    out
}

pub fn egg_sprite(ready: bool) -> Vec<String> {
    let lines: &[&str] = if ready {
        &[
            "      ,--.",
            "    ,' ~  `.",
            "   /  .  .  \\",
            "  |  ~ (  ) ~|",
            "   \\  `'  ~ /",
            "    `.  ~ ,'",
            "      `--'",
        ]
    } else {
        &[
            "      ,--.",
            "    ,'    `.",
            "   /  .  .  \\",
            "  |   (  )   |",
            "   \\   `'   /",
            "    `.    ,'",
            "      `--'",
        ]
    };
    lines.iter().map(|l| c(*l, GOLD)).collect()
}

/// Подпись под артом: имя, стихия, стадия.
pub fn caption(pet: &Pet) -> String {
    let element = pet.element();
    let shiny = if pet.shiny {
        c(" ✦", GOLD)
    } else {
        String::new()
    };
    format!(
        "{}{} {}",
        c(pet.display_name(), element.color()),
        shiny,
        c(format!("[{}]", element.name()), element.color())
    )
}

/// Собрать арт и подпись в блок, выровненный по центру.
pub fn block(pet: &Pet, width: usize) -> Vec<String> {
    let lines = sprite(pet);
    let art_width = lines
        .iter()
        .map(|l| crate::ui::fmt::visible_len(l))
        .max()
        .unwrap_or(0);
    let canvas = width.max(art_width);
    let mut out: Vec<String> = lines
        .iter()
        .map(|l| crate::ui::fmt::center(&crate::ui::fmt::pad_right(l, art_width), canvas))
        .collect();
    out.push(String::new());
    out.push(crate::ui::fmt::center(&caption(pet), canvas));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::species::SPECIES;
    use crate::pet::{stage_name, Pet};

    fn pet(stage: u8, mood: Mood) -> Pet {
        let idx = SPECIES
            .iter()
            .position(|s| s.element == Element::Fire)
            .unwrap();
        let mut p = Pet::new(1, idx, [1, 1, 1, 1], 0);
        p.stage = stage;
        match mood {
            Mood::Happy => p.care.joy = 90.0,
            Mood::Sad => p.care.joy = 10.0,
            Mood::Sick => p.sick = true,
            Mood::Asleep => p.asleep = true,
            Mood::Hateful => {
                p.hate = true;
                p.hate_meter = 90.0;
            }
            Mood::Content => {}
        }
        p
    }

    #[test]
    fn every_stage_has_art() {
        for stage in 2..=5 {
            let p = pet(stage, Mood::Content);
            let art = sprite(&p);
            assert!(!art.is_empty(), "нет арта для стадии {}", stage_name(stage));
            assert!(
                art.iter().all(|l| !l.contains('@') && !l.contains('%')),
                "остались плейсхолдеры на стадии {}",
                stage
            );
        }
    }

    #[test]
    fn all_lines_have_same_width_per_stage() {
        // глаза и рот — один символ, поэтому ширина строк не зависит от настроения
        for stage in 2..=5 {
            let mut widths = Vec::new();
            for (eye, mouth) in [("^", "‿"), ("o", "-"), ("·", "\\"), ("▼", "▽")] {
                let lines: Vec<String> = template(stage)
                    .iter()
                    .map(|l| l.replace('@', eye).replace('%', mouth))
                    .collect();
                widths.push(lines.iter().map(|l| l.chars().count()).max().unwrap());
            }
            let first = widths[0];
            assert!(
                widths.iter().all(|w| *w == first),
                "арт стадии {} меняет ширину: {:?}",
                stage,
                widths
            );
        }
    }

    #[test]
    fn moods_change_faces() {
        let happy = face(Mood::Happy);
        let sad = face(Mood::Sad);
        let hate = face(Mood::Hateful);
        assert_ne!(happy, sad);
        assert_ne!(happy, hate);
        assert_eq!(face(Mood::Happy).0, "^");
    }

    #[test]
    fn art_uses_no_braces_placeholders() {
        for stage in 2..=5 {
            for line in template(stage) {
                assert!(!line.contains('{') && !line.contains('}'));
            }
        }
    }

    #[test]
    fn different_species_have_different_art() {
        let mut a = pet(4, Mood::Content);
        let idx = SPECIES
            .iter()
            .position(|s| s.element == Element::Water)
            .unwrap();
        a.species = idx;
        let b = pet(4, Mood::Content);
        assert_ne!(sprite(&a), sprite(&b), "виды должны отличаться силуэтом");
    }

    #[test]
    fn egg_art_differs_when_ready() {
        let a = egg_sprite(false);
        let b = egg_sprite(true);
        assert_ne!(a, b);
        assert_eq!(a.len(), b.len());
    }
}

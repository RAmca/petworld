//! Интерактивный терминальный интерфейс.
//!
//! Каждый экран — это чистый «кадр» текста, который печатается заново после
//! каждой команды. Ввод строковый, поэтому игра одинаково работает в любом
//! терминале, в том числе через ssh и в pipeclean-режиме для автотестов.

use std::io::{self, Write};
use std::path::PathBuf;

use crate::battle::Outcome;
use crate::data::items::{Potion, Resource, EXPEDITIONS, EXPEDITION_DURATIONS, GACHA_PRICE, ZONES};
use crate::game::{GameState, MAX_EGGS, MAX_PETS, SQUAD_MAX};
use crate::pet::{exp_needed, stage_name, MAX_LEVEL};
use crate::save::save_game;
use crate::time::{fmt_len, now_secs};
use crate::ui::art;
use crate::ui::fmt::{
    bar, bold, c, center, dim, frame, pad_left, pad_right, plural, split_line, truncate_visible,
    wrap, BLUE, CYAN, DARKGRAY, GOLD, GRAY, GREEN, MAGENTA, ORANGE, PINK, RED, WHITE, YELLOW,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Main,
    Pets,
    PetDetail(u64),
    Squad,
    Zones,
    Battle,
    Expeditions,
    Shop,
    Incubator,
    Storage,
    Help,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleMenu {
    Abilities,
    Switch,
    Items,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShopTab {
    Hourly,
    Daily,
    Sell,
}

pub struct App {
    pub gs: GameState,
    pub screen: Screen,
    pub message: Option<(String, bool)>,
    pub running: bool,
    pub save_path: PathBuf,
    pub autosave: bool,
    pub clear_screen: bool,
    battle_menu: BattleMenu,
    shop_tab: ShopTab,
}

impl App {
    pub fn new(gs: GameState, save_path: PathBuf) -> App {
        App {
            gs,
            screen: Screen::Main,
            message: None,
            running: true,
            save_path,
            autosave: true,
            clear_screen: true,
            battle_menu: BattleMenu::Abilities,
            shop_tab: ShopTab::Hourly,
        }
    }

    // ------------------------------------------------------------ вывод ---

    pub fn run(&mut self) -> io::Result<()> {
        loop {
            let now = now_secs();
            self.gs.tick(now);
            if self.autosave {
                let _ = save_game(&self.gs, &self.save_path);
            }
            let mut stdout = io::stdout();
            if self.clear_screen {
                if let Err(err) = write!(stdout, "\x1b[2J\x1b[H") {
                    if err.kind() == io::ErrorKind::BrokenPipe {
                        return Ok(());
                    }
                    return Err(err);
                }
            }
            if let Err(err) = writeln!(stdout, "{}", self.render()) {
                if err.kind() == io::ErrorKind::BrokenPipe {
                    return Ok(());
                }
                return Err(err);
            }
            if !self.running {
                break;
            }
            if let Err(err) = write!(stdout, "\n {} ", c("›", CYAN)) {
                if err.kind() == io::ErrorKind::BrokenPipe {
                    return Ok(());
                }
                return Err(err);
            }
            if let Err(err) = stdout.flush() {
                if err.kind() == io::ErrorKind::BrokenPipe {
                    return Ok(());
                }
                return Err(err);
            }
            let mut line = String::new();
            if io::stdin().read_line(&mut line)? == 0 {
                break;
            }
            self.handle(&line);
        }
        let _ = save_game(&self.gs, &self.save_path);
        Ok(())
    }

    /// Отрисовка одного кадра (без очистки экрана).
    pub fn render(&self) -> String {
        let width = crate::ui::fmt::width();
        let mut out: Vec<String> = Vec::new();
        out.push(self.header(width));
        out.extend(self.body(width));
        if let Some((msg, is_err)) = &self.message {
            out.push(String::new());
            let prefix = if *is_err { "✖ " } else { "✔ " };
            for line in msg.lines() {
                out.extend(wrap(line, width - 3, &format!("{}{}", prefix, "")));
            }
        }
        out.push(String::new());
        out.push(self.footer(width));
        out.join("\n")
    }

    fn header(&self, width: usize) -> String {
        let inv = &self.gs.player.inventory;
        let left = format!(
            "{} {}",
            c("✦ PETWORLD", GOLD),
            dim(format!("v{}", env!("CARGO_PKG_VERSION")))
        );
        let right = if width >= 72 {
            format!(
                "{} {}  {} {}  {} {}  {} {}",
                c("¤", YELLOW),
                c(inv.coins.to_string(), YELLOW),
                c("еда", GRAY),
                inv.count(Resource::Food),
                c("вода", GRAY),
                inv.count(Resource::Water),
                c("✧", MAGENTA),
                inv.count(Resource::Crystal)
            )
        } else {
            format!("{} {}", c("¤", YELLOW), c(inv.coins.to_string(), YELLOW))
        };
        let inner = width.saturating_sub(4);
        let line = pad_right(&split_line(&left, &right, inner), inner);
        let border = |s: &str| c(s, DARKGRAY);
        format!(
            "{}\n{} {} {}\n{}",
            border(&format!("╭{}╮", "─".repeat(width - 2))),
            border("│"),
            line,
            border("│"),
            border(&format!("╰{}╯", "─".repeat(width - 2)))
        )
    }

    fn footer(&self, width: usize) -> String {
        let hints: Vec<&str> = match &self.screen {
            Screen::Main => vec![
                "1 питомцы · 2 отряд · 3 бой · 4 походы · 5 магазин",
                "6 инкубатор · 7 склад · 8 помощь · q выход",
            ],
            Screen::Pets => vec!["1-9 выбрать питомца · b назад · m меню · ? помощь"],
            Screen::PetDetail(_) => vec![
                "f кормить · w поить · p играть · t погладить · m помыть · s сон",
                "g тренировка · y N игрушка · k N реликвия · u N приём",
                "e эволюция · r имя · c наказать · i N зелье · b назад",
            ],
            Screen::Squad => {
                vec!["1-9 вкл/выкл питомца · a N выбрать отряд · c имя создать · b назад"]
            }
            Screen::Zones => vec!["1-9 бой · w N босс · b назад · m меню"],
            Screen::Battle => {
                if self
                    .gs
                    .battle
                    .as_ref()
                    .map(|b| b.finished.is_some())
                    .unwrap_or(false)
                {
                    vec!["Enter — закончить бой и вернуться"]
                } else {
                    vec!["1-4 приём · s N смена · i N зелье · f бежать"]
                }
            }
            Screen::Expeditions => vec![
                "n ВИД ДЛИТ ПИТОМЦЫ — отправить (например: n 1 2 1 3)",
                "1-9 забрать · c N отменить · b назад",
            ],
            Screen::Shop => vec!["1-9 купить · h часовые · d дневные · s N КОЛ продать · b назад"],
            Screen::Incubator => vec!["1-9 вылупить · u N ускорить · g гача-яйцо · b назад"],
            Screen::Storage => vec!["b назад · m меню"],
            Screen::Help => vec!["b назад"],
        };
        hints
            .iter()
            .map(|h| truncate_visible(&c(*h, GRAY), width))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn body(&self, width: usize) -> Vec<String> {
        match &self.screen {
            Screen::Main => self.view_main(width),
            Screen::Pets => self.view_pets(width),
            Screen::PetDetail(id) => self.view_pet_detail(*id, width),
            Screen::Squad => self.view_squad(width),
            Screen::Zones => self.view_zones(width),
            Screen::Battle => self.view_battle(width),
            Screen::Expeditions => self.view_expeditions(width),
            Screen::Shop => self.view_shop(width),
            Screen::Incubator => self.view_incubator(width),
            Screen::Storage => self.view_storage(width),
            Screen::Help => self.view_help(width),
        }
    }

    // ----------------------------------------------------------- экраны ---

    fn view_main(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        if !gs.offline_report.is_empty() {
            let mut lines = Vec::new();
            for line in gs.offline_report.iter().take(4) {
                lines.push(c(line, YELLOW));
            }
            out.extend(frame("Пока вас не было", &lines, width, YELLOW));
            out.push(String::new());
        }

        if gs.pets.is_empty() {
            let egg = art::egg_sprite(gs.eggs.iter().any(|e| e.is_ready(now_secs())));
            for line in &egg {
                out.push(center(line, width));
            }
            out.push(String::new());
            if let Some(e) = gs.eggs.first() {
                let text = if e.is_ready(now_secs()) {
                    "Яйцо готово! Загляните в инкубатор (6) и вылупите питомца.".to_string()
                } else {
                    format!(
                        "Яйцо высиживается: {} (загляните в инкубатор — 6).",
                        fmt_len(e.time_left(now_secs()))
                    )
                };
                out.push(center(&c(text, YELLOW), width));
            } else {
                out.push(center(
                    &c(
                        "Купите яйцо в магазине или отправьте отряд за находками.",
                        YELLOW,
                    ),
                    width,
                ));
            }
            out.push(String::new());
            out.extend(frame(
                "С чего начать",
                &[
                    format!("{} Дождитесь вылупления первого питомца.", c("1.", CYAN)),
                    format!("{} Соберите отряд из питомцев (пункт 2).", c("2.", CYAN)),
                    format!("{} Сходите на арену за ресурсами (пункт 3).", c("3.", CYAN)),
                    format!(
                        "{} Отправьте питомцев в поход за едой (пункт 4).",
                        c("4.", CYAN)
                    ),
                    format!(
                        "{} В магазине смотрите часовые и дневные товары (пункт 5).",
                        c("5.", CYAN)
                    ),
                ],
                width,
                DARKGRAY,
            ));
            return out;
        }

        let featured = gs
            .squad_pets()
            .first()
            .copied()
            .or_else(|| gs.pets.first())
            .unwrap();
        let left = art::block(featured, 26);
        let mut right: Vec<String> = Vec::new();
        let st = featured.stats();
        right.push(format!(
            "{} {}",
            c("Питомец", GRAY),
            c(featured.display_name(), featured.element().color())
        ));
        right.push(format!(
            "{} · ур. {} · {}",
            c(featured.element().name(), featured.element().color()),
            c(featured.level.to_string(), WHITE),
            c(featured.stage_label(), GRAY)
        ));
        right.push(String::new());
        right.push(self.care_row("Сытость", featured.care.satiety, YELLOW));
        right.push(self.care_row("Жажда", featured.care.hydration, BLUE));
        right.push(self.care_row("Настроение", featured.care.joy, PINK));
        right.push(self.care_row("Здоровье", featured.care.health, GREEN));
        right.push(String::new());
        right.push(format!(
            "{} {}   {} {}   {} {}",
            c("ХП", GRAY),
            c(st.hp.to_string(), GREEN),
            c("АТК", GRAY),
            c(st.atk.to_string(), ORANGE),
            c("ЗАЩ", GRAY),
            c(st.def.to_string(), CYAN)
        ));
        if featured.is_ready_to_evolve() {
            right.push(c("✦ Готов к эволюции!", GOLD));
        }
        if featured.hate {
            right.push(c("▼ Идёт по пути ненависти", MAGENTA));
        }
        if featured.sick {
            right.push(c("Болеет — нужна аптечка", RED));
        }
        out.extend(columns(&left, &right, 28));

        out.push(String::new());
        out.push(section("Питомцы", width));
        let ready = gs.ready_to_evolve().len();
        for (i, pet) in gs.pets.iter().take(6).enumerate() {
            let mood = pet.mood();
            let mood_color = match mood {
                crate::pet::Mood::Happy => GREEN,
                crate::pet::Mood::Content => WHITE,
                crate::pet::Mood::Sad => YELLOW,
                crate::pet::Mood::Sick => RED,
                crate::pet::Mood::Asleep => CYAN,
                crate::pet::Mood::Hateful => MAGENTA,
            };
            let index = c(format!("[{}]", i + 1), DARKGRAY);
            let element_cell = format!(
                "{} {}",
                c(pet.element().symbol(), pet.element().color()),
                bar(pet.care.average(), 100.0, 8, GREEN)
            );
            out.push(format!(
                "{} {} {} {} {}",
                index,
                pad_right(&c(pet.display_name(), pet.element().color()), 20),
                pad_right(&format!("ур.{:>2}", pet.level), 7),
                pad_right(&c(mood.name(), mood_color), 12),
                element_cell
            ));
        }
        if gs.pets.len() > 6 {
            out.push(dim(format!("… и ещё {} питомцев", gs.pets.len() - 6)));
        }
        if ready > 0 {
            out.push(c(
                format!(
                    "✦ {} готов{} к эволюции",
                    plural(ready as u64, "питомец", "питомца", "питомцев"),
                    if ready == 1 { "" } else { "ы" }
                ),
                GOLD,
            ));
        }

        out.push(String::new());
        out.push(section("Отряд и инкубатор", width));
        let squad = &gs.squads[gs.active_squad.min(gs.squads.len() - 1)];
        let names: Vec<String> = squad
            .members
            .iter()
            .filter_map(|id| gs.pet(*id))
            .map(|p| format!("{} (ур.{})", p.display_name(), p.level))
            .collect();
        out.push(format!(
            "{} {}  {}",
            c("Отряд:", GRAY),
            c(&squad.name, CYAN),
            if names.is_empty() {
                c("пусто — зайдите в «Отряд»", YELLOW)
            } else {
                names.join(", ")
            }
        ));
        if gs.eggs.is_empty() {
            out.push(format!("{} {}", c("Инкубатор:", GRAY), dim("пусто")));
        } else {
            for egg in gs.eggs.iter().take(3) {
                let ready = egg.is_ready(now_secs());
                let status = if ready {
                    c("готово к вылуплению!", GREEN)
                } else {
                    format!("ещё {}", fmt_len(egg.time_left(now_secs())))
                };
                out.push(format!(
                    "{} {} {} {}",
                    c("Инкубатор:", GRAY),
                    c(egg.title(), GOLD),
                    bar(egg.progress(now_secs()), 1.0, 8, CYAN),
                    status
                ));
            }
            if gs.eggs.len() > 3 {
                out.push(dim(format!("… и ещё {} яиц", gs.eggs.len() - 3)));
            }
        }

        if let Some(job) = gs.expeditions.first() {
            out.push(String::new());
            out.push(section("Последний поход", width));
            out.push(format!(
                "{} · {} · {}",
                c(job.kind().name, CYAN),
                bar(job.progress(now_secs()), 1.0, 10, CYAN),
                if job.is_done(now_secs()) {
                    c("готово, забирайте!", GREEN)
                } else {
                    format!("осталось {}", fmt_len(job.time_left(now_secs())))
                }
            ));
        }

        out.push(String::new());
        out.push(format!(
            "{} {}",
            c("Подсказка:", CYAN),
            truncate_visible(&gs.next_goal_hint(), width.saturating_sub(12))
        ));

        out.push(String::new());
        out.push(section("Журнал", width));
        let start = gs.log.len().saturating_sub(5);
        for line in &gs.log[start..] {
            out.push(format!("  {}", truncate_visible(line, width - 2)));
        }
        out
    }

    fn care_row(&self, label: &str, value: f32, color: &str) -> String {
        let barw = 12;
        format!(
            "{} {} {}",
            pad_right(&c(label, GRAY), 12),
            bar(value, 100.0, barw, color),
            pad_left(&format!("{:.0}", value), 4)
        )
    }

    fn view_pets(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        out.push(section("Все питомцы", width));
        if gs.pets.is_empty() {
            out.push(c("Питомцев пока нет — вылупите яйцо в инкубаторе.", YELLOW));
            return out;
        }
        let busy = gs.pets_on_expedition();
        for (i, pet) in gs.pets.iter().enumerate() {
            let mark = if busy.contains(&pet.id) { "⛺" } else { " " };
            let index = c(format!("[{}]", i + 1), DARKGRAY);
            let details = format!(
                "ур.{:<2} {} {}",
                pet.level,
                pad_right(&format!("[{}]", pet.element().symbol()), 6),
                pad_right(&c(stage_name(pet.stage), GRAY), 16)
            );
            out.push(format!(
                "{} {} {} {}",
                index,
                mark,
                pad_right(&c(pet.display_name(), pet.element().color()), 22),
                details
            ));
            out.push(format!(
                "     {} {}  {} {}  {} {}",
                c("сыт", DARKGRAY),
                bar(pet.care.satiety, 100.0, 6, YELLOW),
                c("настр", DARKGRAY),
                bar(pet.care.joy, 100.0, 6, PINK),
                c("зд", DARKGRAY),
                bar(pet.care.health, 100.0, 6, GREEN)
            ));
            let mut marks: Vec<String> = vec![dim(pet.mood().name())];
            if pet.is_ready_to_evolve() {
                marks.push(c("готов к эволюции", GOLD));
            }
            if pet.sick {
                marks.push(c("болеет", RED));
            }
            if busy.contains(&pet.id) {
                marks.push(c("в походе", CYAN));
            }
            marks.push(dim(format!("сила {}", pet.power())));
            out.push(format!("     {}", marks.join(" · ")));
            if i + 1 < gs.pets.len() {
                out.push(dim("     ·"));
            }
        }
        out.push(String::new());
        out.push(format!(
            "{} {}",
            c("Свободных мест:", GRAY),
            MAX_PETS.saturating_sub(gs.pets.len())
        ));
        out
    }

    fn view_pet_detail(&self, pet_id: u64, width: usize) -> Vec<String> {
        let mut out = Vec::new();
        let Some(pet) = self.gs.pet(pet_id) else {
            out.push(c("Питомец не найден.", RED));
            return out;
        };
        let left = art::block(pet, 28);
        let mut right = Vec::new();
        let st = pet.stats();
        right.push(format!(
            "{} {}",
            c(pet.display_name(), pet.element().color()),
            if pet.shiny {
                c("✦ shiny", GOLD)
            } else {
                String::new()
            }
        ));
        right.push(format!(
            "{} · {} · ур. {}/{}",
            c(pet.element().name(), pet.element().color()),
            c(stage_name(pet.stage), GRAY),
            c(pet.level.to_string(), WHITE),
            MAX_LEVEL
        ));
        let need = exp_needed(pet.level);
        right.push(format!(
            "{} {} {}",
            c("Опыт", GRAY),
            bar(pet.exp as f32, need as f32, 12, CYAN),
            if need == u32::MAX {
                "максимум".to_string()
            } else {
                format!("{}/{}", pet.exp, need)
            }
        ));
        right.push(String::new());
        right.push(self.care_row("Сытость", pet.care.satiety, YELLOW));
        right.push(self.care_row("Жажда", pet.care.hydration, BLUE));
        right.push(self.care_row("Настроение", pet.care.joy, PINK));
        right.push(self.care_row("Чистота", pet.care.hygiene, CYAN));
        right.push(self.care_row("Бодрость", pet.care.vigor, ORANGE));
        right.push(self.care_row("Здоровье", pet.care.health, GREEN));
        out.extend(columns(&left, &right, 30));

        out.push(String::new());
        let relationship = if pet.hate {
            format!(
                "{} {} {}",
                c("Ненависть", MAGENTA),
                bar(pet.hate_meter, 100.0, 12, MAGENTA),
                c(format!("{:.0}", pet.hate_meter), MAGENTA)
            )
        } else {
            format!(
                "{} {} {}",
                c("Привязанность", PINK),
                bar(pet.bond, 100.0, 12, PINK),
                c(format!("{:.0}", pet.bond), PINK)
            )
        };
        let defense = format!("{} {}", c("ЗАЩ", GRAY), cyan(st.def));
        out.push(format!(
            "{}   {} {}   {} {}   {}",
            relationship,
            c("ХП", GRAY),
            green(st.hp),
            c("АТК", GRAY),
            orange(st.atk),
            defense
        ));
        if pet.is_ready_to_evolve() {
            let (cr, es) = pet.evolution_cost();
            let mut cost = Vec::new();
            if cr > 0 {
                cost.push(plural(cr as u64, "кристалл", "кристалла", "кристаллов"));
            }
            if es > 0 {
                cost.push(plural(es as u64, "эссенция", "эссенции", "эссенции"));
            }
            out.push(c(
                format!(
                    "✦ Готов к эволюции! Нужно: {}. Команда «e».",
                    if cost.is_empty() {
                        "ничего".to_string()
                    } else {
                        cost.join(" и ")
                    }
                ),
                GOLD,
            ));
        }
        if pet.hate {
            out.push(c(
                format!(
                    "▼ Ненавидит: шанс своеволия {:.0}%. В походах — своя добыча.",
                    pet.chaos_chance() * 100.0
                ),
                MAGENTA,
            ));
        }
        if pet.sick {
            out.push(c("Болеет: лечение нужно, чтобы снова воевать.", RED));
        }
        if pet.asleep {
            out.push(c("Спит: нажмите s, чтобы разбудить.", CYAN));
        }

        out.push(String::new());
        out.push(section("Способности", width));
        for (i, inst) in pet.abilities.iter().enumerate() {
            let def = inst.def();
            let cost = format!("{}эн", def.cost);
            out.push(format!(
                "{} {} {} {}",
                c(format!("u{}", i + 1), DARKGRAY),
                pad_right(&c(def.name, def.element.color()), 24),
                pad_right(&format!("ур.{}", inst.level), 6),
                dim(format!("сила ×{:.2} · {}", inst.power_mult(), cost))
            ));
            if let Some((ess, cry)) = inst.upgrade_cost() {
                out.push(format!(
                    "     {}",
                    dim(format!("улучшение: {} эссенции, {} кристаллов", ess, cry))
                ));
            }
        }

        out.push(String::new());
        out.push(section("Реликвия", width));
        match pet.artifact.and_then(crate::data::artifact) {
            Some(art) => {
                out.push(format!(
                    "{} {} {}",
                    c("Надето:", GRAY),
                    c(art.name, GOLD),
                    dim(artifact_bonus_line(art))
                ));
                out.push(dim("k 0 — снять реликвию"));
            }
            None => out.push(dim(
                "Реликвия не надета. Редкие находки ищутся в походах и у боссов.",
            )),
        }
        let owned = &self.gs.player.inventory.artifacts;
        if !owned.is_empty() {
            for (i, id) in owned.iter().enumerate() {
                if let Some(art) = crate::data::artifact(id) {
                    let equipped_elsewhere = self
                        .gs
                        .pets
                        .iter()
                        .any(|p| p.id != pet_id && p.artifact == Some(art.id));
                    let mark = if pet.artifact == Some(art.id) {
                        c(" (надето)", GREEN)
                    } else if equipped_elsewhere {
                        c(" (на другом питомце)", DARKGRAY)
                    } else {
                        String::new()
                    };
                    out.push(format!(
                        "{} {} {}{}",
                        c(format!("k{}", i + 1), DARKGRAY),
                        pad_right(&c(art.name, GOLD), 22),
                        dim(artifact_bonus_line(art)),
                        mark
                    ));
                }
            }
        }

        out.push(String::new());
        out.push(section("Игрушки и зелья", width));
        let toys = &self.gs.player.inventory.toys;
        if toys.is_empty() {
            out.push(dim("Игрушек нет — купите в магазине."));
        } else {
            let names: Vec<String> = toys
                .iter()
                .enumerate()
                .map(|(i, id)| {
                    let t = crate::data::toy(id).map(|t| t.name).unwrap_or(id);
                    format!("{} {}", c(format!("y{}", i + 1), DARKGRAY), t)
                })
                .collect();
            out.push(names.join("  "));
        }
        let potions: Vec<String> = pet_potions(&self.gs)
            .iter()
            .enumerate()
            .map(|(i, p)| {
                format!(
                    "{} {}×{}",
                    c(format!("i{}", i + 1), DARKGRAY),
                    p.name(),
                    self.gs.player.inventory.potion_count(*p)
                )
            })
            .collect();
        if potions.is_empty() {
            out.push(dim("Зелий нет."));
        } else {
            out.push(potions.join("  "));
        }

        out.push(String::new());
        out.push(format!(
            "{} {}   {} {}   {} {}",
            c("Боёв выиграно:", GRAY),
            pet.battles_won,
            c("Походов:", GRAY),
            pet.expeditions_done,
            c("Игр:", GRAY),
            pet.play_sessions
        ));
        out
    }

    fn view_squad(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        out.push(section("Отряды", width));
        let mut line = String::new();
        for (i, squad) in gs.squads.iter().enumerate() {
            let mark = if i == gs.active_squad { "*" } else { " " };
            line.push_str(&format!(
                "{}{} {}  ",
                c(format!("[{}]", i + 1), DARKGRAY),
                mark,
                c(&squad.name, CYAN)
            ));
        }
        out.push(line);
        out.push(String::new());
        out.push(section(
            &format!("Состав активного отряда (до {})", SQUAD_MAX),
            width,
        ));
        let squad = &gs.squads[gs.active_squad.min(gs.squads.len() - 1)];
        for id in &squad.members {
            if let Some(pet) = gs.pet(*id) {
                out.push(format!(
                    "  {} {} — ур.{} {}",
                    c("●", GREEN),
                    c(pet.display_name(), pet.element().color()),
                    pet.level,
                    dim(pet.stage_label())
                ));
            }
        }
        if squad.members.is_empty() {
            out.push(c("  Пусто. Выбирайте питомцев из списка ниже.", YELLOW));
        }
        out.push(String::new());
        out.push(section("Все питомцы", width));
        for (i, pet) in gs.pets.iter().enumerate() {
            let in_squad = squad.members.contains(&pet.id);
            let busy = gs.pets_on_expedition().contains(&pet.id);
            let mark = if in_squad {
                c("[+]", GREEN)
            } else if busy {
                c("[⛺]", CYAN)
            } else {
                c("[ ]", DARKGRAY)
            };
            let status = if busy {
                c("в походе", CYAN)
            } else if pet.sick {
                c("болеет", RED)
            } else {
                dim(pet.stage_label())
            };
            out.push(format!(
                "{} {} {} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                mark,
                pad_right(&c(pet.display_name(), pet.element().color()), 20),
                pad_right(&format!("ур.{:<2}", pet.level), 7),
                status
            ));
        }
        out.push(String::new());
        out.push(format!(
            "{} {}",
            c("Средний уровень отряда:", GRAY),
            c(format!("{:.1}", gs.squad_avg_level()), WHITE)
        ));
        out
    }

    fn view_zones(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        out.push(section("Арена", width));
        out.push(format!(
            "{} {} {}",
            c("Средний уровень отряда:", GRAY),
            c(format!("{:.1}", gs.squad_avg_level()), WHITE),
            dim("(бой открывается с рекомендованного уровня)")
        ));
        out.push(String::new());
        for (i, zone) in ZONES.iter().enumerate() {
            let locked = gs.squad_avg_level() < zone.req_level as f32;
            let boss_done = gs.stats.bosses_beaten.contains(&i);
            let color = if locked {
                DARKGRAY
            } else {
                zone.element.color()
            };
            out.push(format!(
                "{} {} {} {}",
                c(format!("[{:>2}]", i + 1), DARKGRAY),
                pad_right(&c(zone.name, color), 26),
                pad_right(&c(format!("[{}]", zone.element.symbol()), color), 7),
                if locked {
                    c(format!("нужен ур.{}", zone.req_level), RED)
                } else if boss_done {
                    c("босс повержен ✓", GREEN)
                } else if gs.squad_avg_level() < zone.boss.level.saturating_sub(1) as f32 {
                    c(
                        format!(
                            "босс ур.{} (ср. ур.{})",
                            zone.boss.level,
                            zone.boss.level - 1
                        ),
                        ORANGE,
                    )
                } else {
                    c(format!("босс ур.{} готов", zone.boss.level), YELLOW)
                }
            ));
            out.push(format!("     {}", dim(zone.desc)));
        }
        out.push(String::new());
        if gs.squad_pets().is_empty() {
            out.push(c(
                "Отряд пуст — наберите питомцев на экране «Отряд».",
                YELLOW,
            ));
        }
        out.push(dim(
            "Обычный бой: номер зоны. Босс: «w номер зоны» (например, w 1).",
        ));
        out
    }

    fn view_battle(&self, width: usize) -> Vec<String> {
        let Some(battle) = self.gs.battle.as_ref() else {
            return vec![c("Бой не найден.", RED)];
        };
        let mut out = Vec::new();
        let title = format!(
            "{} {}",
            if battle.is_boss { "БОСС" } else { "Бой" },
            c(battle.zone().name, battle.zone().element.color())
        );
        out.push(split_line(
            &bold(title),
            &dim(format!("раунд {}", battle.round)),
            width,
        ));
        out.push(String::new());

        for enemy in &battle.enemies {
            let alive = enemy.alive();
            let hp_color = if enemy.hp as f32 / enemy.max_hp as f32 > 0.5 {
                GREEN
            } else if enemy.hp as f32 / enemy.max_hp as f32 > 0.22 {
                YELLOW
            } else {
                RED
            };
            out.push(format!(
                "{} {} {} {}",
                if alive {
                    c("◆", RED)
                } else {
                    c("✖", DARKGRAY)
                },
                pad_right(
                    &c(
                        &enemy.name,
                        if alive {
                            enemy.element.color()
                        } else {
                            DARKGRAY
                        }
                    ),
                    30
                ),
                if alive {
                    bar(enemy.hp as f32, enemy.max_hp as f32, 14, hp_color)
                } else {
                    bar(0.0, 1.0, 14, DARKGRAY)
                },
                if alive {
                    format!("{}/{}", enemy.hp.max(0), enemy.max_hp)
                } else {
                    dim("повержен")
                }
            ));
            if alive
                && (enemy.poison_turns > 0
                    || enemy.atk_mod != 0
                    || enemy.def_mod != 0
                    || enemy.stunned)
            {
                let mut marks = Vec::new();
                if enemy.poison_turns > 0 {
                    marks.push(c(format!("яд {}х", enemy.poison_turns), GREEN));
                }
                if enemy.atk_mod != 0 {
                    marks.push(c(format!("атк {:+}%", enemy.atk_mod), MAGENTA));
                }
                if enemy.def_mod != 0 {
                    marks.push(c(format!("защ {:+}%", enemy.def_mod), MAGENTA));
                }
                if enemy.stunned {
                    marks.push(c("оглушён", YELLOW));
                }
                out.push(format!("   {}", marks.join(" · ")));
            }
        }

        out.push(String::new());
        let active = battle.active();
        let hp_color = if active.hp as f32 / active.max_hp as f32 > 0.5 {
            GREEN
        } else if active.hp as f32 / active.max_hp as f32 > 0.22 {
            YELLOW
        } else {
            RED
        };
        let hp_text = format!("{}/{}", active.hp.max(0), active.max_hp);
        out.push(format!(
            "{} {} {} {}",
            c("Ваш ход:", GRAY),
            c(&active.name, active.element.color()),
            bar(active.hp as f32, active.max_hp as f32, 16, hp_color),
            hp_text
        ));
        out.push(format!(
            "{} {}   {} {}",
            c("Энергия", GRAY),
            bar(
                active.energy as f32,
                crate::battle::MAX_ENERGY as f32,
                14,
                CYAN
            ),
            c(
                format!("{}/{}", active.energy, crate::battle::MAX_ENERGY),
                CYAN
            ),
            ""
        ));

        let mut squad_line = String::new();
        for (i, member) in battle.squad.iter().enumerate() {
            let label = format!("{} {}", i + 1, member.name);
            if !member.alive() {
                squad_line.push_str(&c(format!("{}✖ ", label), DARKGRAY));
            } else if i == battle.active {
                squad_line.push_str(&c(format!("{}● ", label), GREEN));
            } else {
                squad_line.push_str(&dim(format!("{}○ ", label)));
            }
        }
        out.push(format!("{} {}", c("Отряд:", GRAY), squad_line));

        out.push(String::new());
        if battle.finished.is_none() {
            match self.battle_menu {
                BattleMenu::Abilities => {
                    out.push(section("Приёмы", width));
                    let list = battle.available_abilities();
                    let energy = battle.squad[battle.active].energy;
                    for (pos, (_, _, def)) in list.into_iter().enumerate() {
                        let can = energy >= def.cost;
                        let color = if can { def.element.color() } else { DARKGRAY };
                        out.push(format!(
                            "{} {} {} {}",
                            c(format!("[{}]", pos + 1), DARKGRAY),
                            pad_right(&c(def.name, color), 24),
                            pad_right(&format!("{}эн", def.cost), 6),
                            dim(def.desc)
                        ));
                    }
                }
                BattleMenu::Switch => {
                    out.push(section("Смена питомца ( стоит хода )", width));
                    for (i, member) in battle.squad.iter().enumerate() {
                        out.push(format!(
                            "{} {} {}{}",
                            c(format!("[{}]", i + 1), DARKGRAY),
                            pad_right(&member.name, 22),
                            bar(member.hp as f32, member.max_hp as f32, 10, GREEN),
                            if !member.alive() {
                                c("  без сил", RED)
                            } else {
                                String::new()
                            }
                        ));
                    }
                    out.push(dim("s N — выйти этим питомцем"));
                }
                BattleMenu::Items => {
                    out.push(section("Зелья в бою", width));
                    let items = [(1, Potion::Medkit), (2, Potion::Vigor), (3, Potion::Tonic)];
                    for (n, p) in items {
                        let count = self.gs.player.inventory.potion_count(p);
                        out.push(format!(
                            "{} {} {}",
                            c(format!("[{}]", n), DARKGRAY),
                            pad_right(p.name(), 24),
                            if count > 0 {
                                c(format!("×{}", count), GREEN)
                            } else {
                                c("нет", DARKGRAY)
                            }
                        ));
                    }
                    out.push(dim("i N — применить"));
                }
            }
        } else {
            let outcome = battle.finished.clone().unwrap();
            match outcome {
                Outcome::Victory => out.push(bold(c("✦ ПОБЕДА!", GREEN))),
                Outcome::Defeat => out.push(bold(c("✖ ПОРАЖЕНИЕ", RED))),
                Outcome::Fled => out.push(bold(c("↩ Отступление", YELLOW))),
            }
            if let Some(rewards) = &battle.rewards {
                out.push(String::new());
                out.push(format!(
                    "{} {} монет   {} {} опыта",
                    c("Награда:", GRAY),
                    c(rewards.coins.to_string(), YELLOW),
                    c("", GRAY),
                    rewards.exp
                ));
                if !rewards.loot.is_empty() {
                    let loot: Vec<String> = rewards
                        .loot
                        .iter()
                        .map(|(r, n)| format!("{} {}", r.name(), n))
                        .collect();
                    out.push(format!("{} {}", c("Добыча:", GRAY), loot.join(", ")));
                }
                if let Some(rarity) = rewards.egg {
                    out.push(c(format!("Найдено яйцо: {}!", rarity.egg_name()), GOLD));
                }
            }
            out.push(String::new());
            out.push(c("Enter — вернуться на арену.", GRAY));
        }

        out.push(String::new());
        out.push(section("Журнал боя", width));
        let start = battle.log.len().saturating_sub(6);
        for line in &battle.log[start..] {
            out.push(format!("  {}", truncate_visible(line, width - 2)));
        }
        out
    }

    fn view_expeditions(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let now = now_secs();
        let mut out = Vec::new();
        out.push(section("Походы", width));
        if gs.expeditions.is_empty() {
            out.push(dim("Сейчас никто не в походе."));
        }
        for (i, exp) in gs.expeditions.iter().enumerate() {
            let kind = exp.kind();
            let names: Vec<String> = exp
                .members
                .iter()
                .filter_map(|id| gs.pet(*id))
                .map(|p| p.display_name().to_string())
                .collect();
            out.push(format!(
                "{} {} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                pad_right(&c(kind.name, kind.element.color()), 20),
                bar(exp.progress(now), 1.0, 12, CYAN),
                if exp.is_done(now) {
                    c("готово — забирайте", GREEN)
                } else {
                    format!("осталось {}", fmt_len(exp.time_left(now)))
                }
            ));
            out.push(format!(
                "     {} {}  {}",
                dim("состав:"),
                names.join(", "),
                dim(format!("длительность {}", fmt_len(exp.total_duration())))
            ));
        }

        out.push(String::new());
        out.push(section("Куда отправить", width));
        for (i, kind) in EXPEDITIONS.iter().enumerate() {
            out.push(format!(
                "{} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                pad_right(&c(kind.name, kind.element.color()), 22),
                dim(kind.desc)
            ));
        }
        out.push(String::new());
        out.push(section("Длительность", width));
        for (i, (_, _, label)) in EXPEDITION_DURATIONS.iter().enumerate() {
            out.push(format!(
                "{} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                pad_right(label, 10),
                dim(format!("награда ×{:.1}", EXPEDITION_DURATIONS[i].1))
            ));
        }
        out.push(String::new());
        out.push(section("Кого отправить", width));
        let busy = gs.pets_on_expedition();
        for (i, pet) in gs.pets.iter().enumerate() {
            let ready = !busy.contains(&pet.id) && pet.can_expedition().is_ok();
            out.push(format!(
                "{} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                pad_right(&c(pet.display_name(), pet.element().color()), 22),
                if ready {
                    dim(format!("ур.{} · {}", pet.level, pet.element().symbol()))
                } else if busy.contains(&pet.id) {
                    c("уже в походе", CYAN)
                } else {
                    c(pet.can_expedition().unwrap_err(), RED)
                }
            ));
        }
        out.push(String::new());
        out.push(c(
            "Отправка: n ВИД ДЛИТЕЛЬНОСТЬ ПИТОМЦЫ, например: n 1 2 1 3",
            GRAY,
        ));
        out
    }

    fn view_shop(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let now = now_secs();
        let mut out = Vec::new();
        out.push(format!(
            "{} {}   {} {}",
            c("Часовые товары обновятся через", GRAY),
            c(fmt_len(gs.shop.secs_to_hourly(now)), WHITE),
            c("дневные — через", GRAY),
            c(fmt_len(gs.shop.secs_to_daily(now)), WHITE)
        ));
        out.push(String::new());
        let tabs = format!(
            "{} {}   {} {}   {} {}",
            if self.shop_tab == ShopTab::Hourly {
                c("[h] часовые", GREEN)
            } else {
                dim("[h] часовые")
            },
            "",
            if self.shop_tab == ShopTab::Daily {
                c("[d] дневные", GREEN)
            } else {
                dim("[d] дневные")
            },
            "",
            if self.shop_tab == ShopTab::Sell {
                c("[s] продажа", GREEN)
            } else {
                dim("[s] продажа")
            },
            ""
        );
        out.push(tabs);

        match self.shop_tab {
            ShopTab::Hourly | ShopTab::Daily => {
                let (title, list) = if self.shop_tab == ShopTab::Hourly {
                    ("Часовые товары", &gs.shop.hourly)
                } else {
                    ("Дневные товары", &gs.shop.daily)
                };
                out.push(String::new());
                out.push(section(title, width));
                for (i, offer) in list.iter().enumerate() {
                    let affordable = gs.player.inventory.coins >= offer.price;
                    let sold_out = offer.stock == 0;
                    let color = if sold_out {
                        DARKGRAY
                    } else if affordable {
                        WHITE
                    } else {
                        GRAY
                    };
                    out.push(format!(
                        "{} {} {}",
                        c(format!("[{}]", i + 1), DARKGRAY),
                        pad_right(&c(&offer.name, color), 26),
                        if sold_out {
                            c("распродано", RED)
                        } else {
                            c(
                                format!("{} ¤", offer.price),
                                if affordable { YELLOW } else { RED },
                            )
                        }
                    ));
                    out.push(format!(
                        "     {} {}",
                        truncate_visible(&offer.desc, width - 8),
                        if offer.max_stock > 1 {
                            dim(format!("  в наличии: {}", offer.stock))
                        } else {
                            String::new()
                        }
                    ));
                }
            }
            ShopTab::Sell => {
                out.push(String::new());
                out.push(section("Скупка", width));
                let mut deals = String::new();
                for deal in gs.shop.sell_hourly.iter().chain(gs.shop.sell_daily.iter()) {
                    deals.push_str(&format!(
                        "{} ×{:.2} ({})  ",
                        c(deal.resource.name(), deal.resource.color()),
                        deal.mult,
                        dim(deal.note)
                    ));
                }
                out.push(deals);
                out.push(String::new());
                for (i, res) in Resource::ALL.iter().enumerate() {
                    let count = gs.player.inventory.count(*res);
                    let price = gs.shop.sell_price(*res);
                    out.push(format!(
                        "{} {} {} {}",
                        c(format!("[{}]", i + 1), DARKGRAY),
                        pad_right(&c(res.name(), res.color()), 16),
                        pad_right(&format!("{} {}", count, res.unit()), 14),
                        c(format!("по {} ¤", price), YELLOW)
                    ));
                }
                out.push(String::new());
                out.push(c("Продать: s N КОЛИЧЕСТВО, например: s 1 10", GRAY));
            }
        }
        out
    }

    fn view_incubator(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let now = now_secs();
        let mut out = Vec::new();
        out.push(section("Инкубатор", width));
        if gs.eggs.is_empty() {
            out.push(dim("Яиц нет."));
        }
        for (i, egg) in gs.eggs.iter().enumerate() {
            let ready = egg.is_ready(now);
            out.push(format!(
                "{} {} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                pad_right(&c(egg.title(), GOLD), 24),
                bar(egg.progress(now), 1.0, 14, CYAN),
                if ready {
                    c("готово!", GREEN)
                } else {
                    fmt_len(egg.time_left(now)).to_string()
                }
            ));
            out.push(format!(
                "     {}",
                dim(format!(
                    "редкость: {} · прогресс {:.0}%",
                    egg.rarity.name(),
                    egg.progress(now) * 100.0
                ))
            ));
        }
        out.push(String::new());
        out.push(format!(
            "{} {}/{}   {} {} эссенции",
            c("Мест:", GRAY),
            gs.eggs.len(),
            MAX_EGGS,
            c("Ускорителей:", GRAY),
            gs.player.inventory.potion_count(Potion::Incubator)
        ));
        out.push(String::new());
        out.push(section("Гача", width));
        out.push(format!(
            "{} {} ¤   {} {}",
            c("Гача-яйцо:", GRAY),
            c(GACHA_PRICE.to_string(), YELLOW),
            c("до гарантии редкого:", GRAY),
            c(format!("{} круток", gs.player.gacha.until_rare()), WHITE)
        ));
        out.push(dim(format!(
            "Всего круток: {} · до гарантии эпика: {}",
            gs.player.gacha.pulls,
            gs.player.gacha.until_epic()
        )));
        out.push(String::new());
        out.push(dim(
            "1-9 вылупить · u N ускорить (25 мин за 1 эликсир) · g крутить гачу · b назад",
        ));
        out
    }

    fn view_storage(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        out.push(section("Склад", width));
        for res in Resource::ALL {
            out.push(format!(
                "{} {} {}",
                c(res.glyph(), res.color()),
                pad_right(&c(res.name(), res.color()), 14),
                c(
                    format!("{} {}", gs.player.inventory.count(res), res.unit()),
                    WHITE
                )
            ));
        }
        out.push(String::new());
        out.push(section("Зелья", width));
        for p in Potion::ALL {
            let n = gs.player.inventory.potion_count(p);
            out.push(format!(
                "{} {} {}",
                c("◈", p.color()),
                pad_right(p.name(), 26),
                if n > 0 {
                    c(format!("×{}", n), WHITE)
                } else {
                    dim("нет")
                }
            ));
        }
        out.push(String::new());
        out.push(section("Реликвии", width));
        if gs.player.inventory.artifacts.is_empty() {
            out.push(dim("Пока ни одной. Ищите в руинах и у боссов."));
        } else {
            for id in &gs.player.inventory.artifacts {
                if let Some(a) = crate::data::artifact(id) {
                    let worn: Vec<String> = gs
                        .pets
                        .iter()
                        .filter(|p| p.artifact == Some(a.id))
                        .map(|p| p.display_name().to_string())
                        .collect();
                    out.push(format!(
                        "{} {} {}",
                        c("*", GOLD),
                        pad_right(a.name, 22),
                        dim(format!(
                            "{}{}",
                            artifact_bonus_line(a),
                            if worn.is_empty() {
                                String::new()
                            } else {
                                format!(" · надето: {}", worn.join(", "))
                            }
                        ))
                    ));
                }
            }
        }

        out.push(String::new());
        out.push(section("Игрушки", width));
        if gs.player.inventory.toys.is_empty() {
            out.push(dim("Пока нет ни одной игрушки."));
        } else {
            for id in &gs.player.inventory.toys {
                if let Some(t) = crate::data::toy(id) {
                    out.push(format!(
                        "{} {} {}",
                        c("❧", PINK),
                        pad_right(t.name, 26),
                        dim(t.desc)
                    ));
                }
            }
        }
        out.push(String::new());
        out.push(format!(
            "{} {} ¤",
            c("Примерная стоимость имущества:", GRAY),
            c(gs.player.inventory.net_worth().to_string(), YELLOW)
        ));
        out
    }

    fn view_help(&self, width: usize) -> Vec<String> {
        let mut out = Vec::new();
        out.push(section("Как играть", width));
        for line in [
            "Цель: вырастить коллекцию питомцев, собрать отряды и пройти все зоны.",
            "",
            "1. Яйца. Яйцо высиживается в реальном времени. Готовое яйцо вылупляется",
            "   в питомца: вид и характеристики определяются случаем — это гача.",
            "2. Уход. Сытость, жажда, настроение, чистота и бодрость падают по часам.",
            "   Запущенный питомец болеет, злится и может уйти в эволюцию ненависти.",
            "3. Отряд. До трёх питомцев. В бою действует один, остальные ждут смены.",
            "4. Бои. Ресурсы и опыт — на boost способностей и уровни.",
            "5. Походы. Еда, вода, травы, руда, кристаллы, а иногда яйца и зелья.",
            "6. Эволюции. Их пять стадий: яйцо → младенец → подросток →",
            "   в рассвете сил → прайм-форма. Каждая даёт новый приём.",
            "7. Ненависть. Если плохо заботиться и наказывать питомца, он уйдёт в",
            "   тёмную ветку: другие имена, приёмы и добыча, но своеволие в бою.",
            "8. Магазин. Часовые и дневные товары, а также скупка ресурсов.",
            "   Цены на скупку тоже меняются каждый час и день.",
            "9. Реликвии. Редкие находки из руин и трофеи боссов. Надеваются на",
            "   питомца (по одной), дают проценты к характеристикам и криту.",
            "   Это и есть билдостроение: стихия + приёмы + реликвия + отряд.",
            "",
            "Управление: цифры — выбор, буквы — действия, Enter — отправить.",
            "Сочетание клавиш на каждом экране написано снизу.",
            "Игра сохраняется автоматически после каждой команды.",
            "Походы и высиживание яиц идут по реальному времени, даже когда",
            "игра закрыта: возвращайтесь за наградой позже.",
            "Питомец, которого долго не кормят и обижают, уйдёт в тёмную",
            "ветку эволюции и станет сильнее, но непослушным.",
        ] {
            out.push(if line.is_empty() {
                String::new()
            } else {
                truncate_visible(line, width)
            });
        }
        out
    }

    // ---------------------------------------------------------- команды ---

    pub fn handle(&mut self, input: &str) {
        let line = input.trim();
        let tokens: Vec<String> = line.split_whitespace().map(|s| s.to_lowercase()).collect();
        if self.screen == Screen::Battle {
            self.handle_battle(&tokens);
            return;
        }
        self.message = None;
        if tokens.is_empty() {
            return;
        }
        let cmd = tokens[0].as_str();
        if cmd == "q" && self.screen == Screen::Main {
            self.running = false;
            return;
        }
        if cmd == "m" {
            self.screen = Screen::Main;
            return;
        }
        if cmd == "?" {
            self.screen = Screen::Help;
            return;
        }
        match self.screen.clone() {
            Screen::Main => self.handle_main(cmd, &tokens),
            Screen::Pets => self.handle_pets(cmd, &tokens),
            Screen::PetDetail(id) => self.handle_pet_detail(id, cmd, &tokens),
            Screen::Squad => self.handle_squad(cmd, &tokens),
            Screen::Zones => self.handle_zones(cmd, &tokens),
            Screen::Expeditions => self.handle_expeditions(cmd, &tokens),
            Screen::Shop => self.handle_shop(cmd, &tokens),
            Screen::Incubator => self.handle_incubator(cmd, &tokens),
            Screen::Storage => self.handle_storage(cmd, &tokens),
            Screen::Battle => {}
            Screen::Help => {
                if cmd == "b" {
                    self.screen = Screen::Main;
                }
            }
        }
    }

    fn handle_main(&mut self, cmd: &str, _tokens: &[String]) {
        match cmd {
            "1" => self.screen = Screen::Pets,
            "2" => self.screen = Screen::Squad,
            "3" => self.screen = Screen::Zones,
            "4" => self.screen = Screen::Expeditions,
            "5" => {
                self.screen = Screen::Shop;
                self.shop_tab = ShopTab::Hourly;
            }
            "6" => self.screen = Screen::Incubator,
            "7" => self.screen = Screen::Storage,
            "8" => self.screen = Screen::Help,
            "b" | "" => {}
            _ => self.err("Неизвестная команда. Нажмите 8 для помощи.".to_string()),
        }
    }

    fn handle_pets(&mut self, cmd: &str, _tokens: &[String]) {
        match cmd {
            "b" => self.screen = Screen::Main,
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    if let Some(pet) = self.gs.pets.get(n.saturating_sub(1)) {
                        self.screen = Screen::PetDetail(pet.id);
                    } else {
                        self.err("Нет питомца с таким номером.".to_string());
                    }
                } else {
                    self.err("Введите номер питомца или b для возврата.".to_string());
                }
            }
        }
    }

    fn handle_pet_detail(&mut self, pet_id: u64, cmd: &str, tokens: &[String]) {
        if self.gs.pet(pet_id).is_none() {
            self.screen = Screen::Pets;
            return;
        }
        match cmd {
            "b" | "z" => self.screen = Screen::Pets,
            "f" => {
                let r = self.gs.feed(pet_id);
                self.report(r)
            }
            "w" => {
                let r = self.gs.water(pet_id);
                self.report(r)
            }
            "p" => {
                let r = self.gs.play(pet_id);
                self.report(r)
            }
            "t" => {
                let r = self.gs.pat(pet_id);
                self.report(r)
            }
            "m" => {
                let r = self.gs.wash(pet_id);
                self.report(r)
            }
            "s" => {
                let r = self.gs.toggle_sleep(pet_id);
                self.report(r)
            }
            "c" => {
                let r = self.gs.scold(pet_id);
                self.report(r)
            }
            "e" => {
                let r = self.gs.evolve_pet(pet_id);
                self.report(r)
            }
            "g" => {
                let r = self.gs.train(pet_id);
                self.report(r)
            }
            "r" => {
                let name = tokens[1..].join(" ");
                if name.is_empty() {
                    self.err("Использование: r НовоеИмя".to_string());
                } else {
                    {
                        let r = self.gs.rename_pet(pet_id, &name);
                        self.report(r)
                    };
                }
            }
            "y" => {
                let toys = self.gs.player.inventory.toys.clone();
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if n == 0 || n > toys.len() {
                    self.err(format!("Использование: y НОМЕР (игрушек: {})", toys.len()));
                } else {
                    let id = toys[n - 1].clone();
                    {
                        let r = self.gs.give_toy(pet_id, &id);
                        self.report(r)
                    };
                }
            }
            "k" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(usize::MAX);
                if n == usize::MAX {
                    self.err("Использование: k НОМЕР (0 — снять)".to_string());
                } else if n == 0 {
                    {
                        let r = self.gs.unequip_artifact(pet_id);
                        self.report(r)
                    }
                } else {
                    let owned = self.gs.player.inventory.artifacts.clone();
                    if n > owned.len() {
                        self.err("Нет такой реликвии.".to_string());
                    } else {
                        let id = owned[n - 1].clone();
                        {
                            let r = self.gs.equip_artifact(pet_id, &id);
                            self.report(r)
                        }
                    }
                }
            }
            "u" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if n == 0 {
                    self.err("Использование: u НОМЕР_ПРИЁМА".to_string());
                } else {
                    {
                        let r = self.gs.upgrade_ability(pet_id, n - 1);
                        self.report(r)
                    };
                }
            }
            "i" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                let available = pet_potions(&self.gs);
                if n == 0 || n > available.len() {
                    self.err("Использование: i НОМЕР_ЗЕЛЬЯ".to_string());
                } else {
                    {
                        let r = self.gs.use_potion_on(pet_id, available[n - 1]);
                        self.report(r)
                    };
                }
            }
            _ => self.err("Неизвестная команда. ? — помощь.".to_string()),
        }
    }

    fn handle_squad(&mut self, cmd: &str, tokens: &[String]) {
        match cmd {
            "b" => self.screen = Screen::Main,
            "a" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if n == 0 {
                    self.err("Использование: a НОМЕР_ОТРЯДА".to_string());
                } else {
                    {
                        let r = self.gs.set_active_squad(n - 1);
                        self.report(r)
                    };
                }
            }
            "c" => {
                let name = tokens[1..].join(" ");
                {
                    let r = self.gs.create_squad(&name);
                    self.report(r)
                };
            }
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    let idx = n.saturating_sub(1);
                    let ids: Vec<u64> = self.gs.pets.iter().map(|p| p.id).collect();
                    if let Some(id) = ids.get(idx) {
                        let in_squad = self.gs.squad_ids().contains(id);
                        if in_squad {
                            {
                                let r = self.gs.squad_remove(*id);
                                self.report(r)
                            };
                        } else {
                            {
                                let r = self.gs.squad_add(*id);
                                self.report(r)
                            };
                        }
                    } else {
                        self.err("Нет питомца с таким номером.".to_string());
                    }
                } else {
                    self.err("Введите номер питомца, a N, c имя или b.".to_string());
                }
            }
        }
    }

    fn handle_zones(&mut self, cmd: &str, tokens: &[String]) {
        match cmd {
            "w" => {
                if let Some(n) = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .and_then(|v| v.checked_sub(1))
                {
                    self.start_battle(n, true);
                } else {
                    self.err("Использование: w НОМЕР_ЗОНЫ".to_string());
                }
            }
            "b" => self.screen = Screen::Main,
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    match n.checked_sub(1) {
                        Some(z) => self.start_battle(z, false),
                        None => self.err("Нет такой зоны.".to_string()),
                    }
                } else {
                    self.err("Введите номер зоны, b N для босса или b назад.".to_string());
                }
            }
        }
    }

    fn start_battle(&mut self, zone_idx: usize, boss: bool) {
        if zone_idx >= ZONES.len() {
            self.err("Нет такой зоны.".to_string());
            return;
        }
        match self.gs.start_battle(zone_idx, boss, now_secs()) {
            Ok(_) => {
                self.screen = Screen::Battle;
                self.battle_menu = BattleMenu::Abilities;
                self.message = None;
            }
            Err(e) => self.err(e),
        }
    }

    fn handle_battle(&mut self, tokens: &[String]) {
        if tokens.is_empty() {
            // Enter после боя — выйти
            if self
                .gs
                .battle
                .as_ref()
                .map(|b| b.finished.is_some())
                .unwrap_or(false)
            {
                self.gs.close_battle();
                self.screen = Screen::Zones;
                self.message = None;
            }
            return;
        }
        let cmd = tokens[0].as_str();
        let finished = self
            .gs
            .battle
            .as_ref()
            .map(|b| b.finished.is_some())
            .unwrap_or(false);
        if finished {
            self.gs.close_battle();
            self.screen = Screen::Zones;
            return;
        }
        if cmd == "b" || cmd == "m" {
            self.err("Из боя нельзя выйти через меню — используйте f (бежать).".to_string());
            return;
        }
        match cmd {
            "f" => {
                {
                    let r = self.gs.battle_flee();
                    self.report_unit(r)
                };
            }
            "s" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if n == 0 {
                    self.battle_menu = BattleMenu::Switch;
                    self.message = None;
                } else {
                    {
                        let r = self.gs.battle_switch(n - 1);
                        self.report_unit(r)
                    };
                }
            }
            "i" | "e" => {
                self.battle_menu = BattleMenu::Items;
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if n == 0 {
                    self.message = None;
                } else {
                    let potion = match n {
                        1 => Potion::Medkit,
                        2 => Potion::Vigor,
                        3 => Potion::Tonic,
                        _ => {
                            self.err("Нет такого зелья.".to_string());
                            return;
                        }
                    };
                    {
                        let r = self.gs.battle_potion(potion);
                        self.report_unit(r)
                    };
                }
            }
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    let pos = n.saturating_sub(1);
                    let instance_idx = self
                        .gs
                        .battle
                        .as_ref()
                        .and_then(|b| b.available_abilities().get(pos).map(|(i, _, _)| *i));
                    match instance_idx {
                        Some(idx) => {
                            let r = self.gs.battle_ability(idx);
                            self.report_unit(r)
                        }
                        None => self.err("Нет такого приёма.".to_string()),
                    }
                } else {
                    self.err("1-4 приём · s смена · i зелья · f бежать".to_string());
                }
            }
        }
    }

    fn handle_expeditions(&mut self, cmd: &str, tokens: &[String]) {
        match cmd {
            "b" => self.screen = Screen::Main,
            "n" => {
                if tokens.len() < 4 {
                    self.err("Использование: n ВИД ДЛИТ ПИТОМЦЫ (например: n 1 2 1 3)".to_string());
                    return;
                }
                let kind = tokens[1]
                    .parse::<usize>()
                    .ok()
                    .and_then(|v| v.checked_sub(1));
                let dur = tokens[2]
                    .parse::<usize>()
                    .ok()
                    .and_then(|v| v.checked_sub(1));
                let (Some(kind), Some(dur)) = (kind, dur) else {
                    self.err("Номера вида и длительности должны быть числами.".to_string());
                    return;
                };
                let mut members = Vec::new();
                for t in &tokens[3..] {
                    if let Ok(n) = t.parse::<usize>() {
                        if let Some(pet) = self.gs.pets.get(n.saturating_sub(1)) {
                            members.push(pet.id);
                        }
                    }
                }
                if members.is_empty() {
                    self.err("Не указан ни один питомец.".to_string());
                    return;
                }
                {
                    let r = self.gs.start_expedition(kind, dur, members, now_secs());
                    self.report(r)
                }
            }
            "c" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if let Some(exp) = self.gs.expeditions.get(n.saturating_sub(1)) {
                    let id = exp.id;
                    {
                        let r = self.gs.cancel_expedition(id);
                        self.report(r)
                    };
                } else {
                    self.err("Нет такого похода.".to_string());
                }
            }
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    if let Some(exp) = self.gs.expeditions.get(n.saturating_sub(1)) {
                        let id = exp.id;
                        {
                            let r = self.gs.claim_expedition(id, now_secs());
                            self.report(r)
                        }
                    } else {
                        self.err("Нет такого похода.".to_string());
                    }
                } else {
                    self.err("n ВИД ДЛИТ ПИТОМЦЫ · 1-9 забрать · c N отменить".to_string());
                }
            }
        }
    }

    fn handle_shop(&mut self, cmd: &str, tokens: &[String]) {
        match cmd {
            "b" => self.screen = Screen::Main,
            "h" => self.shop_tab = ShopTab::Hourly,
            "d" => self.shop_tab = ShopTab::Daily,
            "s" if tokens.len() == 1 => self.shop_tab = ShopTab::Sell,
            "s" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                let amount = tokens
                    .get(2)
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(0);
                if n == 0 || amount == 0 || n > Resource::ALL.len() {
                    self.err(
                        "Использование: s НОМЕР КОЛИЧЕСТВО (номера ресурсов — на экране)"
                            .to_string(),
                    );
                } else {
                    let res = Resource::ALL[n - 1];
                    {
                        let r = self.gs.shop_sell(res, amount, now_secs());
                        self.report(r)
                    }
                }
            }
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    if self.shop_tab == ShopTab::Sell {
                        self.err("Для продажи используйте s НОМЕР КОЛИЧЕСТВО.".to_string());
                        return;
                    }
                    let hourly = self.shop_tab == ShopTab::Hourly;
                    {
                        let r = self.gs.shop_buy(hourly, n.saturating_sub(1), now_secs());
                        self.report(r)
                    }
                } else {
                    self.err("1-9 купить · h часовые · d дневные · s N КОЛ продать".to_string());
                }
            }
        }
    }

    fn handle_incubator(&mut self, cmd: &str, tokens: &[String]) {
        match cmd {
            "b" => self.screen = Screen::Main,
            "g" => {
                let r = self.gs.buy_gacha(now_secs());
                self.report(r)
            }
            "u" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if let Some(egg) = self.gs.eggs.get(n.saturating_sub(1)) {
                    let id = egg.id;
                    {
                        let r = self.gs.incubate_egg(id);
                        self.report(r)
                    };
                } else {
                    self.err("Нет такого яйца.".to_string());
                }
            }
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    if let Some(egg) = self.gs.eggs.get(n.saturating_sub(1)) {
                        let id = egg.id;
                        let now = now_secs();
                        {
                            let r = self.gs.hatch_egg(id, now);
                            self.report(r)
                        };
                    } else {
                        self.err("Нет такого яйца.".to_string());
                    }
                } else {
                    self.err("1-9 вылупить · u N ускорить · g гача · b назад".to_string());
                }
            }
        }
    }

    fn handle_storage(&mut self, cmd: &str, _tokens: &[String]) {
        if cmd == "b" {
            self.screen = Screen::Main;
        }
    }

    // ------------------------------------------------------------ helpers ---

    fn report(&mut self, result: Result<String, String>) {
        match result {
            Ok(msg) => self.message = Some((msg, false)),
            Err(err) => self.message = Some((err, true)),
        }
    }

    fn report_unit(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => self.message = None,
            Err(err) => self.message = Some((err, true)),
        }
    }

    fn err(&mut self, msg: String) {
        self.message = Some((msg, true));
    }

    /// Демонстрационные кадры для README и `--demo`.
    pub fn demo_frames(gs: &GameState) -> Vec<(String, String)> {
        let mut frames = Vec::new();
        let mut app = App::new(gs.clone(), PathBuf::from("demo.save"));
        app.autosave = false;
        app.clear_screen = false;
        app.screen = Screen::Main;
        frames.push(("Главный экран".to_string(), app.render()));
        if !gs.pets.is_empty() {
            for (n, pet) in gs.pets.iter().take(3).enumerate() {
                app.screen = Screen::PetDetail(pet.id);
                frames.push((format!("Карточка питомца {}", n + 1), app.render()));
            }
            app.screen = Screen::Pets;
            frames.push(("Список питомцев".to_string(), app.render()));
            app.screen = Screen::Squad;
            frames.push(("Отряды".to_string(), app.render()));
            app.screen = Screen::Zones;
            frames.push(("Арена".to_string(), app.render()));
            app.screen = Screen::Shop;
            frames.push(("Магазин".to_string(), app.render()));
            app.screen = Screen::Expeditions;
            frames.push(("Походы".to_string(), app.render()));
            app.screen = Screen::Incubator;
            frames.push(("Инкубатор".to_string(), app.render()));
        }
        frames
    }
}

fn section(title: &str, width: usize) -> String {
    let label = format!(" {} ", title);
    let used = crate::ui::fmt::visible_len(&label);
    let fill = width.saturating_sub(used + 2);
    format!(
        "{}{}{}",
        c("┄┄", DARKGRAY),
        c(&label, CYAN),
        c("┄".repeat(fill), DARKGRAY)
    )
}

fn columns(left: &[String], right: &[String], left_width: usize) -> Vec<String> {
    let rows = left.len().max(right.len());
    let mut out = Vec::with_capacity(rows);
    for i in 0..rows {
        let l = left.get(i).cloned().unwrap_or_default();
        let r = right.get(i).cloned().unwrap_or_default();
        out.push(format!("{} {}", pad_right(&l, left_width), r));
    }
    out
}

fn green(v: i32) -> String {
    c(v.to_string(), GREEN)
}
fn orange(v: i32) -> String {
    c(v.to_string(), ORANGE)
}
fn cyan(v: i32) -> String {
    c(v.to_string(), CYAN)
}

/// Зелья, которые можно применить к питомцу (номер в интерфейсе = позиция здесь).
fn pet_potions(gs: &GameState) -> Vec<Potion> {
    Potion::ALL
        .iter()
        .copied()
        .filter(|p| gs.player.inventory.potion_count(*p) > 0 && *p != Potion::Incubator)
        .collect()
}

/// Строка бонусов реликвии: «АТК +14%, СКР +6%».
fn artifact_bonus_line(art: &crate::data::Artifact) -> String {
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

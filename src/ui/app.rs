//! Интерактивный терминальный интерфейс.
//!
//! Каждый экран — это чистый «кадр» текста, который печатается заново после
//! каждой команды. Ввод строковый, поэтому игра одинаково работает в любом
//! терминале, в том числе через ssh и в pipeclean-режиме для автотестов.

use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use crate::battle::{BattleKind, Outcome};
use crate::data::food::{FoodCategory, DISHES, FOODS};
use crate::data::items::{Potion, Resource, EXPEDITIONS, EXPEDITION_DURATIONS};
use crate::data::regions::{terrain_name, Region, REGIONS};
use crate::data::ZONES;
use crate::events::EVENTS;
use crate::game::{GameState, MAX_EGGS, MAX_PETS, SQUAD_MAX};
use crate::pet::{exp_needed, stage_name, MAX_LEVEL};
use crate::save::save_game;
use crate::time::{fmt_len, now_secs};
use crate::ui::art;
use crate::ui::fmt::{
    LAVENDER,
    bar, bold, c, center, dim, frame, pad_left, pad_right, plural, split_line, strip_ansi,
    truncate_visible, wrap, BLUE, CYAN, DARKGRAY, GOLD, GRAY, GREEN, MAGENTA, ORANGE, PINK, RED,
    WHITE, YELLOW,
};
use crate::ui::tui::{self, Key, Terminal};

/// Экран игры. Вкладок стало меньше: родственные экраны собраны в разделы,
/// а внутри раздела переключаются подвкладки (`Tab`/`←`/`→`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Main,
    /// Питомцы: список → карточка → кормление.
    Pets,
    PetDetail(u64),
    Feed(u64),
    Squad,
    /// Мир: карта регионов → арена зоны → походы.
    World,
    Zones,
    Expeditions,
    /// Далёкий поход: дорога с развилками и снаряжением.
    Trek,
    Battle,
    /// Хозяйство: склад → кухня → инкубатор.
    Home,
    Storage,
    Kitchen,
    Incubator,
    /// Рынок и алтарь живут отдельными вкладками раздела «Дела».
    Deals,
    Shop,
    Altar,
    Branch(u64),
    /// Почта и хроника.
    Mail,
    Chronicle,
    Help,
}

impl Screen {
    /// Раздел, к которому относится экран.
    pub fn section(&self) -> Section {
        match self {
            Screen::Main | Screen::Help => Section::None,
            Screen::Pets | Screen::PetDetail(_) | Screen::Feed(_) => Section::Pets,
            Screen::Squad => Section::Squad,
            Screen::World | Screen::Zones | Screen::Expeditions | Screen::Trek | Screen::Battle => {
                Section::World
            }
            Screen::Home | Screen::Storage | Screen::Kitchen | Screen::Incubator => Section::Home,
            Screen::Deals | Screen::Shop | Screen::Altar | Screen::Branch(_) => Section::Deals,
            Screen::Mail | Screen::Chronicle => Section::Post,
        }
    }

    /// Вкладки раздела в порядке обхода.
    pub fn tabs(section: Section) -> &'static [Tab] {
        match section {
            Section::None => &[],
            Section::Pets => &[Tab::Roster, Tab::Squad],
            Section::Squad => &[Tab::Roster, Tab::Squad],
            Section::World => &[Tab::Map, Tab::Arena, Tab::Trips, Tab::Trek],
            Section::Home => &[Tab::Stock, Tab::Kitchen, Tab::Nursery],
            Section::Deals => &[Tab::Market, Tab::Altar],
            Section::Post => &[Tab::Letters, Tab::Chronicle],
        }
    }

    /// Активная подвкладка.
    pub fn tab(&self) -> Tab {
        match self {
            Screen::Pets | Screen::PetDetail(_) | Screen::Feed(_) => Tab::Roster,
            Screen::Squad => Tab::Squad,
            Screen::World => Tab::Map,
            Screen::Zones => Tab::Arena,
            Screen::Expeditions => Tab::Trips,
            Screen::Trek => Tab::Trek,
            Screen::Battle => Tab::Arena,
            Screen::Home | Screen::Storage => Tab::Stock,
            Screen::Kitchen => Tab::Kitchen,
            Screen::Incubator => Tab::Nursery,
            Screen::Deals | Screen::Shop => Tab::Market,
            Screen::Altar | Screen::Branch(_) => Tab::Altar,
            Screen::Mail => Tab::Letters,
            Screen::Chronicle => Tab::Chronicle,
            _ => Tab::Roster,
        }
    }

    /// Перейти на подвкладку раздела.
    pub fn go(tab: Tab) -> Screen {
        match tab {
            Tab::Roster => Screen::Pets,
            Tab::Squad => Screen::Squad,
            Tab::Map => Screen::World,
            Tab::Arena => Screen::Zones,
            Tab::Trips => Screen::Expeditions,
            Tab::Trek => Screen::Trek,
            Tab::Stock => Screen::Storage,
            Tab::Kitchen => Screen::Kitchen,
            Tab::Nursery => Screen::Incubator,
            Tab::Market => Screen::Shop,
            Tab::Altar => Screen::Altar,
            Tab::Letters => Screen::Mail,
            Tab::Chronicle => Screen::Chronicle,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    None,
    Pets,
    Squad,
    World,
    Home,
    Deals,
    Post,
}

impl Section {
    pub fn name(self) -> &'static str {
        match self {
            Section::None => "",
            Section::Pets => "Питомцы",
            Section::Squad => "Отряд",
            Section::World => "Мир",
            Section::Home => "Хозяйство",
            Section::Deals => "Дела",
            Section::Post => "Почта",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Roster,
    Squad,
    Map,
    Arena,
    Trips,
    Stock,
    Kitchen,
    Nursery,
    Market,
    Altar,
    Trek,
    Letters,
    Chronicle,
}

impl Tab {
    pub fn name(self) -> &'static str {
        match self {
            Tab::Roster => "Список",
            Tab::Squad => "Отряд",
            Tab::Map => "Карта",
            Tab::Arena => "Арена",
            Tab::Trips => "Походы",
            Tab::Stock => "Склад",
            Tab::Kitchen => "Кухня",
            Tab::Nursery => "Инкубатор",
            Tab::Market => "Рынок",
            Tab::Altar => "Алтарь",
            Tab::Trek => "Далёкий",
            Tab::Letters => "Письма",
            Tab::Chronicle => "Хроника",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleMenu {
    Abilities,
    Switch,
    Items,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopTab {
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
    pub battle_menu: BattleMenu,
    pub shop_tab: ShopTab,
    /// Режим «зум» на карточке питомца.
    pub zoom: bool,
    /// Кадр анимации: мигание, покачивание, вспышки.
    pub anim_frame: u64,
    /// Вспышка после удара в бою.
    pub flash: u8,
    /// Первый питомец, выбранный в алтаре для скрещивания.
    pub breed_a: Option<u64>,
    /// Включён ли интерактивный режим с мышью.
    pub tui: bool,
    /// Буфер ввода для команд с аргументами.
    pub input: String,
    /// Режим набора команды.
    pub input_mode: bool,
    /// Смещение окна по длинным экранам.
    pub scroll: usize,
    /// Кликабельные области последнего кадра.
    pub last_hotspots: Vec<Hotspot>,
    /// Всплывающий баннер анимации: (текст, оставшиеся кадры).
    pub banner: Option<(String, u8)>,
    /// Выбранная земля на карте мира.
    pub zone_cursor: usize,
    /// Высота терминала в последнем кадре (для пересчёта зон клика).
    pub last_rows: usize,
    /// Ширина терминала в последнем кадре. Клики обязаны считаться по той же
    /// ширине, что и нарисованный кадр, иначе метки съезжают на чужие кнопки.
    pub last_cols: usize,
    /// Откуда открыли справку — туда и вернёмся по Esc.
    pub help_from: Option<Screen>,
    /// Курсор по списку питомцев (походы, склад).
    pub pet_cursor: usize,
    /// Шаг сборки похода: маршрут → длительность → состав.
    pub trip_step: TripStep,
    pub trip_route: usize,
    pub trip_dur: usize,
    pub trip_members: Vec<u64>,
    /// Сколько колонок занимает окошко хроники сбоку (0 — окна нет).
    pub chronicle_w: usize,
    /// Курсор по маршрутам далёких походов.
    pub trek_cursor: usize,
    /// Какое письмо открыто в почте (None — список).
    pub mail_open: Option<u64>,
    /// Курсор выбора варианта ответа на письмо.
    pub mail_reply: usize,
}

/// Три шага сборки похода. Экран ведёт по ним по очереди, чтобы новичку
/// не приходилось помнить синтаксис одной длинной команды.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TripStep {
    Route,
    Duration,
    Pets,
}

/// Кликабельная область кадра.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hotspot {
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub cmd: String,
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
            zoom: false,
            anim_frame: 0,
            flash: 0,
            breed_a: None,
            tui: false,
            input: String::new(),
            input_mode: false,
            scroll: 0,
            last_hotspots: Vec::new(),
            banner: None,
            zone_cursor: 0,
            last_rows: 24,
            last_cols: 84,
            help_from: None,
            pet_cursor: 0,
            chronicle_w: 0,
            trek_cursor: 0,
            mail_open: None,
            mail_reply: 0,
            trip_step: TripStep::Route,
            trip_route: 0,
            trip_dur: 1,
            trip_members: Vec::new(),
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
        self.render_at(crate::ui::fmt::width())
    }

    /// Кадр под заданную ширину — без оглядки на переменные окружения.
    ///
    /// Нужен тестам и примерам: ширину диктует вызывающий, а не `COLUMNS`,
    /// иначе проверить вёрстку на «чужом» окне невозможно.
    pub fn render_at(&self, width: usize) -> String {
        let width = width.max(20);
        let mut out: Vec<String> = Vec::new();
        out.push(self.header(width));
        if let Some(tabs) = self.tabstrip(width) {
            out.push(tabs);
        }
        out.extend(self.event_banner(width));
        // Окошко хроники справа на всю высоту: показываем его только там,
        // где есть свободное место — на узком терминале оно мешало бы работе.
        let side = self.chronicle_w > 0
            && width >= self.chronicle_w + 74
            && !matches!(self.screen, Screen::Battle | Screen::Help);
        let main_w = if side {
            width.saturating_sub(self.chronicle_w + 1)
        } else {
            width
        };
        // строка-компас: на любом экране видно, что делать дальше
        if !matches!(self.screen, Screen::Main | Screen::Battle | Screen::Help) {
            out.push(truncate_visible(
                &format!("{} {}", c("◇ Сейчас:", GOLD), self.gs.next_goal_hint()),
                width,
            ));
        }
        let mut body = self.body(main_w);
        if side {
            let col = self.chronicle_column(self.chronicle_w, body.len().max(12));
            body = side_by_side(&body, &col, main_w);
        }
        out.extend(body);
        if let Some((msg, is_err)) = &self.message {
            out.push(String::new());
            let prefix = if *is_err { "✖ " } else { "✔ " };
            for line in msg.lines() {
                out.extend(wrap(line, width - 3, &format!("{}{}", prefix, "")));
            }
        }
        out.push(String::new());
        out.push(self.footer(width));
        // гарантия: ни одна строка не вылезает за экран;
        // многострочные блоки (шапка, подсказки) режем построчно
        let mut lines = Vec::new();
        for chunk in out {
            for line in chunk.split('\n') {
                lines.push(truncate_visible(line, width));
            }
        }
        lines.join("\n")
    }

    fn header(&self, width: usize) -> String {
        let inv = &self.gs.player.inventory;
        let left = format!(
            "{} {} · {}",
            c("✦ PETWORLD", GOLD),
            dim(format!("v{}", env!("CARGO_PKG_VERSION"))),
            c(&self.gs.player.name, WHITE)
        );
        let right = if width >= 72 {
            format!(
                "{} {}  {} {}  {} {}  {} {}",
                c("¤", YELLOW),
                c(inv.coins.to_string(), YELLOW),
                c("продукты", GRAY),
                inv.total_food(),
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

    /// Полоса подвкладок текущего раздела. Активная выделена ярко,
    /// остальные приглушены — так видно, где вы и куда можно перейти.
    fn tabstrip(&self, width: usize) -> Option<String> {
        let section = self.screen.section();
        if section == Section::None {
            return None;
        }
        let tabs = Screen::tabs(section);
        if tabs.len() < 2 {
            return None;
        }
        let active = self.screen.tab();
        let mut parts: Vec<String> = Vec::new();
        parts.push(c(section.name(), DARKGRAY));
        for tab in tabs {
            if *tab == active {
                parts.push(c(format!("▓ {} ▓", tab.name()), GOLD));
            } else {
                parts.push(c(format!("· {} ·", tab.name()), DARKGRAY));
            }
        }
        let line = parts.join(" ");
        Some(truncate_visible(&line, width))
    }

    fn footer(&self, width: usize) -> String {
        // Подсказки перечислены по одной и упаковываются в строки по ширине
        // окна. Раньше каждая подсказка была одной длинной строкой и на узком
        // терминале просто обрезалась — новичок не видел половины клавиш.
        let hints: Vec<&str> = match &self.screen {
            Screen::Main => vec![
                "1 питомцы",
                "2 отряд",
                "3 мир",
                "4 походы",
                "5 рынок",
                "6 хозяйство",
                "7 алтарь",
                "8 склад",
                "9 помощь",
                "p почта",
                "h хроника",
                "← → подвкладки",
                "q выход",
            ],
            Screen::Pets => vec!["цифры 1-9 — выбрать", "← → подвкладки", "Esc назад"],
            Screen::PetDetail(_) => vec![
                "f кормить",
                "w поить",
                "p играть",
                "t погладить",
                "m помыть",
                "s сон",
                "g тренировка",
                "y игрушка",
                "u приём",
                "k реликвия",
                "e эволюция",
                "r имя",
                "c наказать",
                "i зелье",
                "d блюдо",
                "z зум",
                "Esc назад",
            ],
            Screen::Squad => vec![
                "цифры — вкл/выкл",
                "a отряд",
                "c имя",
                "← → подвкладки",
                "Esc назад",
            ],
            Screen::World => vec![
                "↑ ↓ выбрать землю",
                "Enter — арена региона",
                "← → подвкладки",
                "Esc назад",
            ],
            Screen::Zones => vec![
                "1-9 — бой (босс выходит сам)",
                "← → подвкладки",
                "Esc назад",
            ],
            Screen::Battle => {
                if self
                    .gs
                    .battle
                    .as_ref()
                    .map(|b| b.finished.is_some())
                    .unwrap_or(false)
                {
                    vec!["Enter — закончить бой"]
                } else {
                    vec!["1-4 приём", "s смена", "i зелье", "f бежать"]
                }
            }
            Screen::Expeditions => match self.trip_step {
                TripStep::Route => vec![
                    "1-6 или ↑ ↓ — маршрут",
                    "Enter — дальше",
                    "Esc назад",
                ],
                TripStep::Duration => {
                    vec!["1-3 или ↑ ↓ — длительность", "Enter — дальше", "Esc назад"]
                }
                TripStep::Pets => vec![
                    "↑ ↓ выбрать",
                    "Пробел или цифра — отметить",
                    "Enter — отправить",
                    "Esc назад",
                ],
            },
            Screen::Home => vec![
                "1 склад",
                "2 кухня",
                "3 инкубатор",
                "← → подвкладки",
                "Esc назад",
            ],
            Screen::Storage => vec!["← → подвкладки", "9 — помощь", "Esc назад"],
            Screen::Kitchen => vec!["c N или клик по блюду — приготовить", "Esc назад"],
            Screen::Incubator => vec![
                "1-9 вылупить",
                "u ускорить",
                "← → подвкладки",
                "Esc назад",
            ],
            Screen::Shop => vec![
                "1-9 купить",
                "h часовые",
                "d дневные",
                "s продажа",
                "Esc назад",
            ],
            Screen::Deals => vec!["1 рынок", "2 алтарь", "← → подвкладки", "Esc назад"],
            Screen::Trek => {
                if self.gs.treks.is_empty() {
                    vec![
                        "↑ ↓ маршрут",
                        "Enter или цифра — в путь",
                        "← → подвкладки",
                        "Esc назад",
                    ]
                } else {
                    vec![
                        "1-3 выбор тропы",
                        "Enter — дальше",
                        "x — сойти с дороги",
                        "Esc назад",
                    ]
                }
            }
            Screen::Mail => {
                if self.mail_open.is_some() {
                    vec!["1-3 ответ", "d выбросить разобранные", "Esc к списку"]
                } else {
                    vec![
                        "1-9 открыть письмо",
                        "d выбросить разобранные",
                        "← → подвкладки",
                        "Esc назад",
                    ]
                }
            }
            Screen::Chronicle => vec!["↑ ↓ прокрутка", "← → подвкладки", "Esc назад"],
            Screen::Feed(_) => vec!["цифра — покормить", "Esc назад"],
            Screen::Altar => vec![
                "b A B — скрестить",
                "r ритуал",
                "цифры — выбрать",
                "Esc назад",
            ],
            Screen::Branch(_) => vec!["1-3 выбрать стихию", "Esc отмена"],
            Screen::Help => vec!["Esc назад"],
        };
        pack_hints(&hints, width)
            .into_iter()
            .map(|line| c(&line, GRAY))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn body(&self, width: usize) -> Vec<String> {
        match &self.screen {
            Screen::Main => self.view_main(width),
            Screen::Pets => self.view_pets(width),
            Screen::PetDetail(id) => self.view_pet_detail(*id, width),
            Screen::Squad => self.view_squad(width),
            Screen::World => self.view_world(width),
            Screen::Zones => self.view_zones(width),
            Screen::Battle => self.view_battle(width),
            Screen::Expeditions => self.view_expeditions(width),
            Screen::Home => self.view_home(width),
            Screen::Shop => self.view_shop(width),
            Screen::Incubator => self.view_incubator(width),
            Screen::Storage => self.view_storage(width),
            Screen::Kitchen => self.view_kitchen(width),
            Screen::Feed(id) => self.view_feed(*id, width),
            Screen::Altar => self.view_altar(width),
            Screen::Branch(id) => self.view_branch(*id, width),
            Screen::Help => self.view_help(width),
            Screen::Deals => self.view_deals(width),
            Screen::Trek => self.view_trek(width),
            Screen::Mail => self.view_mail(width),
            Screen::Chronicle => self.view_chronicle(width),
        }
    }

    /// Окошко хроники: чат-лента на всю высоту справа.
    fn chronicle_column(&self, width: usize, rows: usize) -> Vec<String> {
        let mut out = Vec::new();
        let entries = self.gs.chronicle.recent(crate::chronicle::MAX_LINES);
        let mut lines: Vec<String> = Vec::new();
        // самые свежие — снизу, как в чате
        for e in entries {
            let head = match &e.pet {
                Some(p) => {
                    let mark = c(e.kind.mark(), e.kind.color());
                    format!("{} {}", mark, c(p.as_str(), WHITE))
                }
                None => c(e.kind.mark(), e.kind.color()),
            };
            lines.push(head);
            let body = format!(" {}", e.text);
            for l in wrap(&body, width.saturating_sub(4), " ") {
                lines.push(dim(l));
            }
            if let Some(tail) = e.tail.or_else(|| crate::chronicle::mood_tail(e.mood)) {
                lines.push(dim(format!("  ({})", tail)));
            }
        }
        if lines.is_empty() {
            out.push(c("Тишина.", DARKGRAY));
            out.push(String::new());
            for l in wrap(
                "Здесь появятся новости отряда: находки, погода, реакции питомцев.",
                width.saturating_sub(4),
                "",
            ) {
                out.push(dim(l));
            }
        } else {
            let take = rows.saturating_sub(4).max(4);
            let start = lines.len().saturating_sub(take);
            out.extend(lines[start..].iter().cloned());
        }
        while out.len() < rows.saturating_sub(2).max(4) {
            out.push(String::new());
        }
        frame("Хроника", &out, width, LAVENDER)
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
                    "Яйцо готово! Загляните в хозяйство (6 → инкубатор) и вылупите питомца.".to_string()
                } else {
                    format!(
                        "Яйцо высиживается: {} (хозяйство — 6, вкладка «Инкубатор»).",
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
                    format!("{} Дождитесь вылупления первого питомца (6).", c("1.", CYAN)),
                    format!("{} Соберите отряд из питомцев (2).", c("2.", CYAN)),
                    format!("{} Сходите на арену за ресурсами (3).", c("3.", CYAN)),
                    format!(
                        "{} Отправьте питомцев в поход за едой (4).",
                        c("4.", CYAN)
                    ),
                    format!(
                        "{} Кормите с кухни (6 → кухня) и подкупайте нужное на рынке (5).",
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
        let left = art::animated_block(featured, 26, self.anim_frame);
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
            let stars = match pet.species().rarity {
                crate::data::Rarity::Common => "",
                crate::data::Rarity::Rare => "✦",
                crate::data::Rarity::Epic => "✦✦",
                crate::data::Rarity::Legendary => "★",
            };
            let element_cell = format!(
                "{} {} {} {}",
                c(stars, pet.species().rarity.color()),
                c(
                    pet.sex.symbol(),
                    if pet.sex == crate::pet::Sex::Female {
                        PINK
                    } else {
                        BLUE
                    }
                ),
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
        let squad = gs.active_squad_ref();
        let names: Vec<String> = squad
            .map(|s| {
                s.members
                    .iter()
                    .filter_map(|id| gs.pet(*id))
                    .map(|p| format!("{} (ур.{})", p.display_name(), p.level))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        out.push(format!(
            "{} {}  {}",
            c("Отряд:", GRAY),
            c(squad.map(|s| s.name.as_str()).unwrap_or("—"), CYAN),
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
            let index = c(format!("[{}]", i + 1), DARKGRAY);
            let details = format!(
                "ур.{:<2} {} {}",
                pet.level,
                pad_right(&format!("[{}]", pet.element().symbol()), 6),
                pad_right(&c(stage_name(pet.stage), GRAY), 16)
            );
            out.push(format!(
                "{} {} {}",
                index,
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
                out.push(String::new());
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
        if self.zoom {
            out.extend(art::zoom_block(pet, width));
            out.push(String::new());
        }
        let left = if self.zoom {
            Vec::new()
        } else {
            art::animated_block(pet, 28, self.anim_frame)
        };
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
        right.push(format!(
            "{} · {} {} · {}",
            c(pet.species().rarity.name(), pet.species().rarity.color()),
            c(
                pet.sex.symbol(),
                if pet.sex == crate::pet::Sex::Female {
                    PINK
                } else {
                    BLUE
                }
            ),
            c(pet.sex.name(), GRAY),
            c(
                format!("наследие {:+.0}%", pet.lineage * 100.0),
                if pet.lineage > 0.0 { GOLD } else { DARKGRAY }
            )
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
        let (fav_cat, fav_item) = pet.favorite_food();
        right.push(format!(
            "{} {}",
            c("Роль:", GRAY),
            match pet.role {
                Some(r) => format!("{} {}", c(r.name(), r.color()), dim(r.desc())),
                None => dim("определится на эволюции"),
            }
        ));
        right.push(format!(
            "{} {} · обожает {}",
            c("Любит:", GRAY),
            c(fav_cat.name(), fav_cat.color()),
            c(fav_item.name, fav_cat.color())
        ));
        let dish = pet.favorite_dish();
        right.push(format!(
            "{} {} {}",
            c("Любимое блюдо:", GRAY),
            c(dish.name, GOLD),
            dim("— готовится на кухне")
        ));
        let hate_food = pet.hated_food();
        right.push(format!(
            "{} {} {}",
            c("Не выносит:", GRAY),
            c(hate_food.name, RED),
            dim("— от него растёт ненависть")
        ));
        right.push(String::new());
        right.push(self.care_row("Сытость", pet.care.satiety, YELLOW));
        right.push(self.care_row("Жажда", pet.care.hydration, BLUE));
        right.push(self.care_row("Настроение", pet.care.joy, PINK));
        right.push(self.care_row("Чистота", pet.care.hygiene, CYAN));
        right.push(self.care_row("Бодрость", pet.care.vigor, ORANGE));
        right.push(self.care_row("Здоровье", pet.care.health, GREEN));
        if !self.zoom {
            out.extend(columns(&left, &right, 30));
        } else {
            out.extend(right);
        }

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
        if pet.stage < crate::pet::MAX_STAGE {
            let now = now_secs();
            if let Some((req, _)) = pet.evolution_progress(now) {
                let age = pet.age_secs(now);
                let age_ok = age >= req.age_secs;
                let combat_ok = pet.battles_won >= req.wins_or_expedition
                    || pet.expedition_secs >= req.expedition_secs;
                let lvl_ok = pet.level >= req.level;
                let cores = self.gs.player.inventory.count(Resource::Core);
                let cores_ok = cores >= req.cores;
                let mark = |ok: bool| if ok { c("✓", GREEN) } else { c("✗", RED) };
                out.push(String::new());
                out.push(section("Путь эволюции", width));
                out.push(format!(
                    "  {} возраст {} / {}",
                    mark(age_ok),
                    crate::time::fmt_len(age),
                    crate::time::fmt_len(req.age_secs)
                ));
                out.push(format!(
                    "  {} опыт: побед {} / {} или походов {} / {}",
                    mark(combat_ok),
                    pet.battles_won,
                    req.wins_or_expedition,
                    crate::time::fmt_len(pet.expedition_secs),
                    crate::time::fmt_len(req.expedition_secs)
                ));
                out.push(format!(
                    "  {} уровень {} / {}",
                    mark(lvl_ok),
                    pet.level,
                    req.level
                ));
                out.push(format!(
                    "  {} ядра роста {} / {}",
                    mark(cores_ok),
                    cores,
                    req.cores
                ));
                if let Some((pa, pb)) = &pet.parent_names {
                    out.push(dim(format!("  Родители: {} и {}", pa, pb)));
                } else if pet.lineage > 0.0 {
                    out.push(dim("  Рождён в алтаре, но имена родителей стёрлись."));
                }
                if age_ok && combat_ok && lvl_ok && cores_ok {
                    out.push(c("  ✦ Всё готово! Команда «e».", GOLD));
                }
            }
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

        let dishes: Vec<String> = crate::data::DISHES
            .iter()
            .enumerate()
            .filter(|(i, _)| self.gs.player.inventory.dish_count(*i) > 0)
            .map(|(i, d)| {
                format!(
                    "{} {}×{}",
                    c(format!("[d{}]", i + 1), DARKGRAY),
                    d.name,
                    self.gs.player.inventory.dish_count(i)
                )
            })
            .collect();
        if !dishes.is_empty() {
            out.push(String::new());
            out.push(section("Блюда с кухни", width));
            out.push(dishes.join("  "));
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
        // Отряда может не быть вовсе (битый сейв) — тогда список пуст, а не паника.
        let members: &[u64] = gs.active_squad_ref().map(|s| s.members.as_slice()).unwrap_or(&[]);
        for id in members {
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
        if members.is_empty() {
            out.push(c("  Пусто. Выбирайте питомцев из списка ниже.", YELLOW));
        }
        out.push(String::new());
        out.push(section("Все питомцы", width));
        for (i, pet) in gs.pets.iter().enumerate() {
            let in_squad = members.contains(&pet.id);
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

    /// Декоративная карта мира: крупный фрагмент вокруг выбранного региона.
    ///
    /// Рисуем «окно» из трёх земель в ряд: слева и справа — соседи, в центре
    /// выбранная земля. Соседи по краям приглушены, центр горит цветом стихии.
    /// Под картой — список ближайших земель полосой.
    fn view_world(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let cursor = self.zone_cursor.min(REGIONS.len().saturating_sub(1));
        let mut out = Vec::new();
        out.push(section("Карта земель", width));
        out.push(String::new());
        let region = &REGIONS[cursor];
        let unlocked = gs.squad_avg_level() >= region.level() as f32;
        let left = cursor.checked_sub(1).map(|i| &REGIONS[i]);
        let right = REGIONS.get(cursor + 1);
        // узкий терминал: карточки соседей не влезают — рисуем только выбранную
        let small_w = 16usize;
        let big_w = 30usize;
        let fits = 2 * (small_w + 2) + (big_w + 2) + 6 <= width;
        if fits {
            let panels = pack_cards(
                &[
                    left.map(|r| region_card_small(r, gs)),
                    Some(region_card_big(region, unlocked, gs)),
                    right.map(|r| region_card_small(r, gs)),
                ],
                3,
            );
            out.extend(panels);
            out.push(c("    ╰────── тропа ──────╯      ╰──── тропа ────╯", DARKGRAY));
        } else {
            for line in region_card_big(region, unlocked, gs) {
                // центр + обрезка: не вылезаем за рамку на узком терминале
                out.push(center(&truncate_visible(&line, width), width).trim_end().to_string());
            }
        }
        out.push(String::new());
        // список земель полосой с двумя строками номеров и иконок
        out.extend(region_strip(REGIONS, cursor, gs, width));
        out.push(String::new());
        out.push(section("О земле", width));
        out.push(format!(
            "{} {}",
            c(region.terrain.mark(), region.color()),
            c(terrain_name(region.terrain), region.color())
        ));
        let zone = region.zone();
        out.push(format!("{} {}", c("Стихия:", DARKGRAY), c(zone.element.name(), zone.element.color())));
        out.push(format!(
            "{} {}",
            c("Рекомендуемый уровень:", DARKGRAY),
            c(zone.req_level.to_string(), WHITE)
        ));
        out.push(format!("{} {}", c("Описание:", DARKGRAY), dim(region.blurb)));
        if !unlocked {
            out.push(c(
                    format!(
                        "Арену откроет отряд со средним уровнем {} — сейчас {:.1}",
                        zone.req_level,
                        gs.squad_avg_level()
                    ),
                    RED
                ).to_string());
        }
        out
    }

    /// Арена: земли списком, а у выбранной — иконки её обитателей.
    /// Цифра — бой в зоне с этим номером.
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
            let boss_level = zone.req_level + zone.boss.level_offset;
            let boss_done = gs.stats.bosses_beaten.contains(&i);
            let rare_done = gs.stats.rare_bosses_beaten.contains(&i);
            let color = if locked {
                DARKGRAY
            } else {
                zone.element.color()
            };
            let status = if locked {
                c(format!("нужен ур.{}", zone.req_level), RED)
            } else if rare_done && boss_done {
                c("все боссы повержены ✓", GREEN)
            } else if boss_done {
                c("обычный босс повержен · редкий где-то рядом", ORANGE)
            } else {
                c(format!("боссы ур.{} и {}", boss_level, boss_level + 1), YELLOW)
            };
            // силуэты обитателей: первые четыре моба этой земли
            let icons: Vec<String> = zone
                .mobs
                .iter()
                .take(4)
                .map(|m| c(enemy_mark(m), color))
                .collect();
            out.push(format!(
                "{} {} {} {} {}",
                c(format!("[{:>2}]", i + 1), DARKGRAY),
                c(icons.join(" "), color),
                pad_right(&c(zone.name, color), 24),
                pad_right(&c(format!("[{}]", zone.element.symbol()), color), 7),
                status
            ));
            out.push(format!("     {}", dim(zone.desc)));
        }
        out.push(String::new());
        // подробности о выбранной земле: имена мобов и босс
        let chosen = self.zone_cursor.min(ZONES.len().saturating_sub(1));
        let zone = &ZONES[chosen];
        let locked = gs.squad_avg_level() < zone.req_level as f32;
        out.push(section(&format!("{} — обитатели", zone.name), width));
        let mut cards: Vec<Vec<String>> = Vec::new();
        for mob in zone.mobs.iter().take(3) {
            let icon = crate::ui::enemies::mob_icon(mob, true);
            let mut card = icon;
            card.push(c(mob.name, if locked { DARKGRAY } else { mob.element.color() }));
            cards.push(card);
        }
        let height = cards.iter().map(|c| c.len()).max().unwrap_or(0);
        // выравниваем по низу: подписи оказываются в одной строке
        for card in cards.iter_mut() {
            while card.len() < height {
                card.insert(0, String::new());
            }
        }
        let widths: Vec<usize> = cards
            .iter()
            .map(|c| {
                c.iter()
                    .map(|l| crate::ui::fmt::visible_len(l))
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        for row in 0..height {
            let cells: Vec<String> = cards
                .iter()
                .enumerate()
                .map(|(i, card)| {
                    let line = card.get(row).cloned().unwrap_or_default();
                    pad_right(&line, widths[i])
                })
                .collect();
            out.push(cells.join("   "));
        }
        out.push(String::new());
        out.push(format!(
            "{} {}",
            c("Босс:", DARKGRAY),
            c(zone.boss.name, if locked { DARKGRAY } else { zone.boss.element.color() })
        ));
        out.push(format!(
            "{} {}",
            c("Редкий босс:", DARKGRAY),
            c(
                zone.boss_rare.name,
                if locked { DARKGRAY } else { zone.boss_rare.element.color() }
            )
        ));
        out.push(String::new());
        if gs.squad_pets().is_empty() {
            out.push(c(
                "Отряд пуст — наберите питомцев на экране «Отряд».",
                YELLOW,
            ));
        }
        out.push(dim(
            "Боссы не выбираются: во время обычного боя есть шанс, что из тени выйдет босс.",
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
            battle.kind.label(),
            c(battle.zone().name, battle.zone().element.color())
        );
        out.push(split_line(
            &bold(title),
            &dim(format!("раунд {}", battle.round)),
            width,
        ));
        out.push(String::new());

        // ── сцена боя: слева наш питомец, справа главный враг
        let fighter = battle.squad[battle.active]
            .pet_id
            .and_then(|id| self.gs.pet(id));
        if let Some(fighter) = fighter {
            let mut art_lines = art::animated_block(fighter, 26, self.anim_frame);
            art_lines.push(format!(
                "{} {}",
                c("ХП", GRAY),
                bar(
                    battle.squad[battle.active].hp as f32,
                    battle.squad[battle.active].max_hp as f32,
                    14,
                    GREEN
                )
            ));
            if let Some(enemy) = battle.enemies.iter().find(|e| e.alive()) {
                let icon = crate::ui::enemies::named_icon(&enemy.name, enemy.element, false);
                let mut right = icon;
                right.push(c(&enemy.name, enemy.element.color()));
                right.push(format!(
                    "{} {}",
                    c("ХП", GRAY),
                    bar(enemy.hp as f32, enemy.max_hp as f32, 14, RED)
                ));
                out.push(vs_panel(&art_lines, &right, width));
            } else {
                out.extend(art_lines.into_iter().map(|l| center(&l, width)));
            }
            out.push(String::new());
        }

        for enemy in &battle.enemies {
            let alive = enemy.alive();
            let flash = if self.flash > 0 {
                c(" ✷", YELLOW)
            } else {
                String::new()
            };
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
                        format!("{}{}", enemy.name, flash),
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
                            pad_right(&c(truncate_visible(def.name, 24), color), 24),
                            pad_right(&format!("{}эн", def.cost), 6),
                            dim(truncate_visible(def.desc, width.saturating_sub(38)))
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

        // ---------- активные походы ----------
        if !gs.expeditions.is_empty() {
            out.push(section("В пути", width));
            for (i, exp) in gs.expeditions.iter().enumerate() {
                let kind = exp.kind();
                let names: Vec<String> = exp
                    .members
                    .iter()
                    .filter_map(|id| gs.pet(*id))
                    .map(|p| p.display_name().to_string())
                    .collect();
                // [k1] — забрать добычу, [x1] — отменить: не путаются с выбором
                let label = if exp.is_done(now) {
                    c(format!("[k{}]", i + 1), GREEN)
                } else {
                    c(format!("[x{}]", i + 1), DARKGRAY)
                };
                out.push(format!(
                    "{} {} {} {}",
                    label,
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
                    dim(format!("в пути {}", fmt_len(exp.total_duration())))
                ));
            }
            out.push(String::new());
        }

        // ---------- шаг сборки ----------
        let step_no = match self.trip_step {
            TripStep::Route => 1,
            TripStep::Duration => 2,
            TripStep::Pets => 3,
        };
        out.push(section(
            &format!("Новый поход · шаг {step_no} из 3"),
            width,
        ));
        // в «крошках» видно не только шаг, но и то, что уже выбрано;
        // метка [s1] кликабельна — можно вернуться на пройденный шаг
        let route_name = EXPEDITIONS
            .get(self.trip_route)
            .map(|k| k.name)
            .unwrap_or("маршрут");
        let dur_name = EXPEDITION_DURATIONS
            .get(self.trip_dur)
            .map(|(_, _, label)| *label)
            .unwrap_or("время");
        let pets_name = format!("питомцев {}", self.trip_members.len());
        let steps = [
            route_name.to_string(),
            dur_name.to_string(),
            pets_name,
        ];
        let crumb: Vec<String> = steps
            .iter()
            .enumerate()
            .map(|(i, label)| {
                if i + 1 == step_no {
                    c(format!("▓ [s{}] {} ▓", i + 1, label), GOLD)
                } else if i + 1 < step_no {
                    c(format!("· [s{}] {} ·", i + 1, label), GRAY)
                } else {
                    dim(format!("· {} ·", label))
                }
            })
            .collect();
        let line = crumb.join("  ");
        out.push(truncate_visible(&line, width));

        match self.trip_step {
            TripStep::Route => {
                out.push(String::new());
                for (i, kind) in EXPEDITIONS.iter().enumerate() {
                    let mark = if i == self.trip_route {
                        c("▸", GOLD)
                    } else {
                        c(" ", GRAY)
                    };
                    out.push(format!(
                        "{} {} {}  {}",
                        mark,
                        c(format!("[r{}]", i + 1), DARKGRAY),
                        pad_right(&c(kind.name, kind.element.color()), 20),
                        dim(format!("чаще: {}", kind.tilt.hint()))
                    ));
                }
                out.push(dim(
                    "Отряд всегда приносит всего понемногу — маршрут лишь смещает добычу.",
                ));
            }
            TripStep::Duration => {
                out.push(String::new());
                for (i, (_, mult, label)) in EXPEDITION_DURATIONS.iter().enumerate() {
                    let mult = *mult;
                    let mark = if i == self.trip_dur {
                        c("▸", GOLD)
                    } else {
                        c(" ", GRAY)
                    };
                    out.push(format!(
                        "{} {} {}  {}",
                        mark,
                        c(format!("[d{}]", i + 1), DARKGRAY),
                        pad_right(label, 10),
                        dim(format!("награда ×{:.1}", mult))
                    ));
                }
            }
            TripStep::Pets => {
                out.push(String::new());
                let busy = gs.pets_on_expedition();
                for (i, pet) in gs.pets.iter().enumerate() {
                    let picked = self.trip_members.contains(&pet.id);
                    let ready = !busy.contains(&pet.id) && pet.can_expedition().is_ok();
                    let here = i == self.pet_cursor;
                    let mark = if picked {
                        c("✔", GREEN)
                    } else if here {
                        c("▸", GOLD)
                    } else {
                        c(" ", GRAY)
                    };
                    let note = if ready {
                        dim(format!(
                            "{} ур.{} · {}",
                            pet.element().name(),
                            pet.level,
                            if picked { "в составе" } else { "готов" }
                        ))
                    } else if busy.contains(&pet.id) {
                        c("уже в походе", CYAN)
                    } else {
                        c(pet.can_expedition().unwrap_err(), RED)
                    };
                    out.push(format!(
                        "{} {} {}  {}",
                        mark,
                        c(format!("[p{}]", i + 1), DARKGRAY),
                        pad_right(&c(pet.display_name(), pet.element().color()), 20),
                        note
                    ));
                }
                out.push(String::new());
                let route = &EXPEDITIONS[self.trip_route];
                let (_, mult, label) = EXPEDITION_DURATIONS[self.trip_dur];
                out.push(format!(
                    "{} {} · {} · награда ×{:.1} · питомцев {}",
                    c("Итог:", GRAY),
                    c(route.name, route.element.color()),
                    label,
                    mult,
                    self.trip_members.len()
                ));
                out.push(c(
                    if self.trip_members.is_empty() {
                        "Отметьте хотя бы одного питомца и нажмите Enter."
                    } else {
                        "Enter — отправить отряд в путь."
                    },
                    if self.trip_members.is_empty() {
                        YELLOW
                    } else {
                        GREEN
                    },
                ));
            }
        }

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
                    if *res == Resource::Food {
                        continue;
                    }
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

    /// Хозяйство одним экраном: сводка по складу, короткие подсказки,
    /// куда идти дальше. Подвкладки переключаются стрелками.
    /// Далёкий поход: дорога с этапами, снаряжение и итог.
    fn view_trek(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();

        // ---------- идущий поход ----------
        if let Some(trek) = gs.treks.first() {
            let route = trek.route_def();
            out.push(section(
                &format!("{} · этап {} из {}", route.name, trek.stage + 1, trek.total),
                width,
            ));
            let head = format!(
                "{} {}  {} {}",
                c(route.trail.mark(), route.trail.color()),
                c(route.trail.name(), route.trail.color()),
                dim("пройдено"),
                bar(trek.progress(), 1.0, 16, LAVENDER)
            );
            out.push(head);
            out.push(String::new());

            // последние строки пути — как дневник
            if !trek.log.is_empty() {
                let start = trek.log.len().saturating_sub(4);
                for line in &trek.log[start..] {
                    for l in wrap(line, width.saturating_sub(2), "  ") {
                        out.push(dim(l));
                    }
                }
                out.push(String::new());
            }

            if trek.finished {
                out.push(c("Путь пройден — заберите добычу.", GREEN));
                out.push(c("Enter — завершить поход.", GRAY));
            } else {
                out.push(c("Куда идти дальше?", WHITE));
                for (i, pick) in trek.options.iter().enumerate() {
                    let locked = matches!(pick.needs, Some(g) if !gs.kit.has(g));
                    let label = format!("{}. {}", i + 1, pick.label);
                    let color = if locked { DARKGRAY } else { CYAN };
                    let mut line = format!(
                        "{} {}",
                        c(label, color),
                        dim(format!("— {}", pick.hint))
                    );
                    if let Some(g) = pick.needs {
                        let tag = format!(" {} {}", g.glyph(), g.name());
                        line.push_str(&c(tag, if gs.kit.has(g) { GREEN } else { RED }));
                        if !gs.kit.has(g) {
                            line.push_str(&c(" — нужно взять с собой", RED));
                        }
                    }
                    out.push(line);
                }
            }
            out.push(String::new());
            out.push(section("Сумка", width));
            // Снаряжение упаковываем по ширине: на 80 колонках восемь видов
            // в одну строку не влезали и последний обрезался в «◉…».
            let mut gear_line = String::new();
            let mut any = false;
            for g in crate::trek::GearKind::ALL {
                if !gs.kit.has(g) {
                    continue;
                }
                any = true;
                let piece = format!("{} {}×{}", g.glyph(), g.name(), gs.kit.count(g));
                let piece_len = crate::ui::fmt::visible_len(&piece);
                let sep = if gear_line.is_empty() { 0 } else { 2 };
                if !gear_line.is_empty()
                    && crate::ui::fmt::visible_len(&gear_line) + sep + piece_len > width
                {
                    out.push(c(&gear_line, g.color()));
                    gear_line.clear();
                }
                if !gear_line.is_empty() {
                    gear_line.push_str("  ");
                }
                gear_line.push_str(&piece);
            }
            if !any {
                out.push(dim("Сумка пуста — ищите снаряжение в пути."));
            } else if !gear_line.is_empty() {
                out.push(c(&gear_line, GRAY));
            }
            return out;
        }

        // ---------- выбор маршрута ----------
        out.push(section("Далёкие походы", width));
        out.push(dim(
            "Дорога длиной в 10–15 этапов: на каждом — развилка, находки и редкие встречи.",
        ));
        out.push(String::new());
        let avg = gs.squad_avg_level();
        for (i, route) in crate::trek::ROUTES.iter().enumerate() {
            let status = gs.route_status(i);
            let ready = status.is_ok();
            let selected = i == self.trek_cursor;
            let cursor = if selected { "▸" } else { " " };
            let mark = c(
                format!("{}{:2}", cursor, i + 1),
                if ready { GREEN } else { DARKGRAY },
            );
            let name = c(route.name, if ready { route.trail.color() } else { DARKGRAY });
            let meta = dim(format!(
                "{} · {}-{} ур. · {} эт.",
                route.trail.name(),
                route.min_level,
                route.min_level + 12,
                route.stages
            ));
            out.push(format!("{} {}  {}", mark, pad_right(&name, 26), meta));
            if selected {
                for l in wrap(route.desc, width.saturating_sub(6), "     ") {
                    out.push(dim(l));
                }
                let need = format!("{} {}", route.needs.glyph(), route.needs.name());
                let need_line = if gs.kit.has(route.needs) {
                    c(format!("     нужно в сумке: {}", need), GREEN)
                } else {
                    c(format!("     нужно в сумке: {} — его нет", need), RED)
                };
                out.push(need_line);
                if let Err(e) = status {
                    out.push(c(format!("     закрыто: {}", e), YELLOW));
                }
            }
        }
        out.push(String::new());
        out.push(format!(
            "{} {}",
            dim("Средний уровень отряда:"),
            c(format!("{:.0}", avg), WHITE)
        ));
        out.push(String::new());
        out.push(c(
            "↑ ↓ выбрать · Enter или цифра — отправиться · в пути: 1-3 выбор тропы",
            GRAY,
        ));
        out
    }

    /// Почта соседей: список писем или открытое письмо.
    fn view_mail(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let now = now_secs();
        let mut out = Vec::new();
        if let Some(id) = self.mail_open {
            let Some(letter) = gs.mail.iter().find(|l| l.id == id) else {
                out.push(c("Письмо уже разобрано.", DARKGRAY));
                return out;
            };
            out.push(section(&letter.title(), width));
            out.push(format!(
                "{} {}  {}",
                c(letter.from(), WHITE),
                dim(format!("· {}", letter.kind.name())),
                dim(format!("· {}", fmt_len(now.saturating_sub(letter.created))))
            ));
            out.push(String::new());
            for l in wrap(&letter.body(), width.saturating_sub(2), "  ") {
                out.push(l);
            }
            out.push(String::new());
            if letter.answered.is_some() {
                out.push(c("Вы уже ответили на это письмо.", GREEN));
            } else {
                out.push(c("Как ответить?", WHITE));
                for (i, opt) in letter.options().iter().enumerate() {
                    let picked = i == self.mail_reply;
                    let mark = if picked { "▸" } else { " " };
                    out.push(format!(
                        "{}{} {}",
                        mark,
                        c(format!("{}", i + 1), CYAN),
                        opt.label
                    ));
                }
            }
            out.push(String::new());
            out.push(c("Esc — к списку писем · d — выбросить разобранные", GRAY));
            return out;
        }

        out.push(section("Почта", width));
        for line in wrap(
            "Соседи пишут один-три раза в день. Пока не прочитано два письма, новых не будет.",
            width,
            "",
        ) {
            out.push(dim(line));
        }
        out.push(String::new());
        if gs.mail.is_empty() {
            out.push(dim("Почтовый ящик пуст."));
            let left = gs.next_letter_at.saturating_sub(now);
            if left > 0 {
                out.push(dim(format!("Следующее письмо примерно через {}.", fmt_len(left))));
            }
        } else {
            for (i, letter) in gs.mail.iter().enumerate() {
                let unread = if letter.read { " " } else { "●" };
                let answered = if letter.answered.is_some() { "✔" } else { " " };
                out.push(format!(
                    "{} [{}] {} {} {}",
                    c(unread, if letter.read { DARKGRAY } else { GOLD }),
                    c(format!("{}", i + 1), CYAN),
                    c(letter.title(), letter.kind.color()),
                    dim(format!("· {}", letter.from())),
                    c(answered, GREEN)
                ));
                if !letter.read {
                    let brief = letter.body();
                    let brief = brief.lines().next().unwrap_or("");
                    for l in wrap(brief, width.saturating_sub(6), "     ") {
                        out.push(dim(l));
                    }
                }
            }
        }
        if !gs.debts.is_empty() {
            out.push(String::new());
            out.push(section("Долги", width));
            for (due, res, n) in &gs.debts {
                let left = due.saturating_sub(now);
                let line = if left > 0 {
                    format!("{} {} — вернут через {}", res.name(), n, fmt_len(left))
                } else {
                    format!("{} {} — срок вышел", res.name(), n)
                };
                out.push(format!("  {}", c(line, YELLOW)));
            }
        }
        out
    }

    /// Хроника отдельным экраном: не у всех есть широкий терминал.
    fn view_chronicle(&self, width: usize) -> Vec<String> {
        let mut out = Vec::new();
        let entries = self.gs.chronicle.recent(crate::chronicle::MAX_LINES);
        if entries.is_empty() {
            out.push(section("Хроника", width));
            out.push(dim("Пока тихо."));
            return out;
        }
        for e in entries.iter().rev() {
            let who = match &e.pet {
                Some(p) => format!("{} {}", c(e.kind.mark(), e.kind.color()), c(p.as_str(), WHITE)),
                None => c(e.kind.mark(), e.kind.color()),
            };
            out.push(format!(
                "{} {}",
                who,
                dim(crate::time::fmt_clock(e.at))
            ));
            for l in wrap(&format!(" {}", e.text), width.saturating_sub(3), "  ") {
                out.push(l);
            }
            if let Some(tail) = e.tail.or_else(|| crate::chronicle::mood_tail(e.mood)) {
                out.push(dim(format!("   ({})", tail)));
            }
        }
        out
    }

    fn view_home(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        out.push(section("Хозяйство", width));
        out.push(dim(
            "← → между складом, кухней и инкубатором · Esc — назад",
        ));
        out.push(String::new());
        let inv = &gs.player.inventory;
        let foods: u32 = (0..FOODS.len()).map(|i| inv.food_count(i)).sum();
        let resources: u32 = Resource::ALL
            .iter()
            .map(|r| inv.count(*r))
            .sum::<u32>();
        let potions: u32 = Potion::ALL.iter().map(|p| inv.potion_count(*p)).sum();
        let left = vec![
            format!("{} {}", c("Продукты:", DARKGRAY), c(foods.to_string(), WHITE)),
            format!("{} {}", c("Ресурсы:", DARKGRAY), c(resources.to_string(), WHITE)),
            format!("{} {}", c("Зелья:", DARKGRAY), c(potions.to_string(), WHITE)),
            format!(
                "{} {}",
                c("Яйца:", DARKGRAY),
                c(format!("{} из {}", gs.eggs.len(), MAX_EGGS), WHITE)
            ),
            format!(
                "{} {}",
                c("Монеры:", DARKGRAY),
                c(format!("{} ¤", gs.player.inventory.coins), GOLD)
            ),
        ];
        let ready = gs.eggs.iter().filter(|e| e.is_ready(now_secs())).count();
        let right = vec![
            format!(
                "{} {}",
                c("Готовы вылупиться:", DARKGRAY),
                c(ready.to_string(), if ready > 0 { GREEN } else { GRAY })
            ),
            format!(
                "{} {}",
                c("Блюд в запасе:", DARKGRAY),
                c(gs.player.inventory.total_dishes().to_string(), WHITE)
            ),
            format!(
                "{} {}",
                c("Аптечек:", DARKGRAY),
                c(inv.potion_count(Potion::Medkit).to_string(), WHITE)
            ),
        ];
        out.extend(columns(&left, &right, 26));
        out.push(String::new());
        out.push(section("Разделы", width));
        out.push(format!(
            "{} {}",
            c("[1]", ORANGE),
            c("Склад — продукты, ресурсы, зелья, артефакты", WHITE)
        ));
        out.push(format!(
            "{} {}",
            c("[2]", ORANGE),
            c("Кухня — приготовить блюдо из продуктов", WHITE)
        ));
        out.push(format!(
            "{} {}",
            c("[3]", ORANGE),
            c("Инкубатор — яйца и вылупление", WHITE)
        ));
        out
    }

    fn view_deals(&self, width: usize) -> Vec<String> {
        let mut out = Vec::new();
        out.push(section("Дела", width));
        out.push(dim("← → между рынком и алтарём · Esc — назад"));
        out.push(String::new());
        out.push(format!(
            "{} {}",
            c("[1]", ORANGE),
            c("Рынок — обмен ресурсов на монеты, зелья и игрушки", WHITE)
        ));
        out.push(format!(
            "{} {}",
            c("[2]", ORANGE),
            c("Алтарь — обмен ресурсов на редкие находки и яйца", WHITE)
        ));
        out.push(String::new());
        out.push(format!(
            "{} {}",
            c("Монеты:", DARKGRAY),
            c(format!("{} ¤", self.gs.player.inventory.coins), GOLD)
        ));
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
                    "градация: {} · прогресс {:.0}% · внутри — кто угодно",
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
        out.push(section("Откуда берутся яйца", width));
        out.push(dim(
            "Яйца находят в походах, выбивают из боссов, покупают в магазине и получают в алтаре.",
        ));
        out
    }

    fn view_storage(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        out.push(section("Склад", width));
        for res in Resource::ALL {
            if res == Resource::Food {
                continue;
            }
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
        out.push(section("Продукты", width));
        for cat in FoodCategory::ALL {
            let count: u32 = FOODS
                .iter()
                .enumerate()
                .filter(|(_, f)| f.category == cat)
                .map(|(i, _)| gs.player.inventory.food_count(i))
                .sum();
            out.push(format!(
                "{} {} {}",
                c("●", cat.color()),
                pad_right(&c(cat.name(), cat.color()), 16),
                c(format!("{} шт.", count), WHITE)
            ));
        }
        if gs.player.inventory.total_dishes() > 0 {
            out.push(format!(
                "{} {}",
                c("Блюда:", GRAY),
                crate::data::DISHES
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| gs.player.inventory.dish_count(*i) > 0)
                    .map(|(i, d)| format!("{} ×{}", d.name, gs.player.inventory.dish_count(i)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }

        out.push(String::new());
        out.push(dim(
            "Готовить блюда — на вкладке «Кухня» (← → или клик по названию).",
        ));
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
        out.push(section("Как играть — коротко", width));
        out.push(String::new());
        out.push(c("Первые 15 минут", GOLD));
        for line in [
            "1. Вылупите первое яйцо: Хозяйство (6) → Инкубатор.",
            "2. Соберите отряд: Питомцы (1) → Отряд, отметьте 1-3 питомцев.",
            "3. Покормите: карточка питомца → f (кормить) и w (поить).",
            "4. Идите на арену: Мир (3) → ↑↓ выберите землю → Enter.",
            "5. Отправьте поход: Мир (3) → Походы, выберите маршрут, время,",
            "   питомцев и нажмите Enter. Поход приносит продукты на кухню.",
            "6. Загляните в «Далёкий поход»: там этапы, развилки и находки —",
            "   но дорога требует снаряжения в сумке.",
            "7. Прочитайте почту (p) и поглядывайте в хронику (h): она",
            "   рассказывает, что питомцы делают без вас.",
            "",
        ] {
            out.push(if line.is_empty() {
                String::new()
            } else {
                truncate_visible(line, width)
            });
        }

        out.push(c("Пять разделов", GOLD));
        for line in [
            "• Питомцы — список и отряд. В карточке: кормление, игры, мытьё,",
            "  сон, тренировка, игрушки, приёмы, реликвии, эволюция.",
            "• Мир — карта земель, арена (бои), короткие походы и «Далёкий",
            "  поход»: дорога с развилками, где решают выбор тропы и снаряжение.",
            "• Хозяйство — склад, кухня (готовка блюд) и инкубатор.",
            "• Дела — рынок (часовые и дневные товары) и алтарь (дети, ритуал).",
            "• Почта — письма соседей (загадки, выбор, заём, гостинец) и хроника:",
            "  на широком окне она идёт колонкой справа, а на узком — отдельно (h).",
            "",
        ] {
            out.push(if line.is_empty() {
                String::new()
            } else {
                truncate_visible(line, width)
            });
        }

        out.push(c("Как всё устроено", GOLD));
        for line in [
            "Стадии: яйцо → младенец → подросток → в рассвете сил → прайм-форма.",
            "Эволюция требует возраст, победы или походы, уровень и ядра роста —",
            "точные условия написаны на карточке питомца.",
            "Стихии (20 штук) бьют одни сильнее, другие слабее. События мира",
            "усиливают стихию: больше урона, опыта и добычи.",
            "Запущенный питомец (3-4 дня без ухода) может уйти в злую ветку:",
            "он сильнее, но своевольничает. Любимая еда растит привязанность,",
            "нелюбимая — ненависть.",
            "Яйца — большая редкость: их приносят боссы, дальние походы,",
            "алтарь и рынок. Внутри может оказаться любой из ста видов.",
            "",
        ] {
            out.push(if line.is_empty() {
                String::new()
            } else {
                truncate_visible(line, width)
            });
        }

        out.push(c("Управление", GOLD));
        for line in [
            "Цифры — выбор из списка. Буквы — действия. Enter — подтвердить.",
            "Esc — назад на любом экране. ← → листают подвкладки.",
            "↑ ↓ выбирают в списке. Пробел отмечает.",
            "Мышь: кликайте метки [1], [f], [c2], названия подвкладок и земель.",
            "Игра сохраняется сама после каждого действия. q с главного — выход.",
        ] {
            out.push(truncate_visible(line, width));
        }
        out
    }

    pub fn handle(&mut self, input: &str) {
        let line = input.trim();
        let tokens: Vec<String> = line.split_whitespace().map(|s| s.to_lowercase()).collect();
        if self.screen == Screen::Battle {
            self.handle_battle(&tokens);
            return;
        }
        self.message = None;
        if tokens.is_empty() {
            // Enter без ввода подтверждает выбор на экранах, где он есть
            match self.screen.clone() {
                Screen::Expeditions => self.trip_confirm(),
                Screen::World => self.handle_world("", &[]),
                Screen::Zones => self.handle_zones("", &[]),
                _ => {}
            }
            return;
        }
        let cmd = tokens[0].as_str();
        if cmd == "q" && self.screen == Screen::Main {
            self.running = false;
            return;
        }
        // «9» — помощь только на главном: на других экранах это номер в списке
        if cmd == "?" || cmd == "help" || (cmd == "9" && self.screen == Screen::Main) {
            if self.screen != Screen::Help {
                self.help_from = Some(self.screen.clone());
                self.screen = Screen::Help;
            }
            return;
        }
        if cmd == "b" || cmd == "back" {
            self.back();
            return;
        }
        // t1..t9 — переход на подвкладку (клик по метке в строке разделов)
        if let Some(rest) = cmd.strip_prefix('t') {
            if let Ok(n) = rest.parse::<usize>() {
                self.goto_tab(n);
                return;
            }
        }
        match self.screen.clone() {
            Screen::Main => self.handle_main(cmd, &tokens),
            Screen::Pets => self.handle_pets(cmd, &tokens),
            Screen::PetDetail(id) => self.handle_pet_detail(id, cmd, &tokens),
            Screen::Squad => self.handle_squad(cmd, &tokens),
            Screen::World => self.handle_world(cmd, &tokens),
            Screen::Zones => self.handle_zones(cmd, &tokens),
            Screen::Expeditions => self.handle_expeditions(cmd, &tokens),
            Screen::Home => self.handle_home(cmd, &tokens),
            Screen::Storage => self.handle_storage(cmd, &tokens),
            Screen::Kitchen => self.handle_kitchen(cmd, &tokens),
            Screen::Incubator => self.handle_incubator(cmd, &tokens),
            Screen::Deals => self.handle_deals(cmd, &tokens),
            Screen::Shop => self.handle_shop(cmd, &tokens),
            Screen::Feed(id) => self.handle_feed(id, cmd, &tokens),
            Screen::Altar => self.handle_altar(cmd, &tokens),
            Screen::Branch(id) => self.handle_branch(id, cmd, &tokens),
            Screen::Trek => self.handle_trek(cmd, &tokens),
            Screen::Mail => self.handle_mail(cmd, &tokens),
            Screen::Chronicle => {}
            Screen::Battle => {}
            Screen::Help => self.back(),
        }
    }

    /// «Назад» — один шаг вверх по дереву экранов. Работает с любого экрана:
    /// из боя не выйти (для этого есть `f`), из главного — никуда.
    pub fn back(&mut self) {
        if !self.input.is_empty() {
            self.input.clear();
            self.input_mode = false;
            return;
        }
        // внутри сборки похода Esc откатывает на шаг назад, а не выкидывает из экрана
        if matches!(self.screen, Screen::Expeditions) {
            match self.trip_step {
                TripStep::Pets => {
                    self.trip_members.clear();
                    self.trip_step = TripStep::Duration;
                    return;
                }
                TripStep::Duration => {
                    self.trip_step = TripStep::Route;
                    return;
                }
                TripStep::Route => {}
            }
        }
        self.screen = match self.screen.clone() {
            Screen::Main => return,
            Screen::Battle => return,
            Screen::PetDetail(id) if self.gs.pet(id).is_some() => Screen::Pets,
            Screen::PetDetail(_) => Screen::Pets,
            Screen::Feed(id) if self.gs.pet(id).is_some() => Screen::PetDetail(id),
            Screen::Feed(_) => Screen::Pets,
            Screen::Branch(id) if self.gs.pet(id).is_some() => Screen::PetDetail(id),
            Screen::Branch(_) => Screen::Pets,
            Screen::Pets => Screen::Main,
            Screen::Squad => Screen::Pets,
            Screen::Zones => Screen::World,
            Screen::Expeditions => Screen::World,
            Screen::Storage | Screen::Kitchen | Screen::Incubator => Screen::Home,
            // рынок и алтарь — вкладки раздела «Дела», туда и возвращаемся
            Screen::Shop | Screen::Altar => Screen::Deals,
            Screen::Trek => Screen::Expeditions,
            Screen::Mail => {
                if self.mail_open.take().is_some() {
                    return;
                }
                Screen::Main
            }
            Screen::Chronicle => Screen::Main,
            Screen::Help => self.help_from.clone().unwrap_or(Screen::Main),
            Screen::World | Screen::Home | Screen::Deals => Screen::Main,
        };
        self.message = None;
    }

    /// Переключение подвкладки внутри раздела. Если раздел из одной вкладки —
    /// переход на соседнюю вкладку соседнего раздела.
    pub fn switch_tab(&mut self, dir: i32) {
        let section = self.screen.section();
        if section == Section::None || matches!(self.screen, Screen::Battle) {
            return;
        }
        let tabs = Screen::tabs(section);
        let current = self.screen.tab();
        let Some(pos) = tabs.iter().position(|t| *t == current) else {
            return;
        };
        let len = tabs.len() as i32;
        let next = (pos as i32 + dir).rem_euclid(len) as usize;
        self.screen = Screen::go(tabs[next]);
    }

    /// Перейти на N-ю подвкладку текущего раздела.
    fn goto_tab(&mut self, n: usize) {
        let section = self.screen.section();
        if section == Section::None {
            return;
        }
        let tabs = Screen::tabs(section);
        if n == 0 || n > tabs.len() {
            return;
        }
        self.screen = Screen::go(tabs[n - 1]);
    }

    fn handle_main(&mut self, cmd: &str, _tokens: &[String]) {
        match cmd {
            "1" => self.screen = Screen::Pets,
            "2" => self.screen = Screen::Squad,
            "3" => self.screen = Screen::World,
            "4" => self.screen = Screen::Expeditions,
            "5" => {
                self.screen = Screen::Shop;
                self.shop_tab = ShopTab::Hourly;
            }
            "6" => self.screen = Screen::Home,
            "7" => self.screen = Screen::Altar,
            "8" => self.screen = Screen::Storage,
            "p" => {
                self.mail_open = None;
                self.screen = Screen::Mail;
            }
            "h" => self.screen = Screen::Chronicle,
            "9" => self.screen = Screen::Help,
            "b" | "" => {}
            _ => self.err("Неизвестная команда. Нажмите 9 для помощи.".to_string()),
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
            "b" => self.screen = Screen::Pets,
            "z" => self.zoom = !self.zoom,
            "f" => {
                self.screen = Screen::Feed(pet_id);
                self.message = None;
            }
            "d" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if n == 0 {
                    self.err("Использование: d НОМЕР_БЛЮДА".to_string());
                } else {
                    let r = self.gs.feed_dish(pet_id, n - 1);
                    self.report(r);
                }
            }
            _ if cmd.len() > 1 && cmd.starts_with('d') && cmd[1..].chars().all(|c| c.is_ascii_digit()) => {
                let n: usize = cmd[1..].parse().unwrap_or(0);
                if n > 0 {
                    let r = self.gs.feed_dish(pet_id, n - 1);
                    self.report(r);
                }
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
            "b" => self.screen = Screen::Pets,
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

    /// Карта: ↑/↓ выбирают землю, Enter или `w` ведут на арену.
    fn handle_world(&mut self, cmd: &str, _tokens: &[String]) {
        match cmd {
            "" | "w" => {
                let idx = self.zone_cursor.min(REGIONS.len().saturating_sub(1));
                self.zone_cursor = idx;
                self.screen = Screen::Zones;
            }
            _ => {
                // число = номер земли в списке
                if let Ok(n) = cmd.parse::<usize>() {
                    if (1..=REGIONS.len()).contains(&n) {
                        self.zone_cursor = n - 1;
                    } else {
                        self.err("Нет такой земли.".to_string());
                    }
                } else {
                    self.err("Стрелки — выбор земли, Enter — арена.".to_string());
                }
            }
        }
    }

    fn handle_zones(&mut self, cmd: &str, _tokens: &[String]) {
        match cmd {
            "" => {
                // Enter — бой с обычными мобами выбранной земли
                let z = self.zone_cursor.min(ZONES.len().saturating_sub(1));
                self.start_battle(z, BattleKind::Mobs);
            }
            "b" => self.screen = Screen::World,
            "w" => self.screen = Screen::World,
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    match n.checked_sub(1) {
                        Some(z) => self.start_battle(z, BattleKind::Mobs),
                        None => self.err("Нет такой зоны.".to_string()),
                    }
                } else {
                    self.err("Введите номер зоны или [b] для возврата.".to_string());
                }
            }
        }
    }

    /// Хозяйство: выбор подвкладки цифрами.
    fn handle_trek(&mut self, cmd: &str, _tokens: &[String]) {
        let now = now_secs();
        // в пути: выбираем тропу
        if let Some(trek) = self.gs.treks.first() {
            let trek_id = trek.id;
            let finished = trek.finished;
            if cmd == "x" {
                let r = self.gs.cancel_trek(trek_id);
                self.report(r);
                return;
            }
            if finished {
                if cmd.is_empty() || cmd == "enter" || cmd == "d" {
                    let r = self.gs.finish_trek(trek_id, now);
                    self.report(r);
                }
                return;
            }
            let pick = if cmd.is_empty() {
                None
            } else {
                cmd.parse::<usize>().ok().map(|n| n.saturating_sub(1))
            };
            match pick {
                Some(choice) => {
                    let r = self.gs.trek_step(trek_id, choice, now);
                    match r {
                        Ok(msg) => {
                            self.message = Some((msg, false));
                            self.flash = 2;
                        }
                        Err(e) => self.err(e),
                    }
                }
                None => self.err("Выберите тропу: 1, 2 или 3.".to_string()),
            }
            return;
        }
        // вне похода: выбор маршрута
        let total = crate::trek::ROUTES.len();
        match cmd {
            "up" | "k" => self.trek_cursor = self.trek_cursor.saturating_sub(1),
            "down" | "j" => self.trek_cursor = (self.trek_cursor + 1).min(total - 1),
            "" => {
                let r = self.gs.start_trek(self.trek_cursor, now);
                self.report(r);
            }
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    if n >= 1 && n <= total {
                        self.trek_cursor = n - 1;
                        let r = self.gs.start_trek(self.trek_cursor, now);
                        self.report(r);
                    } else {
                        self.err("Нет такого маршрута.".to_string());
                    }
                } else {
                    self.err("Выберите маршрут цифрой или Enter.".to_string());
                }
            }
        }
    }

    fn handle_mail(&mut self, cmd: &str, _tokens: &[String]) {
        let now = now_secs();
        if let Some(id) = self.mail_open {
            match cmd {
                "d" => {
                    let n = self.gs.clear_answered_mail();
                    self.mail_open = None;
                    self.message = Some((format!("Разобрано писем: {}.", n), false));
                }
                "" => {}
                _ => {
                    if let Ok(n) = cmd.parse::<usize>() {
                        let r = self.gs.answer_letter(id, n.saturating_sub(1), now);
                        self.report(r);
                    } else {
                        self.err("Ответьте цифрой 1, 2 или 3.".to_string());
                    }
                }
            }
            return;
        }
        match cmd {
            "d" => {
                let n = self.gs.clear_answered_mail();
                self.message = Some((format!("Разобрано писем: {}.", n), false));
            }
            "" => {}
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    if let Some(letter) = self.gs.mail.get(n.saturating_sub(1)) {
                        let id = letter.id;
                        self.gs.read_letter(id);
                        self.mail_open = Some(id);
                        self.mail_reply = 0;
                    } else {
                        self.err("Нет письма с таким номером.".to_string());
                    }
                } else {
                    self.err("Введите номер письма.".to_string());
                }
            }
        }
    }

    fn handle_home(&mut self, cmd: &str, _tokens: &[String]) {
        match cmd {
            "1" | "w" => self.screen = Screen::Storage,
            "2" | "e" => self.screen = Screen::Kitchen,
            "3" | "i" => self.screen = Screen::Incubator,
            _ => self.err("1 склад · 2 кухня · 3 инкубатор".to_string()),
        }
    }

    /// Кухня: готовка и кормление готовыми блюдами.
    fn handle_kitchen(&mut self, cmd: &str, tokens: &[String]) {
        // клик по [c3] и «c3» без пробела
        if let Some(rest) = cmd.strip_prefix('c') {
            if let Ok(n) = rest.parse::<usize>() {
                self.cook(n);
                return;
            }
        }
        if cmd == "c" {
            // без номера не ругаемся, а готовим первое доступное блюдо —
            // так кнопка «готовить» не упирается в «нет такого рецепта»
            let n = tokens
                .get(1)
                .and_then(|v| v.parse::<usize>().ok());
            match n {
                Some(n) => self.cook(n),
                None => self.cook_first_ready(),
            }
        }
    }

    /// Приготовить первое блюдо, на которое хватает продуктов.
    fn cook_first_ready(&mut self) {
        let ready = (0..DISHES.len()).find(|i| self.gs.can_cook(*i));
        match ready {
            Some(idx) => {
                let r = self.gs.cook(idx);
                self.report(r);
            }
            None => {
                // подсказываем ближайший рецепт: чего не хватает — видно сразу
                let closest = (0..DISHES.len())
                    .map(|i| (i, self.gs.dish_ready(i)))
                    .filter(|(_, r)| *r != crate::data::food::DishReady::Missing)
                    .min_by_key(|(i, _)| self.gs.dish_missing(*i).len());
                match closest {
                    Some((idx, _)) => {
                        let name = DISHES[idx].name;
                        let missing = self.gs.dish_missing(idx).join(", ");
                        self.err(format!(
                            "Ни на одно блюдо не хватает продуктов. Ближе всего «{}»: нужно {}.",
                            name, missing
                        ))
                    }
                    None => self.err(
                        "Продуктов нет совсем. Принесите их из далёкого похода."
                            .to_string(),
                    ),
                }
            }
        }
    }

    fn handle_deals(&mut self, cmd: &str, _tokens: &[String]) {
        match cmd {
            "1" | "s" => {
                self.screen = Screen::Shop;
                self.shop_tab = ShopTab::Hourly;
            }
            "2" | "a" | "r" => self.screen = Screen::Altar,
            _ => self.err("1 рынок · 2 алтарь".to_string()),
        }
    }

    fn start_battle(&mut self, zone_idx: usize, kind: crate::battle::BattleKind) {
        if zone_idx >= ZONES.len() {
            self.err("Нет такой зоны.".to_string());
            return;
        }
        match self.gs.start_battle(zone_idx, kind, now_secs()) {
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

    /// Поход: три шага по очереди. На каждом шаге можно кликать мышью,
    /// жать цифру или писать команду целиком (`n 1 2 1 3`).
    fn handle_expeditions(&mut self, cmd: &str, tokens: &[String]) {
        match cmd {
            "" => {
                // Enter без ввода: подтвердить текущий шаг
                self.trip_confirm();
            }
            "n" => {
                // быстрый путь для тех, кто уже знает синтаксис
                if tokens.len() < 4 {
                    self.err("Использование: n МАРШРУТ ДЛИТ ПИТОМЦЫ (например: n 1 2 1 3)".to_string());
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
                    self.err("Номера маршрута и длительности должны быть числами.".to_string());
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
                self.trip_send(kind, dur, members);
            }
            // k1 — забрать добычу, x1 — отменить поход
            "k" | "x" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                self.trip_claim_or_cancel(cmd, n);
            }
            // sN — вернуться на уже пройденный шаг сборки
            "s1" | "s2" | "s3" => {
                if let Ok(n) = cmd[1..].parse::<usize>() {
                    self.trip_goto_step(n);
                }
            }
            // «r 2», «d 1», «p 3» — то же самое, но с пробелом
            "r" | "d" | "p" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                match cmd {
                    "r" => self.trip_pick_route(n),
                    "d" => self.trip_pick_duration(n),
                    _ => self.trip_toggle_pet(n),
                }
            }
            "c" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if let Some(exp) = self.gs.expeditions.get(n.saturating_sub(1)) {
                    let id = exp.id;
                    let r = self.gs.cancel_expedition(id);
                    self.report(r);
                } else {
                    self.err("Нет такого похода.".to_string());
                }
            }
            _ => {
                // rN — маршрут, dN — длительность, pN — питомец в составе
                if let Some(rest) = cmd.strip_prefix('r') {
                    if let Ok(n) = rest.parse::<usize>() {
                        self.trip_pick_route(n);
                        return;
                    }
                }
                if let Some(rest) = cmd.strip_prefix('d') {
                    if let Ok(n) = rest.parse::<usize>() {
                        self.trip_pick_duration(n);
                        return;
                    }
                }
                if let Some(rest) = cmd.strip_prefix('p') {
                    if let Ok(n) = rest.parse::<usize>() {
                        self.trip_toggle_pet(n);
                        return;
                    }
                }
                if let Some(rest) = cmd.strip_prefix('k') {
                    if let Ok(n) = rest.parse::<usize>() {
                        self.trip_claim_or_cancel("k", n);
                        return;
                    }
                }
                if let Some(rest) = cmd.strip_prefix('x') {
                    if let Ok(n) = rest.parse::<usize>() {
                        self.trip_claim_or_cancel("x", n);
                        return;
                    }
                }
                // цифра выбирает на текущем шаге, а если поход готов — забирает его
                if let Ok(n) = cmd.parse::<usize>() {
                    match self.trip_step {
                        TripStep::Route => self.trip_pick_route(n),
                        TripStep::Duration => self.trip_pick_duration(n),
                        TripStep::Pets => self.trip_toggle_pet(n),
                    }
                }
            }
        }
    }

    /// Забрать добычу (`k`) или отменить поход (`x`) по номеру из списка.
    fn trip_claim_or_cancel(&mut self, what: &str, n: usize) {
        let Some(exp) = self.gs.expeditions.get(n.saturating_sub(1)) else {
            self.err("Нет такого похода.".to_string());
            return;
        };
        let id = exp.id;
        let r = if what == "k" {
            self.gs.claim_expedition(id, now_secs())
        } else {
            self.gs.cancel_expedition(id)
        };
        self.report(r);
    }

    /// Вернуться на пройденный шаг сборки (клик по «крошке»).
    fn trip_goto_step(&mut self, n: usize) {
        let current = match self.trip_step {
            TripStep::Route => 1,
            TripStep::Duration => 2,
            TripStep::Pets => 3,
        };
        if n == 0 || n >= current {
            return;
        }
        self.trip_step = match n {
            1 => TripStep::Route,
            2 => TripStep::Duration,
            _ => TripStep::Pets,
        };
        if n == 1 {
            self.trip_members.clear();
        }
    }

    fn trip_pick_route(&mut self, n: usize) {
        if n == 0 || n > EXPEDITIONS.len() {
            self.err("Нет такого маршрута.".to_string());
            return;
        }
        self.trip_route = n - 1;
        self.trip_step = TripStep::Duration;
    }

    fn trip_pick_duration(&mut self, n: usize) {
        if n == 0 || n > EXPEDITION_DURATIONS.len() {
            self.err("Нет такой длительности.".to_string());
            return;
        }
        self.trip_dur = n - 1;
        self.trip_step = TripStep::Pets;
    }

    /// Пробел на шаге состава: отметить питомца под стрелкой ↑/↓.
    fn trip_toggle_cursor(&mut self) {
        if self.trip_step != TripStep::Pets {
            return;
        }
        let n = self.pet_cursor + 1;
        self.trip_toggle_pet(n);
    }

    fn trip_toggle_pet(&mut self, n: usize) {
        let Some(pet) = self.gs.pets.get(n.saturating_sub(1)) else {
            self.err("Нет такого питомца.".to_string());
            return;
        };
        let id = pet.id;
        if let Some(pos) = self.trip_members.iter().position(|x| *x == id) {
            self.trip_members.remove(pos);
            return;
        }
        if let Err(err) = pet.can_expedition() {
            self.err(err.to_string());
            return;
        }
        if self.gs.pets_on_expedition().contains(&id) {
            self.err("Этот питомец уже в походе.".to_string());
            return;
        }
        self.trip_members.push(id);
    }

    /// Enter на текущем шаге: подтвердить выбор и перейти дальше.
    fn trip_confirm(&mut self) {
        match self.trip_step {
            TripStep::Route => self.trip_step = TripStep::Duration,
            TripStep::Duration => self.trip_step = TripStep::Pets,
            TripStep::Pets => {
                if self.trip_members.is_empty() {
                    self.err("Отметьте хотя бы одного питомца.".to_string());
                    return;
                }
                let route = self.trip_route;
                let dur = self.trip_dur;
                let members = self.trip_members.clone();
                self.trip_send(route, dur, members);
            }
        }
    }

    fn trip_send(&mut self, kind: usize, dur: usize, members: Vec<u64>) {
        let r = self.gs.start_expedition(kind, dur, members, now_secs());
        match r {
            Ok(msg) => {
                self.message = Some((msg, false));
                self.trip_step = TripStep::Route;
                self.trip_members.clear();
            }
            Err(err) => self.message = Some((err, true)),
        }
    }

    fn handle_shop(&mut self, cmd: &str, tokens: &[String]) {
        match cmd {
            "b" => self.screen = Screen::Deals,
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
            "b" => self.screen = Screen::Home,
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
                    self.err("1-9 вылупить · u N ускорить · Esc назад".to_string());
                }
            }
        }
    }

    fn handle_storage(&mut self, cmd: &str, tokens: &[String]) {
        match cmd {
            "b" => self.screen = Screen::Home,
            "c" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                self.cook(n);
            }
            _ => {
                // клик по метке [c3]
                if let Some(rest) = cmd.strip_prefix('c') {
                    if let Ok(n) = rest.parse::<usize>() {
                        self.cook(n);
                    }
                }
            }
        }
    }

    fn cook(&mut self, n: usize) {
        if n == 0 || n > DISHES.len() {
            self.err("Нет такого рецепта.".to_string());
            return;
        }
        let r = self.gs.cook(n - 1);
        self.report(r);
    }

    /// Кухня: рецепты, что можно приготовить из текущих продуктов,
    /// и готовые блюда в запасе.
    fn view_kitchen(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        out.push(section("Кухня", width));
        // чего сколько лежит по категориям
        let mut avail = String::new();
        for cat in FoodCategory::ALL.iter().copied() {
            let n: u32 = FOODS
                .iter()
                .enumerate()
                .filter(|(_, f)| f.category == cat)
                .map(|(i, _)| gs.player.inventory.food_count(i))
                .sum();
            if n > 0 {
                avail.push_str(&c(format!(" {} {}", cat.name(), n), cat.color()));
            }
        }
        if avail.is_empty() {
            out.push(c(
                "Продуктов нет. Их приносят походы и продаёт рынок.",
                YELLOW,
            ));
        } else {
            out.push(format!("{} {}", c("На складе:", DARKGRAY), avail));
        }
        out.push(String::new());
        out.push(section("Что можно приготовить", width));
        let cooked = gs.player.inventory.total_dishes();
        if cooked > 0 {
            out.push(dim(format!(
                "Готовых блюд в запасе: {}. Скормить их можно в карточке питомца (d).",
                cooked
            )));
        } else {
            out.push(dim(
                "Готовое блюдо кормится из карточки питомца (d) — оно даёт больше радости, чем сырой продукт.",
            ));
        }
        out.push(String::new());
        for (i, dish) in DISHES.iter().enumerate() {
            let ready = gs.dish_ready(i);
            let stock = gs.player.inventory.dish_count(i);
            // светофор: зелёный — всё есть, жёлтый — часть, красный — ничего
            let tone = ready.color();
            let req: Vec<String> = crate::data::food::dish_requirements(dish)
                .into_iter()
                .map(|(idx, need)| {
                    let have = gs.player.inventory.food_count(idx);
                    let name = crate::data::FOODS
                        .get(idx)
                        .map(|f| f.name)
                        .unwrap_or("?");
                    if have >= need {
                        c(format!("{}×{}", name, need), tone)
                    } else {
                        // недостачу видно прямо в рецепте
                        c(format!("{}×{} (есть {})", name, need, have), RED)
                    }
                })
                .collect();
            let label = c(format!("[c{}]", i + 1), inner_tone(ready));
            let name = c(format!("{} {}", ready.mark(), dish.name), tone);
            let stock_note = if stock > 0 {
                c(format!("  в запасе ×{}", stock), GREEN)
            } else {
                String::new()
            };
            out.push(truncate_visible(
                &format!("{} {}  {}{}", label, pad_right(&name, 24), req.join(&dim(" + ")), stock_note),
                width,
            ));
            out.push(format!(
                "      {}",
                dim(format!(
                    "сытость +{}, радость +{}, здоровье +{}, связь +{}",
                    dish.satiety, dish.joy, dish.health, dish.bond
                ))
            ));
        }
        out.push(String::new());
        out.push(format!(
            "{} {}   {} {}   {} {}",
            c("●", "\x1b[38;5;114m"),
            dim("всё есть"),
            c("◐", "\x1b[38;5;221m"),
            dim("часть есть"),
            c("○", RED),
            dim("продуктов нет")
        ));
        out
    }

    fn view_feed(&self, pet_id: u64, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let mut out = Vec::new();
        let Some(pet) = gs.pet(pet_id) else {
            out.push(c("Питомец не найден.", RED));
            return out;
        };
        out.push(section(
            &format!("Кормление: {}", pet.display_name()),
            width,
        ));
        let (cat, item) = pet.favorite_food();
        out.push(format!(
            "{} {} {} · {} {} {}",
            c("Любит:", GRAY),
            c(cat.name(), cat.color()),
            dim("(в целом)"),
            c("обожает:", GRAY),
            c(item.name, cat.color()),
            dim("(особенно)")
        ));
        let hate_food = pet.hated_food();
        out.push(format!(
            "{} {}",
            c("Не выносит:", GRAY),
            c(hate_food.name, RED)
        ));
        out.push(format!(
            "{} {} {}",
            c("Сытость", GRAY),
            bar(pet.care.satiety, 100.0, 18, YELLOW),
            c(format!("{:.0}", pet.care.satiety), YELLOW)
        ));
        out.push(String::new());
        let list = owned_foods(gs, pet);
        if list.is_empty() {
            out.push(c(
                "Продуктов нет — отправьте отряд в поход или загляните в магазин.",
                YELLOW,
            ));
        } else {
            for (n, idx) in list.iter().enumerate() {
                let f = &FOODS[*idx];
                let count = gs.player.inventory.food_count(*idx);
                let mark = if *idx == pet.fav_item as usize {
                    c(" ★ обожает", GOLD)
                } else if f.category == pet.fav_category {
                    c(" ♥ любит", PINK)
                } else {
                    String::new()
                };
                out.push(format!(
                    "{} {} {} {}",
                    c(format!("[{}]", n + 1), DARKGRAY),
                    pad_right(&c(f.name, f.category.color()), 18),
                    dim(format!(
                        "×{} · {} · +{:.0} сыт, +{:.0} радости",
                        count,
                        f.category.name(),
                        f.satiety,
                        f.joy
                    )),
                    mark
                ));
            }
        }
        out.push(String::new());
        out.push(dim(
            "Введите номер и нажмите Enter (или кликните по метке). [b] — назад.",
        ));
        out
    }

    fn handle_feed(&mut self, pet_id: u64, cmd: &str, _tokens: &[String]) {
        if cmd == "b" {
            self.screen = Screen::PetDetail(pet_id);
            return;
        }
        if let Ok(n) = cmd.parse::<usize>() {
            let Some(pet) = self.gs.pet(pet_id).cloned() else {
                self.screen = Screen::Pets;
                return;
            };
            let list = owned_foods(&self.gs, &pet);
            if n == 0 || n > list.len() {
                self.err("Нет такого продукта.".to_string());
                return;
            }
            let r = self.gs.feed_food(pet_id, list[n - 1]);
            self.report(r);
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
            app.screen = Screen::Storage;
            frames.push(("Склад и кухня".to_string(), app.render()));
            app.screen = Screen::Feed(gs.pets[0].id);
            frames.push(("Кормление".to_string(), app.render()));
            app.screen = Screen::Altar;
            frames.push(("Алтарь".to_string(), app.render()));
            if let Some(pet) = gs
                .pets
                .iter()
                .find(|p| p.stage == 4 && !p.species().branches.is_empty())
            {
                app.screen = Screen::Branch(pet.id);
                frames.push(("Светлая ветка".to_string(), app.render()));
            }
            app.screen = Screen::Trek;
            frames.push(("Далёкий поход".to_string(), app.render()));
            app.screen = Screen::Mail;
            frames.push(("Почта".to_string(), app.render()));
            app.screen = Screen::Chronicle;
            frames.push(("Хроника".to_string(), app.render()));
        }
        frames
    }

    // ------------------------------------------------------- интерактив ---

    /// Запуск с мышью и мгновенными клавишами. Если терминал не подходит,
    /// откатывается к построчному вводу.
    pub fn run_tui(&mut self) -> io::Result<()> {
        let Some(mut term) = Terminal::enter(true) else {
            return self.run();
        };
        self.tui = true;
        let (mut rows, mut cols) = Terminal::size();
        let rx = tui::spawn_reader();
        let mut parser = tui::Parser::new();
        let mut last_save = Instant::now();
        let mut last_size_check = Instant::now();
        loop {
            let now = now_secs();
            self.gs.tick(now);
            if self.autosave && last_save.elapsed().as_secs() >= 5 {
                let _ = save_game(&self.gs, &self.save_path);
                last_save = Instant::now();
            }
            // Размер терминала может измениться в любой момент: спрашиваем
            // консоль раз в четверть секунды, а рисуем только при изменении
            // или когда что-то произошло — иначе кадр устаревает.
            if last_size_check.elapsed().as_millis() >= 250 {
                last_size_check = Instant::now();
                if let Some((r, c)) = Terminal::size_live() {
                    let (r, c) = (r.max(10), c.max(20));
                    if (r, c) != (rows, cols) {
                        rows = r;
                        cols = c;
                    }
                }
            }
            std::env::set_var("COLUMNS", cols.to_string());
            std::env::set_var("LINES", rows.to_string());
            self.draw_tui(rows, cols);
            if !self.running {
                break;
            }
            match rx.recv_timeout(Duration::from_millis(170)) {
                Ok(bytes) if bytes.is_empty() => {
                    self.running = false;
                    break;
                }
                Ok(bytes) => {
                    for ev in parser.feed(&bytes) {
                        self.on_event(ev);
                    }
                    self.anim_frame = self.anim_frame.wrapping_add(1);
                    self.flash = self.flash.saturating_sub(1);
                    if !self.running {
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.anim_frame = self.anim_frame.wrapping_add(1);
                    self.flash = self.flash.saturating_sub(1);
                    if let Some((_, left)) = &mut self.banner {
                        *left = left.saturating_sub(1);
                        if *left == 0 {
                            self.banner = None;
                        }
                    }
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.running = false;
                    break;
                }
            }
        }
        term.leave();
        let _ = save_game(&self.gs, &self.save_path);
        Ok(())
    }

    /// Пересобрать карту кликабельных меток по текущему кадру.
    fn refresh_hotspots(&mut self) {
        // Кадр рисовался под `last_cols`, значит и метки размечаем по нему:
        // иначе при живом изменении размера окна клик уходит в чужую кнопку.
        let text = self.render_at(crate::ui::fmt::width_for(self.last_cols));
        let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
        let hot = hotspots_for(&self.screen, &lines);
        let rows = self.last_rows.max(6);
        let max = rows.saturating_sub(2).max(6);
        let start = self.scroll.min(lines.len().saturating_sub(max));
        self.last_hotspots = hot
            .into_iter()
            .filter(|h| h.y >= start && h.y < start + max)
            .map(|mut h| {
                h.y -= start;
                h
            })
            .collect();
    }

    fn draw_tui(&mut self, rows: usize, cols: usize) {
        self.last_rows = rows;
        // метки кликов потом считаются по этой же ширине
        self.last_cols = cols;
        // ширина колонки хроники зависит от терминала: на узком она мешала бы
        self.chronicle_w = if cols >= 130 {
            46
        } else if cols >= 104 {
            34
        } else {
            0
        };
        // ширину берём из фактического размера окна, а не из COLUMNS: между
        // обновлением переменной и этим кадром размер мог уже измениться
        let text = self.render_at(crate::ui::fmt::width_for(cols));
        let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
        let max = rows.saturating_sub(2).max(6);
        let max_scroll = lines.len().saturating_sub(max);
        if self.scroll > max_scroll {
            self.scroll = max_scroll;
        }
        let start = self.scroll;
        let end = (start + max).min(lines.len());
        let mut out = String::new();
        out.push_str("\x1b[H");
        for line in &lines[start..end] {
            out.push_str("\x1b[K");
            out.push_str(line);
            out.push_str("\r\n");
        }
        for _ in end - start..max {
            out.push_str("\x1b[K\r\n");
        }
        out.push_str("\x1b[K");
        if let Some(banner) = &self.banner {
            out.push_str(&c(banner.0.as_str(), GOLD));
        } else {
            out.push_str(&format!(
                "{} {}{}",
                c("›", CYAN),
                self.input,
                if self.input_mode {
                    c("▏", CYAN)
                } else {
                    String::new()
                }
            ));
            out.push_str(&format!(
                "   {}",
                dim("Enter — выполнить · Esc — сброс · клик мышью · q — выход")
            ));
        }
        out.push_str("\x1b[J");
        tui::draw(&out);
        self.refresh_hotspots();
    }

    /// Прогон события интерфейса из тестов (клавиша, клик).
    pub fn on_event_for_test(&mut self, ev: tui::Event) {
        self.on_event(ev);
    }

    fn on_event(&mut self, ev: tui::Event) {
        match ev {
            tui::Event::Key(Key::Char(ch)) => {
                if ch == ' ' && matches!(self.screen, Screen::Expeditions) {
                    self.trip_toggle_cursor();
                } else {
                    self.key_char(ch);
                }
            }
            tui::Event::Key(Key::Enter) => self.submit_input(),
            tui::Event::Key(Key::Esc) => {
                if !self.input.is_empty() {
                    self.input.clear();
                    self.input_mode = false;
                } else if matches!(self.screen, Screen::Battle) {
                    self.dispatch("");
                } else {
                    self.dispatch("b");
                }
            }
            tui::Event::Key(Key::Backspace) => {
                self.input.pop();
                if self.input.is_empty() {
                    self.input_mode = false;
                }
            }
            tui::Event::Key(Key::Tab) => self.switch_tab(1),
            tui::Event::Key(Key::Left) => self.arrow(-1),
            tui::Event::Key(Key::Right) => self.arrow(1),
            tui::Event::Key(Key::Up) => {
                if matches!(self.screen, Screen::World | Screen::Zones | Screen::Expeditions) {
                    self.move_cursor(-1);
                } else {
                    self.scroll = self.scroll.saturating_sub(2);
                }
            }
            tui::Event::Key(Key::Down) => {
                if matches!(self.screen, Screen::World | Screen::Zones | Screen::Expeditions) {
                    self.move_cursor(1);
                } else {
                    self.scroll += 2;
                }
            }
            tui::Event::Key(Key::PageUp) => self.scroll = self.scroll.saturating_sub(10),
            tui::Event::Key(Key::PageDown) => self.scroll += 10,
            tui::Event::Scroll(d) => {
                if d < 0 {
                    self.scroll = self.scroll.saturating_sub(1);
                } else {
                    self.scroll += 1;
                }
            }
            tui::Event::Click(x, y) => self.click_at(x, y),
            tui::Event::Eof => self.running = false,
            _ => {}
        }
    }

    /// Стрелка влево/вправо листает подвкладки на любом экране — одно
    /// и то же действие везде. Выбор земли и походов живёт на ↑/↓.
    fn arrow(&mut self, dir: i32) {
        if !self.input.is_empty() {
            return;
        }
        self.switch_tab(dir);
    }

    /// Стрелка вверх/вниз двигает курсор выбора в текущем списке.
    fn move_cursor(&mut self, dir: i32) {
        if !self.input.is_empty() {
            return;
        }
        match self.screen {
            Screen::World | Screen::Zones => {
                let len = REGIONS.len() as i32;
                let cur = self.zone_cursor as i32;
                self.zone_cursor = (cur + dir).rem_euclid(len) as usize;
            }
            Screen::Expeditions => match self.trip_step {
                TripStep::Route => {
                    let len = EXPEDITIONS.len() as i32;
                    self.trip_route = (self.trip_route as i32 + dir).rem_euclid(len) as usize;
                }
                TripStep::Duration => {
                    let len = EXPEDITION_DURATIONS.len() as i32;
                    self.trip_dur = (self.trip_dur as i32 + dir).rem_euclid(len) as usize;
                }
                TripStep::Pets => {
                    // по шагу состава курсор ходит по списку питомцев
                    if self.gs.pets.is_empty() {
                        return;
                    }
                    let len = self.gs.pets.len() as i32;
                    self.pet_cursor = (self.pet_cursor as i32 + dir).rem_euclid(len) as usize;
                }
            },
            _ => {}
        }
    }

    fn key_char(&mut self, ch: char) {
        if self.input_mode {
            if !ch.is_control() {
                self.input.push(ch);
            }
            return;
        }
        if ch == 'q' && matches!(self.screen, Screen::Main) {
            self.running = false;
            return;
        }
        if ch.is_ascii_digit() && matches!(self.screen, Screen::Feed(_)) {
            self.input.push(ch);
            self.input_mode = true;
            return;
        }
        if ch.is_alphabetic() && needs_argument(&self.screen, &ch.to_string()) {
            // команде нужен аргумент — открываем строку ввода, а не шлём её пустой
            self.input = format!("{} ", ch);
            self.input_mode = true;
            return;
        }
        if ch.is_ascii_digit() || self.is_instant(ch) {
            self.dispatch(&ch.to_string());
        } else if ch.is_alphabetic() {
            self.input = format!("{} ", ch);
            self.input_mode = true;
        }
    }

    fn is_instant(&self, ch: char) -> bool {
        match &self.screen {
            Screen::Main => "qb?ph".contains(ch),
            Screen::Pets => "b?".contains(ch),
            Screen::PetDetail(_) => "fwptmscegzb".contains(ch),
            Screen::Squad => "bac".contains(ch),
            Screen::World => "b".contains(ch),
            Screen::Zones => "bwr".contains(ch),
            Screen::Battle => "fbsi".contains(ch),
            Screen::Expeditions => ch.is_ascii_digit() || "bnc".contains(ch),
            Screen::Home => "b".contains(ch),
            Screen::Storage => "bc".contains(ch),
            Screen::Kitchen => "bc".contains(ch),
            Screen::Incubator => "bsu".contains(ch),
            Screen::Deals => "b".contains(ch),
            Screen::Shop => "hdsb".contains(ch),
            Screen::Feed(_) => "b".contains(ch),
            Screen::Altar => "bre".contains(ch),
            Screen::Branch(_) => "b".contains(ch),
            Screen::Trek => "bx".contains(ch) || ch.is_ascii_digit(),
            Screen::Mail => "bd".contains(ch) || ch.is_ascii_digit(),
            Screen::Chronicle => "b".contains(ch),
            Screen::Help => "b".contains(ch),
        }
    }

    fn submit_input(&mut self) {
        let cmd = self.input.trim().to_string();
        self.input.clear();
        self.input_mode = false;
        if cmd.is_empty() {
            // Enter подтверждает выбор: в бою — ход, в походе — шаг,
            // на карте — переход на арену, на арене — бой.
            // Далёкий поход живёт на пустом Enter: там либо «идти по тропе»,
            // либо начать маршрут из списка — без этого Enter молчал.
            if matches!(
                self.screen,
                Screen::Battle
                    | Screen::Expeditions
                    | Screen::World
                    | Screen::Zones
                    | Screen::Trek
            ) {
                self.dispatch("");
            }
            return;
        }
        self.dispatch(&cmd);
    }

    fn dispatch(&mut self, cmd: &str) {
        self.handle(cmd);
        self.scroll = 0;
        self.anim_frame = self.anim_frame.wrapping_add(1);
        self.flash = self.flash.saturating_sub(1);
        if self.autosave {
            let _ = save_game(&self.gs, &self.save_path);
        }
    }

    fn click_at(&mut self, x: u16, y: u16) {
        let row = y.saturating_sub(1) as usize;
        let col = x as usize;
        // Считаем цели заново по текущему состоянию: если кадр ещё не
        // перерисован после смены экрана, старый список увёл бы клик
        // в чужую кнопку — на Windows это выглядело как «случайные действия».
        self.refresh_hotspots();
        let hit = self
            .last_hotspots
            .iter()
            .find(|h| h.y == row && col >= h.x0 && col <= h.x1)
            .map(|h| h.cmd.clone());
        if let Some(cmd) = hit {
            if cmd.ends_with(' ') {
                self.input = cmd;
                self.input_mode = true;
            } else {
                self.dispatch(&cmd);
            }
        }
    }

    fn event_banner(&self, width: usize) -> Vec<String> {
        let now = now_secs();
        match self.gs.event {
            Some(ev) if ev.is_active(now) => {
                let def = ev.def();
                let elements: Vec<String> = def
                    .elements
                    .iter()
                    .map(|e| c(e.name(), e.color()))
                    .collect();
                let line = format!(
                    "{} {} · {} · {}: урон ×{:.2}, опыт ×{:.1}, энергия +{}",
                    c("☁", CYAN),
                    c(def.name, CYAN),
                    c(fmt_len(ev.remaining(now)), GRAY),
                    elements.join(", "),
                    crate::events::DMG_BONUS,
                    crate::events::XP_BONUS,
                    crate::events::ENERGY_BONUS
                );
                vec![truncate_visible(&line, width)]
            }
            _ => {
                let wait = self.gs.next_event_roll.saturating_sub(now);
                let line = format!(
                    "{} {}",
                    c("☀", GRAY),
                    dim(if wait > 0 {
                        format!("мир спокоен · событие возможно через {}", fmt_len(wait))
                    } else {
                        "мир спокоен · событие может начаться в любой момент".to_string()
                    })
                );
                vec![truncate_visible(&line, width)]
            }
        }
    }

    fn view_altar(&self, width: usize) -> Vec<String> {
        let gs = &self.gs;
        let now = now_secs();
        let mut out = Vec::new();
        out.push(section("Алтарь", width));

        out.push(section("Скрещивание", width));
        out.push(dim(
            "Разнополые питомцы «в рассвете сил» дают яйцо. 25% — пустое, дети наследуют силу, у пары не больше двух детей, перерыв 24 часа. Родители и братья/сёстры не скрещиваются.",
        ));
        let ready = if now >= gs.breeding_ready_at {
            c("готов", GREEN)
        } else {
            c(
                format!("через {}", fmt_len(gs.breeding_ready_at - now)),
                YELLOW,
            )
        };
        out.push(format!(
            "{} {}   {} {}   {} {}   {} {}",
            c("Стоимость:", GRAY),
            c("8 ✧ + 5 ✦", MAGENTA),
            c("Алтарь:", GRAY),
            ready,
            c("Кристаллы:", GRAY),
            gs.player.inventory.count(Resource::Crystal),
            c("Эссенция:", GRAY),
            gs.player.inventory.count(Resource::Essence)
        ));
        out.push(String::new());
        for (i, pet) in gs.pets.iter().enumerate() {
            let stage_ok = pet.stage >= 4;
            let selected = self.breed_a == Some(pet.id);
            let mark = if selected {
                c("[выбран]", GOLD)
            } else if stage_ok {
                c("[ готов ]", GREEN)
            } else {
                c("[ юн ]", DARKGRAY)
            };
            out.push(format!(
                "{} {} {} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                mark,
                c(
                    pet.sex.symbol(),
                    if pet.sex == crate::pet::Sex::Female {
                        PINK
                    } else {
                        BLUE
                    }
                ),
                pad_right(&c(pet.display_name(), pet.element().color()), 20),
                dim(format!(
                    "ур.{} · {} · {} · наследие {:+.0}%",
                    pet.level,
                    stage_name(pet.stage),
                    pet.element().name(),
                    pet.lineage * 100.0
                ))
            ));
        }
        if let Some(a) = self.breed_a {
            if let Some(p) = gs.pet(a) {
                out.push(dim(format!(
                    "Выбран {}: нажмите номер второго питомца — или тот же номер, чтобы снять выбор.",
                    p.display_name()
                )));
            }
        }

        out.push(String::new());
        out.push(section("Ритуал стихии", width));
        out.push(format!(
            "{} {}   {} {}   {} {}",
            c("Стоимость:", GRAY),
            c("6 ✧ + 4 ✦ + 300 ¤", MAGENTA),
            c("Алтарь:", GRAY),
            if now >= gs.ritual_ready_at {
                c("готов", GREEN)
            } else {
                c(
                    format!("через {}", fmt_len(gs.ritual_ready_at - now)),
                    YELLOW,
                )
            },
            c("Активное событие:", GRAY),
            match gs.event {
                Some(ev) if ev.is_active(now) => c(ev.def().name, CYAN),
                _ => dim("нет"),
            }
        ));
        out.push(String::new());
        for (i, ev) in EVENTS.iter().enumerate() {
            let elements: Vec<String> =
                ev.elements.iter().map(|e| c(e.name(), e.color())).collect();
            let line = format!(
                "{} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                pad_right(&c(ev.name, CYAN), 22),
                dim(format!("{} — {}", elements.join(" + "), ev.desc))
            );
            out.push(truncate_visible(&line, width));
        }
        out
    }

    fn view_branch(&self, pet_id: u64, width: usize) -> Vec<String> {
        let mut out = Vec::new();
        let Some(pet) = self.gs.pet(pet_id) else {
            out.push(c("Питомец не найден.", RED));
            return out;
        };
        out.push(section("Светлая ветка", width));
        out.push(c(
            "Легендарный питомец на пороге прайм-формы может сменить стихию!",
            GOLD,
        ));
        out.push(String::new());
        out.push(format!(
            "{} {}",
            c("Питомец:", GRAY),
            c(pet.display_name(), pet.element().color())
        ));
        out.push(format!(
            "{} {} · {} · ур. {}",
            c("Вид:", GRAY),
            pet.species_name(),
            c(pet.species().rarity.name(), pet.species().rarity.color()),
            pet.level
        ));
        out.push(String::new());
        let options = self.gs.branch_options(pet_id);
        for (i, el) in options.iter().enumerate() {
            let abilities: Vec<&str> = crate::data::abilities::ABILITIES
                .iter()
                .filter(|a| a.element == *el && !a.hate_only)
                .map(|a| a.name)
                .collect();
            out.push(format!(
                "{} {} {}",
                c(format!("[{}]", i + 1), DARKGRAY),
                pad_right(&c(el.name(), el.color()), 18),
                dim(format!("приёмы: {}", abilities.join(", ")))
            ));
        }
        out.push(String::new());
        let (cr, es) = pet.evolution_cost();
        let mut cost = Vec::new();
        if cr > 0 {
            cost.push(plural(cr as u64, "кристалл", "кристалла", "кристаллов"));
        }
        if es > 0 {
            cost.push(plural(es as u64, "эссенция", "эссенции", "эссенции"));
        }
        out.push(format!(
            "{} {}",
            c("Стоимость эволюции:", GRAY),
            if cost.is_empty() {
                "ничего".to_string()
            } else {
                cost.join(" и ")
            }
        ));
        out.push(String::new());
        out.push(dim(
            "Выбор окончательный: стихия прайм-формы останется такой навсегда.",
        ));
        out
    }

    fn handle_altar(&mut self, cmd: &str, tokens: &[String]) {
        let now = now_secs();
        match cmd {
            "b" => {
                if tokens.len() >= 3 {
                    let a = tokens[1]
                        .parse::<usize>()
                        .ok()
                        .and_then(|v| v.checked_sub(1));
                    let b = tokens[2]
                        .parse::<usize>()
                        .ok()
                        .and_then(|v| v.checked_sub(1));
                    if let (Some(a), Some(b)) = (a, b) {
                        let ids: Vec<u64> = self.gs.pets.iter().map(|p| p.id).collect();
                        if let (Some(&pa), Some(&pb)) = (ids.get(a), ids.get(b)) {
                            let r = self.gs.breed(pa, pb, now);
                            self.breed_a = None;
                            self.report(r);
                            return;
                        }
                    }
                    self.err("Использование: b НОМЕР_1 НОМЕР_2".to_string());
                } else {
                    self.screen = Screen::Deals;
                }
            }
            "r" => {
                let n = tokens
                    .get(1)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if n == 0 || n > EVENTS.len() {
                    self.err("Использование: r НОМЕР_СОБЫТИЯ".to_string());
                    return;
                }
                let element = EVENTS[n - 1].elements[0];
                let r = self.gs.summon_event(element, now);
                self.report(r);
            }
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    let ids: Vec<u64> = self.gs.pets.iter().map(|p| p.id).collect();
                    let Some(&id) = ids.get(n.saturating_sub(1)) else {
                        self.err("Нет питомца с таким номером.".to_string());
                        return;
                    };
                    match self.breed_a {
                        None => {
                            self.breed_a = Some(id);
                            let name = self
                                .gs
                                .pet(id)
                                .map(|p| p.display_name().to_string())
                                .unwrap_or_default();
                            self.message =
                                Some((format!("Выбран {}. Теперь второй питомец.", name), false));
                        }
                        Some(a) if a == id => {
                            self.breed_a = None;
                            self.message = Some(("Выбор снят.".to_string(), false));
                        }
                        Some(a) => {
                            let r = self.gs.breed(a, id, now);
                            self.breed_a = None;
                            self.report(r);
                        }
                    }
                } else {
                    self.err("1-9 выбрать питомца · b A B скрестить · r N ритуал".to_string());
                }
            }
        }
    }

    fn handle_branch(&mut self, pet_id: u64, cmd: &str, _tokens: &[String]) {
        match cmd {
            "b" => self.screen = Screen::PetDetail(pet_id),
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    let options = self.gs.branch_options(pet_id);
                    if n == 0 || n > options.len() {
                        self.err("Нет такого варианта.".to_string());
                        return;
                    }
                    let element = options[n - 1];
                    let r = self.gs.evolve_pet_with(pet_id, Some(element));
                    if r.is_ok() {
                        self.banner = Some(("✦ СВЕТЛАЯ ВЕТКА ✦".to_string(), 6));
                        self.flash = 3;
                        self.screen = Screen::PetDetail(pet_id);
                    }
                    self.report(r);
                } else {
                    self.err("Введите номер стихии или b для отмены.".to_string());
                }
            }
        }
    }
}

/// Две колонки: основная часть и узкое окошко справа.
/// Блоки могут быть разной высоты — правый добивается пустыми строками.
fn side_by_side(main: &[String], side: &[String], main_w: usize) -> Vec<String> {
    let n = main.len().max(side.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let l = main.get(i).cloned().unwrap_or_default();
        let r = side.get(i).cloned().unwrap_or_default();
        if r.is_empty() {
            out.push(l);
        } else {
            // Строка тела обязана уложиться в main_w, иначе она заедет под
            // колонку хроники: pad станет нулём и текст склеится вплотную.
            let l = crate::ui::fmt::truncate_visible(&l, main_w);
            let pad = main_w.saturating_sub(crate::ui::fmt::visible_len(&l));
            out.push(format!("{}{} {}", l, " ".repeat(pad), r));
        }
    }
    out
}

/// Упаковать подсказки в строки по ширине окна.
///
/// Подсказки нельзя обрезать: «1 питомцы · … · 8 склад» урезанное до «8 скл…»
/// не говорит новичку ничего. Разделитель — «·», а очень длинная одиночная
/// подсказка обрезается уже как крайний случай.
fn pack_hints(hints: &[&str], width: usize) -> Vec<String> {
    const SEP: &str = " · ";
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for hint in hints {
        let hint = hint.trim();
        if hint.is_empty() {
            continue;
        }
        let extra = if line.is_empty() {
            crate::ui::fmt::visible_len(hint)
        } else {
            crate::ui::fmt::visible_len(SEP) + crate::ui::fmt::visible_len(hint)
        };
        if !line.is_empty() && crate::ui::fmt::visible_len(&line) + extra > width {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push_str(SEP);
        }
        line.push_str(hint);
    }
    if !line.is_empty() {
        out.push(line);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    // Ни одна строка не должна вылезти за кадр — даже если подсказка длиннее.
    out.into_iter()
        .map(|l| crate::ui::fmt::truncate_visible(&l, width))
        .collect()
}

fn vs_panel(left: &[String], right: &[String], width: usize) -> String {
    let lw = left
        .iter()
        .map(|l| crate::ui::fmt::visible_len(l))
        .max()
        .unwrap_or(0);
    let rw = right
        .iter()
        .map(|l| crate::ui::fmt::visible_len(l))
        .max()
        .unwrap_or(0);
    let gap = width.saturating_sub(lw + rw).max(2);
    let rows = left.len().max(right.len());
    let mut out = Vec::with_capacity(rows);
    for i in 0..rows {
        let l = left.get(i).cloned().unwrap_or_default();
        let r = right.get(i).cloned().unwrap_or_default();
        out.push(format!(
            "{}{}{}{}",
            pad_right(&l, lw),
            " ".repeat(gap),
            " ".repeat(rw.saturating_sub(crate::ui::fmt::visible_len(&r))),
            r
        ));
    }
    out.join("\n")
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

/// Короткая метка моба для списка земель: силуэт по имени.
/// Цвет метки рецепта: зелёный/жёлтый/красный, но чуть темнее для скобок.
fn inner_tone(ready: crate::data::food::DishReady) -> &'static str {
    ready.color()
}

fn enemy_mark(mob: &crate::data::zones::Mob) -> &'static str {
    crate::ui::enemies::Shape::for_mob(mob.name, mob.element).mark()
}

fn green(v: i32) -> String {
    c(v.to_string(), GREEN)
}

// ------------------------------------------------------------- карта мира ---

/// Большая карточка выбранной земли: рамка, рельеф и название.
fn region_card_big(region: &Region, unlocked: bool, gs: &GameState) -> Vec<String> {
    let color = if unlocked {
        region.color()
    } else {
        DARKGRAY
    };
    let w = 28usize;
    let mut out = Vec::new();
    out.push(c(format!("╔{}╗", "═".repeat(w)), color));
    // три строки «рельефа» с названием посередине
    let name = truncate_visible(region.name(), w - 2);
    for row in 0..3 {
        if row == 1 {
            out.push(format!(
                "{} {} {}",
                c("║", color),
                pad_center(&c(&name, color), w - 2),
                c("║", color)
            ));
        } else {
            let line = terrain_line(region.terrain, w - 2, row);
            out.push(format!(
                "{} {} {}",
                c("║", color),
                c(&line, color),
                c("║", color)
            ));
        }
    }
    out.push(c(format!("╚{}╝", "═".repeat(w)), color));
    let zone = region.zone();
    let boss_done = gs.stats.bosses_beaten.contains(&region.zone);
    let mark = if !unlocked {
        c("закрыта", RED)
    } else if boss_done {
        c("босс повержен ✓", GREEN)
    } else {
        c(format!("рекоменд. ур.{}", zone.req_level), YELLOW)
    };
    out.push(format!(
        "{} {}",
        c(format!("[{}]", zone.element.symbol()), color),
        mark
    ));
    out
}

/// Полоса рельефа нужной ширины: символы берутся из набора рельефа
/// вперемешку с пробелами, чтобы местность не выглядела обоями.
fn terrain_line(terrain: crate::data::Terrain, width: usize, row: usize) -> String {
    let glyphs: Vec<char> = terrain.glyphs().chars().collect();
    if glyphs.is_empty() {
        return " ".repeat(width);
    }
    let mut out = String::with_capacity(width);
    for i in 0..width {
        // каждый ряд начинается со смещения, поэтому узор не повторяется
        let idx = (i + row * 2) % glyphs.len();
        let sparse = (i + row) % 5 == 3;
        if sparse {
            out.push(' ');
        } else {
            out.push(glyphs[idx]);
        }
    }
    out
}

/// Маленькая карточка соседней земли.
fn region_card_small(region: &Region, _gs: &GameState) -> Vec<String> {
    let w = 16usize;
    let color = DARKGRAY;
    let mut out = Vec::new();
    out.push(c(format!("╭{}╮", "─".repeat(w)), color));
    for row in 0..2 {
        let line = terrain_line(region.terrain, w - 2, row);
        out.push(format!(
            "{} {} {}",
            c("│", color),
            c(&line, color),
            c("│", color)
        ));
        if row == 0 {
            out.push(format!(
                "{} {} {}",
                c("│", color),
                pad_center(&c(truncate_visible(region.name(), w - 2), region.color()), w - 2),
                c("│", color)
            ));
        }
    }
    out.push(c(format!("╰{}╯", "─".repeat(w)), color));
    out.push(c(
        format!("{} ур.{}", region.element().symbol(), region.level()),
        color,
    ));
    out
}

/// Три карточки в ряд с выравниванием по высоте.
fn pack_cards(cards: &[Option<Vec<String>>; 3], gap: usize) -> Vec<String> {
    let height = cards
        .iter()
        .flatten()
        .map(|card| card.len())
        .max()
        .unwrap_or(0);
    let mut out = Vec::with_capacity(height);
    for line in 0..height {
        let cells: Vec<String> = cards
            .iter()
            .map(|card| {
                card.as_ref()
                    .and_then(|c| c.get(line).cloned())
                    .unwrap_or_default()
            })
            .collect();
        out.push(cells.join(&" ".repeat(gap)));
    }
    out
}

/// Полоса земель: номера, иконки и подчёркнутая текущая.
fn region_strip(regions: &[Region], cursor: usize, gs: &GameState, width: usize) -> Vec<String> {
    // Полоса земель: текущая земля крупно и с номером, остальные — точками,
    // чтобы видеть, сколько всего открыто и где мы сейчас.
    let mut out = Vec::new();
    let mut marks = String::new();
    let mut nums = String::new();
    for (i, region) in regions.iter().enumerate() {
        let unlocked = gs.squad_avg_level() >= region.level() as f32;
        if i == cursor {
            marks.push_str(&c(region.terrain.mark(), region.color()));
            nums.push('^');
        } else {
            let color = if unlocked { GRAY } else { DARKGRAY };
            marks.push_str(&c(region.terrain.mark(), color));
            nums.push(' ');
        }
        if (i + 1) % 10 == 0 && i + 1 < regions.len() {
            marks.push(' ');
            nums.push(' ');
        }
    }
    let head = format!(
        "{} {} {}",
        c(format!("Земля {} из {}", cursor + 1, regions.len()), WHITE),
        c(regions[cursor].name(), regions[cursor].color()),
        dim("— ↑ ↓ листать")
    );
    out.push(head);
    out.push(truncate_visible(&marks, width));
    // Под курсором ставим «^», но после обрезки полосы он может уехать за
    // край — тогда просто не рисуем строку-указатель.
    let nums = truncate_visible(&nums, width);
    if nums.contains('^') {
        out.push(c(&nums, ORANGE));
    }
    out
}

fn pad_center(text: &str, width: usize) -> String {
    let len = crate::ui::fmt::visible_len(text);
    if len >= width {
        return text.to_string();
    }
    let total = width - len;
    let left = total / 2;
    let right = total - left;
    format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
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

/// Продукты, которые есть в запасах: сначала любимые, потом остальные.
fn owned_foods(gs: &GameState, pet: &crate::pet::Pet) -> Vec<usize> {
    let mut list: Vec<usize> = (0..FOODS.len())
        .filter(|i| gs.player.inventory.food_count(*i) > 0)
        .collect();
    list.sort_by_key(|i| {
        let f = &FOODS[*i];
        let rank = if *i == pet.fav_item as usize {
            0
        } else if f.category == pet.fav_category {
            1
        } else {
            2
        };
        (rank, f.category.idx(), *i)
    });
    list
}

/// Найти кликабельные области в готовом кадре.
///
/// Ищем `[1]`, `[+]`, `[h]` и подобные метки: по ним удобно и мышью, и с
/// клавиатуры. Строки вида `u1 приём` тоже кликабельны.
fn needs_argument(screen: &Screen, cmd: &str) -> bool {
    if cmd.chars().count() != 1 {
        return false;
    }
    let letter = cmd.chars().next().unwrap();
    match screen {
        Screen::PetDetail(_) => "yukird".contains(letter),
        Screen::Squad => "ac".contains(letter),
        Screen::Zones => "wr".contains(letter),
        Screen::Battle => "si".contains(letter),
        Screen::Expeditions => "nc".contains(letter),
        Screen::Shop => letter == 's',
        Screen::Altar => letter == 'r',
        _ => false,
    }
}

pub fn hotspots_for(screen: &Screen, lines: &[String]) -> Vec<Hotspot> {
    let mut out: Vec<Hotspot> = Vec::new();

    // Клик по названию подвкладки в строке разделов: ищем имена вкладок
    // в первых строках кадра — метки в интерфейсе не нужны.
    {
        let section = screen.section();
        if section != Section::None {
            let tabs = Screen::tabs(section);
            if tabs.len() > 1 {
                for (y, raw) in lines.iter().take(6).enumerate() {
                    let plain = strip_ansi(raw);
                    let chars: Vec<char> = plain.chars().collect();
                    let mut hits: Vec<(usize, usize, String)> = Vec::new();
                    for (i, tab) in tabs.iter().enumerate() {
                        let name: Vec<char> = tab.name().chars().collect();
                        if name.is_empty() || name.len() > chars.len() {
                            continue;
                        }
                        for start in 0..=chars.len() - name.len() {
                            if chars[start..start + name.len()] == name[..] {
                                hits.push((start, start + name.len() - 1, format!("t{}", i + 1)));
                                break;
                            }
                        }
                    }
                    for (x0, x1, cmd) in hits {
                        out.push(Hotspot { y, x0, x1, cmd });
                    }
                }
            }
        }
    }
    for (y, raw) in lines.iter().enumerate() {
        let plain = strip_ansi(raw);
        let chars: Vec<char> = plain.chars().collect();
        let mut push = |x0: usize, x1: usize, cmd: String| {
            if !cmd.is_empty() {
                out.push(Hotspot { y, x0, x1, cmd });
            }
        };

        // метка в начале строки: [1], [ 1], [+], [h]
        let mut i = 0;
        while i < chars.len() && chars[i] == ' ' {
            i += 1;
        }
        if i + 1 < chars.len() && chars[i] == '[' {
            if let Some(rel) = chars[i + 1..].iter().position(|c| *c == ']') {
                let token: Vec<char> = chars[i + 1..i + 1 + rel].to_vec();
                if !token.is_empty()
                    && token
                        .iter()
                        .all(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == ' ')
                {
                    let cmd: String = token.iter().filter(|c| c.is_ascii_alphanumeric()).collect();
                    let mut cmd = if cmd == "+" { String::new() } else { cmd };
                    if needs_argument(screen, &cmd) {
                        cmd.push(' ');
                    }
                    push(i + 1, i + 2 + rel, cmd);
                }
            }
        }

        // любые метки внутри строки: [x], [r1], [c3], [y2] — клик отправляет
        // ровно то, что написано в скобках
        let mut j = 0;
        while j < chars.len() {
            if chars[j] == '[' {
                if let Some(rel) = chars[j + 1..].iter().position(|c| *c == ']') {
                    let token: Vec<char> = chars[j + 1..j + 1 + rel].to_vec();
                    let fits = !token.is_empty()
                        && token.len() <= 4
                        && token
                            .iter()
                            .all(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == ' ');
                    if fits {
                        let cmd: String = token.iter().filter(|c| c.is_ascii_alphanumeric()).collect();
                        if !cmd.is_empty() {
                            push(j + 1, j + 2 + rel, cmd);
                        }
                        j += 2 + rel;
                        continue;
                    }
                }
            }
            j += 1;
        }

        // строки действий без скобок: u1, y2, i3, k1, d3 (в начале или через пробел)
        for j in 0..chars.len().saturating_sub(1) {
            let starts_token = j == 0 || chars[j - 1] == ' ';
            if starts_token && "uyikdp".contains(chars[j]) && chars[j + 1].is_ascii_digit() {
                // u1 → «u 1»: обработчик ждёт команду и аргумент отдельно
                push(j + 1, j + 3, format!("{} {}", chars[j], chars[j + 1]));
            }
        }
    }
    out.sort_by_key(|h| (h.y, h.x0));
    out.dedup_by(|a, b| a.y == b.y && a.x0 == b.x0 && a.cmd == b.cmd);
    let _ = screen;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_menu_hotspots() {
        let lines = vec![
            "[1] Питомцы   [2] Отряд".to_string(),
            "  [h] часовые   [d] дневные".to_string(),
            "  u1 Искорка  y2 Мячик".to_string(),
        ];
        let hot = hotspots_for(&Screen::Main, &lines);
        assert!(hot.iter().any(|h| h.cmd == "1" && h.y == 0));
        assert!(hot.iter().any(|h| h.cmd == "2" && h.y == 0));
        assert!(hot.iter().any(|h| h.cmd == "h" && h.y == 1));
        assert!(hot.iter().any(|h| h.cmd == "d" && h.y == 1));
        assert!(hot.iter().any(|h| h.cmd == "u 1" && h.y == 2));
        assert!(hot.iter().any(|h| h.cmd == "y 2" && h.y == 2));
    }

    #[test]
    fn ignores_plain_text_and_ansi() {
        let lines = vec![
            format!("{}[b] назад{}", crate::ui::fmt::CYAN, crate::ui::fmt::RESET),
            "обычная строка без кнопок".to_string(),
        ];
        let hot = hotspots_for(&Screen::Help, &lines);
        assert_eq!(hot.len(), 1);
        assert_eq!(hot[0].cmd, "b");
        assert_eq!(hot[0].x0, 1);
    }

    #[test]
    fn click_region_covers_the_label() {
        let lines = vec!["[12] Дальняя зона".to_string()];
        let hot = hotspots_for(&Screen::Zones, &lines);
        let h = hot.iter().find(|h| h.cmd == "12").unwrap();
        assert_eq!((h.x0, h.x1), (1, 4));
    }

    #[test]
    fn finds_multi_letter_labels() {
        let lines = vec![
            "[r1] Луговые тропы".to_string(),
            "  [d2] 1 час".to_string(),
            "  [c3] Каша с мёдом".to_string(),
        ];
        let hot = hotspots_for(&Screen::Expeditions, &lines);
        assert!(hot.iter().any(|h| h.cmd == "r1" && h.y == 0));
        assert!(hot.iter().any(|h| h.cmd == "d2" && h.y == 1));
        assert!(hot.iter().any(|h| h.cmd == "c3" && h.y == 2));
    }

    #[test]
    fn tabs_are_clickable_by_name() {
        let lines = vec![
            "Мировоззрение".to_string(),
            "Мир · Карта · · Арена · ▓ Походы ▓".to_string(),
        ];
        let hot = hotspots_for(&Screen::Expeditions, &lines);
        assert!(hot.iter().any(|h| h.cmd == "t1" && h.y == 1), "карта кликабельна");
        assert!(hot.iter().any(|h| h.cmd == "t2" && h.y == 1), "арена кликабельна");
        assert!(hot.iter().any(|h| h.cmd == "t3" && h.y == 1), "походы кликабельны");
    }

    fn test_app() -> App {
        let gs = crate::game::GameState::new("Тест");
        let mut app = App::new(gs, "x.save".into());
        app.autosave = false;
        app
    }

    #[test]
    fn arrows_switch_tabs_but_not_zone() {
        let mut app = test_app();
        app.screen = Screen::Expeditions;
        let zone_before = app.zone_cursor;
        app.arrow(1);
        // стрелка вправо листает подвкладки, землю не трогает
        assert_eq!(app.zone_cursor, zone_before);
        assert_ne!(app.screen, Screen::Expeditions);
    }

    #[test]
    fn up_down_moves_zone_cursor() {
        let mut app = test_app();
        app.screen = Screen::World;
        app.move_cursor(1);
        assert_eq!(app.zone_cursor, 1);
        app.move_cursor(-1);
        assert_eq!(app.zone_cursor, 0);
    }

    #[test]
    fn n_key_opens_input_instead_of_failing() {
        let mut app = test_app();
        app.screen = Screen::Expeditions;
        app.key_char('n');
        assert!(app.input_mode, "команда с аргументом открывает строку ввода");
        assert_eq!(app.input, "n ");
        assert!(app.message.is_none(), "ошибки «нет такого похода» быть не должно");
    }

    #[test]
    fn trip_wizard_walks_three_steps() {
        let mut app = test_app();
        app.screen = Screen::Expeditions;
        assert_eq!(app.trip_step, TripStep::Route);
        app.handle("2");
        assert_eq!(app.trip_route, 1);
        assert_eq!(app.trip_step, TripStep::Duration);
        app.handle("3");
        assert_eq!(app.trip_dur, 2);
        assert_eq!(app.trip_step, TripStep::Pets);
        // Esc на последнем шаге возвращает на предыдущий, а не выкидывает с экрана
        app.back();
        assert_eq!(app.trip_step, TripStep::Duration);
        assert_eq!(app.screen, Screen::Expeditions);
    }

    #[test]
    fn tab_command_jumps_to_subtab() {
        let mut app = test_app();
        app.screen = Screen::World;
        app.handle("t3");
        assert_eq!(app.screen, Screen::Expeditions);
    }

    /// Тело не должно упираться в колонку хроники.
    ///
    /// Ровно этот дефект ловился на широком окне: строка тела оказывалась
    /// длиннее `main_w`, отступ обнулялся, и хроника приклеивалась к тексту
    /// без единого пробела.
    #[test]
    fn side_by_side_keeps_a_gap() {
        let main = vec![
            "короткая строка".to_string(),
            "О".repeat(60),
            String::new(),
        ];
        let side = vec![
            "╭─ Хроника ─╮".to_string(),
            "│ запись    │".to_string(),
            "╰───────────╯".to_string(),
        ];
        let out = side_by_side(&main, &side, 20);
        for (i, line) in out.iter().enumerate() {
            // escape-последовательности не занимают колонок: обрезка добавляет
            // сброс цвета, и без очистки индекс уезжает.
            let plain = crate::ui::fmt::strip_ansi(line);
            let chars: Vec<char> = plain.chars().collect();
            // колонка хроники начинается ровно с main_w+1; перед ней пробел
            let want: char = side[i].chars().next().unwrap();
            assert_eq!(
                chars.get(21),
                Some(&want),
                "строка {i}: хроника не на своей колонке: {line:?}"
            );
            assert_eq!(chars[20], ' ', "строка {i}: нет зазора перед хроникой");
        }
    }
}

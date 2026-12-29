//! Стартовое меню: продолжить игру, выбрать профиль, проверить обновления.
//!
//! Работает и с мышью (если терминал поддерживает raw-режим), и обычным
//! построчным вводом. Профили — три независимых сохранения в папке игры.

use std::io::Read;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use crate::save::{load_game, save_exists};
use crate::time::{fmt_len, now_secs};
use crate::ui::app::{hotspots_for, Screen};
use crate::ui::fmt::{
    c, dim, pad_right, truncate_visible, CYAN, DARKGRAY, GOLD, GRAY, GREEN, RED, WHITE, YELLOW,
};
use crate::ui::tui::{self, Event, Key, Parser, Terminal};
use crate::update;

pub const PROFILE_COUNT: usize = 3;

#[derive(Clone, Debug)]
pub struct Profile {
    pub slot: usize,
    pub path: PathBuf,
    pub name: String,
    pub pets: usize,
    pub last_played: u64,
    pub exists: bool,
    pub broken: bool,
}

pub fn profile_path(dir: &Path, slot: usize) -> PathBuf {
    dir.join(format!("profile-{}.save", slot))
}

pub fn last_profile(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("last_profile"))
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|s| (1..=PROFILE_COUNT).contains(s))
        .unwrap_or(1)
}

pub fn remember_profile(dir: &Path, slot: usize) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(dir.join("last_profile"), slot.to_string());
}

pub fn scan(dir: &Path) -> Vec<Profile> {
    (1..=PROFILE_COUNT)
        .map(|slot| {
            let path = profile_path(dir, slot);
            if !save_exists(&path) {
                return Profile {
                    slot,
                    path,
                    name: String::new(),
                    pets: 0,
                    last_played: 0,
                    exists: false,
                    broken: false,
                };
            }
            match load_game(&path) {
                Ok(gs) => Profile {
                    slot,
                    path,
                    name: gs.player.name.clone(),
                    pets: gs.pets.len(),
                    last_played: gs.last_tick,
                    exists: true,
                    broken: false,
                },
                Err(_) => Profile {
                    slot,
                    path,
                    name: "повреждён".to_string(),
                    pets: 0,
                    last_played: 0,
                    exists: true,
                    broken: true,
                },
            }
        })
        .collect()
}

fn summary(p: &Profile) -> String {
    if !p.exists {
        return dim("пусто").to_string();
    }
    if p.broken {
        return c("файл повреждён", RED);
    }
    let ago = fmt_len(now_secs().saturating_sub(p.last_played));
    format!(
        "{} · {} питомцев · был(а) {} назад",
        c(&p.name, WHITE),
        p.pets,
        ago
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Main,
    Profiles,
    Update,
}

enum UpdateState {
    Idle,
    Checking(Receiver<Result<Option<update::UpdateInfo>, String>>),
    Done(Result<Option<update::UpdateInfo>, String>),
}

impl UpdateState {
    fn text(&mut self) -> Vec<String> {
        if let UpdateState::Checking(rx) = self {
            match rx.try_recv() {
                Ok(res) => *self = UpdateState::Done(res),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    *self = UpdateState::Done(Err("проверка прервалась".to_string()))
                }
            }
        }
        match self {
            UpdateState::Idle => vec![dim("Проверка ещё не запускалась.")],
            UpdateState::Checking(_) => vec![c("Проверяю GitHub…", CYAN)],
            UpdateState::Done(Ok(None)) => vec![
                c("У вас последняя версия. Обновлений нет.", GREEN),
                dim(format!("Текущая версия: v{}", env!("CARGO_PKG_VERSION"))),
            ],
            UpdateState::Done(Ok(Some(info))) => vec![
                c(format!("Доступно обновление: {}", info.latest), GOLD),
                c(format!("Скачать: {}", info.url), CYAN),
                dim(if info.notes.is_empty() {
                    "Новый релиз уже на GitHub.".to_string()
                } else {
                    info.notes.clone()
                }),
            ],
            UpdateState::Done(Err(e)) => vec![
                c("Не удалось проверить обновления.", YELLOW),
                dim(e.clone()),
                dim("Проверьте сеть или откройте https://github.com/RAmca вручную."),
            ],
        }
    }
}

struct Menu {
    dir: PathBuf,
    page: Page,
    profiles: Vec<Profile>,
    last: usize,
    update: UpdateState,
    message: String,
}

impl Menu {
    fn new(dir: PathBuf) -> Menu {
        Menu {
            profiles: scan(&dir),
            last: last_profile(&dir),
            dir,
            page: Page::Main,
            update: UpdateState::Idle,
            message: String::new(),
        }
    }

    fn lines(&mut self, width: usize) -> Vec<String> {
        let mut out = Vec::new();
        out.push(String::new());
        out.push(c(center("✦ PETWORLD ✦", width), GOLD));
        out.push(c(
            center(
                &format!("тамагочи-RPG · версия {}", env!("CARGO_PKG_VERSION")),
                width,
            ),
            GRAY,
        ));
        out.push(String::new());
        match self.page {
            Page::Main => {
                let last = self.profiles.iter().find(|p| p.slot == self.last).cloned();
                let cont = match &last {
                    Some(p) if p.exists => format!("профиль {} · {}", p.slot, summary(p)),
                    _ => dim("профилей пока нет — начните новый").to_string(),
                };
                out.push(format!("  {} {}", c("[1] Продолжить", GREEN), cont));
                out.push(format!(
                    "  {} {}",
                    c("[2] Профили", CYAN),
                    dim("три независимых сохранения")
                ));
                out.push(format!(
                    "  {} {}",
                    c("[3] Проверить обновления", CYAN),
                    dim("github.com/RAmca")
                ));
                out.push(format!("  {}", c("[4] Выход", RED)));
                if !self.message.is_empty() {
                    out.push(String::new());
                    out.push(format!("  {}", c(&self.message, YELLOW)));
                }
            }
            Page::Profiles => {
                for p in &self.profiles {
                    let mark = if p.slot == self.last { "*" } else { " " };
                    out.push(format!(
                        "  {}{} {} {}",
                        c(format!("[{}]", p.slot), CYAN),
                        mark,
                        pad_right(&format!("Профиль {}", p.slot), 12),
                        summary(p)
                    ));
                }
                out.push(String::new());
                out.push(dim("  [1-3] выбрать или создать · [b] назад"));
                if !self.message.is_empty() {
                    out.push(String::new());
                    out.push(format!("  {}", c(&self.message, YELLOW)));
                }
            }
            Page::Update => {
                out.push(format!("  {} Проверка обновлений", c("✦", GOLD)));
                out.push(String::new());
                for line in self.update.text() {
                    out.push(format!("  {}", line));
                }
                out.push(String::new());
                out.push(dim("  [u] проверить снова · [b] назад"));
            }
        }
        out.push(String::new());
        out.push(truncate_visible(
            &c("  Enter — выполнить · клик мышью · q — выход", DARKGRAY),
            width,
        ));
        out
    }

    /// Обработать команду. Возвращает Some(путь), если пора запускать игру.
    fn command(&mut self, cmd: &str) -> Option<PathBuf> {
        let cmd = cmd.trim();
        match self.page {
            Page::Main => match cmd {
                "1" => {
                    let target = self
                        .profiles
                        .iter()
                        .find(|p| p.slot == self.last && p.exists)
                        .or_else(|| self.profiles.iter().find(|p| p.exists))
                        .map(|p| p.path.clone());
                    match target {
                        Some(path) => {
                            if let Some(p) = self.profiles.iter().find(|p| p.path == path) {
                                remember_profile(&self.dir, p.slot);
                            }
                            return Some(path);
                        }
                        None => {
                            self.message =
                                "Нет сохранений — выберите профиль во втором пункте.".into();
                        }
                    }
                }
                "2" => self.page = Page::Profiles,
                "3" => {
                    self.page = Page::Update;
                    self.start_check();
                }
                "4" | "q" => return None,
                _ => {}
            },
            Page::Profiles => match cmd {
                "1" | "2" | "3" => {
                    let slot: usize = cmd.parse().unwrap();
                    let p = self.profiles.iter().find(|p| p.slot == slot).unwrap();
                    if p.broken {
                        self.message =
                            "Этот профиль повреждён. Начните новый в другом слоте.".into();
                    } else {
                        self.last = slot;
                        remember_profile(&self.dir, slot);
                        return Some(p.path.clone());
                    }
                }
                "b" | "q" => self.page = Page::Main,
                _ => {}
            },
            Page::Update => match cmd {
                "u" => self.start_check(),
                "b" | "q" => self.page = Page::Main,
                _ => {}
            },
        }
        None
    }

    fn start_check(&mut self) {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(update::check());
        });
        self.update = UpdateState::Checking(rx);
    }
}

fn center(s: &str, width: usize) -> String {
    let len = crate::ui::fmt::visible_len(s);
    if len >= width {
        s.to_string()
    } else {
        let left = (width - len) / 2;
        format!("{}{}", " ".repeat(left), s)
    }
}

/// Показать стартовое меню. `None` — игрок вышел.
pub fn run(dir: &Path, use_tui: bool) -> Option<PathBuf> {
    if use_tui && tui::supported() {
        if let Some(path) = run_tui(dir) {
            return Some(path);
        }
        return None;
    }
    run_classic(dir)
}

fn run_classic(dir: &Path) -> Option<PathBuf> {
    let mut menu = Menu::new(dir.to_path_buf());
    loop {
        println!("\n{}", menu.lines(78).join("\n"));
        print!("  › ");
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        if std::io::stdin().read_line(&mut line).ok()? == 0 {
            return None;
        }
        if let Some(path) = menu.command(line.trim()) {
            return Some(path);
        }
        if matches!(menu.page, Page::Update) {
            // в классическом режиме проверка синхронная
            if let UpdateState::Checking(_) = menu.update {
                std::thread::sleep(Duration::from_millis(50));
                // дождаться результата
                for _ in 0..200 {
                    if !matches!(menu.update, UpdateState::Checking(_)) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        }
    }
}

fn run_tui(dir: &Path) -> Option<PathBuf> {
    let mut term = Terminal::enter(true)?;
    let mut menu = Menu::new(dir.to_path_buf());
    let (mut rows, mut cols) = Terminal::size();
    // в меню читаем stdin сами, с таймаутом: отдельный поток-читатель
    // пережил бы меню и украл ввод у игры
    #[cfg(unix)]
    let _ = Command::new("stty")
        .args(["min", "0", "time", "1"])
        .stdin(Stdio::inherit())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let mut parser = Parser::new();
    loop {
        // окно могли растянуть, пока висело меню — спрашиваем каждый кадр
        if let Some((r, c)) = Terminal::size_live() {
            let (r, c) = (r.max(10), c.max(20));
            if (r, c) != (rows, cols) {
                rows = r;
                cols = c;
            }
        }
        std::env::set_var("COLUMNS", cols.to_string());
        std::env::set_var("LINES", rows.to_string());
        let lines = menu.lines(cols.saturating_sub(2));
        let max = rows.saturating_sub(1).max(8);
        let mut out = String::new();
        out.push_str("\x1b[H");
        for line in lines.iter().take(max) {
            out.push_str("\x1b[K");
            out.push_str(line);
            out.push_str("\r\n");
        }
        for _ in lines.len().min(max)..max {
            out.push_str("\x1b[K\r\n");
        }
        out.push_str("\x1b[K");
        out.push_str(&format!(
            "{} {}",
            c("›", CYAN),
            dim("Enter — выполнить · клик мышью · q — выход")
        ));
        out.push_str("\x1b[J");
        tui::draw(&out);
        let hotspots = hotspots_for(&Screen::Main, &lines);

        let mut buf = [0u8; 1024];
        let n = std::io::stdin().read(&mut buf).unwrap_or(0);
        if n > 0 {
            for ev in parser.feed(&buf[..n]) {
                let cmd = match ev {
                    Event::Key(Key::Char(ch)) => Some(ch.to_string()),
                    Event::Key(Key::Enter) => Some("1".to_string()),
                    Event::Key(Key::Esc) => Some("q".to_string()),
                    Event::Click(x, y) => hotspots
                        .iter()
                        .find(|h| {
                            h.y + 1 == y as usize && x as usize >= h.x0 && (x as usize) <= h.x1
                        })
                        .map(|h| h.cmd.clone()),
                    _ => None,
                };
                if let Some(cmd) = cmd {
                    if let Some(path) = menu.command(&cmd) {
                        term.leave();
                        return Some(path);
                    }
                }
            }
        }
        if let Page::Update = menu.page {
            let _ = menu.update.text();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_paths_are_stable() {
        let p = profile_path(Path::new("save"), 2);
        assert!(p.ends_with("profile-2.save"));
    }

    #[test]
    fn scan_empty_dir_makes_three_slots() {
        let tmp = std::env::temp_dir().join(format!("petworld-start-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let list = scan(&tmp);
        assert_eq!(list.len(), PROFILE_COUNT);
        assert!(list.iter().all(|p| !p.exists));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}

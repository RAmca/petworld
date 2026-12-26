//! Терминальный слой для интерактивного режима: raw-ввод, мышь, экран.
//!
//! Работает через `stty`, поэтому не требует внешних крейтов и не тащит
//! платформенные структуры. Если терминал не поддерживается (нет TTY или
//! `stty` нет), игра откатывается к обычному построчному вводу.

use std::collections::VecDeque;
use std::io::{self, IsTerminal, Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

static RAW_ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Esc,
    Backspace,
    Tab,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    Click(u16, u16),
    Scroll(i16),
    Eof,
}

/// Можно ли вообще включать интерактивный режим.
pub fn supported() -> bool {
    if !cfg!(unix) {
        return false;
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return false;
    }
    stty(&["-g"]).is_some()
}

fn stty(args: &[&str]) -> Option<String> {
    let out = Command::new("stty")
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        None
    }
}

pub fn draw(text: &str) {
    write_raw(text);
}

fn write_raw(text: &str) {
    let mut out = io::stdout();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

/// Терминал в raw-режиме с мышью и альтернативным экраном.
pub struct Terminal {
    active: bool,
    mouse: bool,
}

impl Terminal {
    pub fn enter(mouse: bool) -> Option<Terminal> {
        if !supported() {
            return None;
        }
        stty(&["raw", "-echo"])?;
        RAW_ACTIVE.store(true, Ordering::SeqCst);
        install_panic_hook();
        write_raw("\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H");
        if mouse {
            write_raw("\x1b[?1000h\x1b[?1006h");
        }
        Some(Terminal {
            active: true,
            mouse,
        })
    }

    pub fn leave(&mut self) {
        if !self.active {
            return;
        }
        if self.mouse {
            write_raw("\x1b[?1006l\x1b[?1000l");
        }
        write_raw("\x1b[?25h\x1b[?1049l");
        let _ = stty(&["sane"]);
        RAW_ACTIVE.store(false, Ordering::SeqCst);
        self.active = false;
    }

    /// Размер терминала (строки, столбцы).
    pub fn size() -> (usize, usize) {
        if let Some(rows) = std::env::var("LINES")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
        {
            let cols = std::env::var("COLUMNS")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(80);
            return (rows.max(10), cols.max(40));
        }
        if let Some(out) = stty(&["size"]) {
            let mut parts = out.split_whitespace();
            let rows = parts.next().and_then(|v| v.parse().ok()).unwrap_or(24);
            let cols = parts.next().and_then(|v| v.parse().ok()).unwrap_or(80);
            return (rows.max(10), cols.max(40));
        }
        (24, 80)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.leave();
    }
}

fn install_panic_hook() {
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore();
        prev(info);
    }));
}

/// Аварийное восстановление терминала (panic, Ctrl+C).
pub fn restore() {
    if RAW_ACTIVE.swap(false, Ordering::SeqCst) {
        write_raw("\x1b[?1006l\x1b[?1000l\x1b[?25h\x1b[?1049l");
        let _ = stty(&["sane"]);
    }
}

/// Фоновое чтение stdin в канал. Поток живёт до конца процесса.
pub fn spawn_reader() -> Receiver<Vec<u8>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut stdin = io::stdin();
        let mut buf = [0u8; 1024];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) => {
                    let _ = tx.send(Vec::new());
                    break;
                }
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
                Err(_) => {
                    let _ = tx.send(Vec::new());
                    break;
                }
            }
        }
    });
    rx
}

/// Разобрать поток байт в события.
#[derive(Default)]
pub struct Parser {
    buf: VecDeque<u8>,
}

impl Parser {
    pub fn new() -> Parser {
        Parser::default()
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Event> {
        self.buf.extend(bytes.iter().copied());
        let mut events = Vec::new();
        loop {
            if self.buf.is_empty() {
                break;
            }
            let first = *self.buf.front().unwrap();
            if first == 0x1b {
                if self.buf.len() == 1 {
                    // одиночный Esc: подождём ещё байт, но не бесконечно
                    if self.buf.len() == 1 {
                        self.buf.pop_front();
                        events.push(Event::Key(Key::Esc));
                    }
                    continue;
                }
                if *self.buf.get(1).unwrap() == b'[' {
                    let mut end = None;
                    for (i, b) in self.buf.iter().enumerate().skip(2) {
                        if (0x40..=0x7e).contains(b) {
                            end = Some(i);
                            break;
                        }
                    }
                    let Some(end) = end else { break };
                    let seq: Vec<u8> = self.buf.iter().take(end + 1).copied().collect();
                    self.buf.drain(..=end);
                    if let Some(ev) = parse_csi(&seq) {
                        events.push(ev);
                    }
                } else {
                    // Alt+клавиша: считаем как Esc
                    self.buf.pop_front();
                    events.push(Event::Key(Key::Esc));
                }
                continue;
            }
            // UTF-8 символ
            let width = utf8_width(first);
            if self.buf.len() < width {
                break;
            }
            let chunk: Vec<u8> = self.buf.iter().take(width).copied().collect();
            match std::str::from_utf8(&chunk) {
                Ok(text) => {
                    self.buf.drain(..width);
                    for ch in text.chars() {
                        if let Some(key) = map_char(ch) {
                            events.push(Event::Key(key));
                        }
                    }
                }
                Err(_) => {
                    self.buf.pop_front();
                }
            }
        }
        events
    }
}

fn utf8_width(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else if b >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

fn map_char(ch: char) -> Option<Key> {
    match ch {
        '\r' | '\n' => Some(Key::Enter),
        '\t' => Some(Key::Tab),
        '\x7f' | '\x08' => Some(Key::Backspace),
        '\x03' => Some(Key::Esc), // Ctrl+C — мягкий выход
        c if c.is_control() => None,
        c => Some(Key::Char(c)),
    }
}

fn parse_csi(seq: &[u8]) -> Option<Event> {
    // seq = ESC [ ... final
    let body = &seq[2..seq.len() - 1];
    let final_byte = *seq.last().unwrap();
    match final_byte {
        b'A' => Some(Event::Key(Key::Up)),
        b'B' => Some(Event::Key(Key::Down)),
        b'C' => Some(Event::Key(Key::Right)),
        b'D' => Some(Event::Key(Key::Left)),
        b'H' => Some(Event::Key(Key::Home)),
        b'F' => Some(Event::Key(Key::End)),
        b'~' => {
            let code: u32 = std::str::from_utf8(body)
                .ok()?
                .split(';')
                .next()?
                .parse()
                .ok()?;
            match code {
                1 | 7 => Some(Event::Key(Key::Home)),
                4 | 8 => Some(Event::Key(Key::End)),
                3 => Some(Event::Key(Key::Delete)),
                5 => Some(Event::Key(Key::PageUp)),
                6 => Some(Event::Key(Key::PageDown)),
                _ => None,
            }
        }
        b'M' | b'm' => {
            let text = std::str::from_utf8(body).ok()?;
            let text = text.strip_prefix('<')?;
            let mut parts = text.split(';');
            let button: u16 = parts.next()?.parse().ok()?;
            let x: u16 = parts.next()?.parse().ok()?;
            let y: u16 = parts.next()?.parse().ok()?;
            if button & 64 != 0 {
                // колесо
                let dir = if button & 1 == 0 { -1 } else { 1 };
                return Some(Event::Scroll(dir));
            }
            if final_byte == b'M' && button <= 2 {
                return Some(Event::Click(x, y));
            }
            None
        }
        _ => None,
    }
}

/// Проверка, есть ли новые события без блокировки.
pub fn poll(rx: &Receiver<Vec<u8>>) -> Option<Vec<u8>> {
    match rx.try_recv() {
        Ok(v) if v.is_empty() => None,
        Ok(v) => Some(v),
        Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => None,
    }
}

/// Небольшая пауза, используется анимациями.
pub fn sleep_ms(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(bytes: &[u8]) -> Vec<Event> {
        Parser::new().feed(bytes)
    }

    #[test]
    fn plain_chars_and_enter() {
        assert_eq!(
            keys(b"a1\r"),
            vec![
                Event::Key(Key::Char('a')),
                Event::Key(Key::Char('1')),
                Event::Key(Key::Enter)
            ]
        );
    }

    #[test]
    fn arrows_and_page_keys() {
        assert_eq!(keys(b"\x1b[A"), vec![Event::Key(Key::Up)]);
        assert_eq!(keys(b"\x1b[B"), vec![Event::Key(Key::Down)]);
        assert_eq!(keys(b"\x1b[5~"), vec![Event::Key(Key::PageUp)]);
        assert_eq!(keys(b"\x1b[6~"), vec![Event::Key(Key::PageDown)]);
    }

    #[test]
    fn mouse_click_sgr() {
        assert_eq!(
            keys(b"\x1b[<0;12;5M"),
            vec![Event::Click(12, 5)],
            "клик левой кнопкой"
        );
        assert_eq!(keys(b"\x1b[<64;3;4M"), vec![Event::Scroll(-1)]);
        assert_eq!(keys(b"\x1b[<65;3;4M"), vec![Event::Scroll(1)]);
    }

    #[test]
    fn utf8_text_is_decoded() {
        assert_eq!(
            keys("привет".as_bytes()),
            "привет"
                .chars()
                .map(|c| Event::Key(Key::Char(c)))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn split_sequence_survives_partial_feed() {
        let mut p = Parser::new();
        assert!(p.feed(b"\x1b[<0;1").is_empty());
        assert_eq!(p.feed(b"0;3M"), vec![Event::Click(10, 3)]);
    }

    #[test]
    fn backspace_and_esc() {
        assert_eq!(keys(b"\x7f"), vec![Event::Key(Key::Backspace)]);
        assert_eq!(keys(b"\x1b"), vec![Event::Key(Key::Esc)]);
    }
}

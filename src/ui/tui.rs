//! Терминальный слой для интерактивного режима: raw-ввод, мышь, экран.
//!
//! Работает через `stty`, поэтому не требует внешних крейтов и не тащит
//! платформенные структуры. Если терминал не поддерживается (нет TTY или
//! `stty` нет), игра откатывается к обычному построчному вводу.

use std::collections::VecDeque;
use std::io::{self, IsTerminal, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

#[cfg(unix)]
use std::process::{Command, Stdio};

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
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return false;
    }
    #[cfg(windows)]
    {
        // На Windows raw-режим включается через консольный API ниже,
        // дополнительная проверка не нужна: терминал уже есть.
        return true;
    }
    #[cfg(not(windows))]
    stty(&["-g"]).is_some()
}

#[cfg(unix)]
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

#[cfg(unix)]
fn term_size_from_stty() -> Option<(usize, usize)> {
    if let Some(size) = unix_size::winsize() {
        return Some(size);
    }
    // запасной путь: терминал без ioctl (редкость, но бывает в эмуляторах)
    let out = stty(&["size"])?;
    let mut parts = out.split_whitespace();
    let rows = parts.next().and_then(|v| v.parse().ok()).unwrap_or(24);
    let cols = parts.next().and_then(|v| v.parse().ok()).unwrap_or(80);
    Some((rows, cols))
}

/// Размер окна напрямую через `ioctl(TIOCGWINSZ)`.
///
/// Через `stty size` нельзя: это запуск отдельного процесса, а размер нужен
/// каждые четверть секунды. Здесь — один системный вызов.
#[cfg(unix)]
mod unix_size {
    #[repr(C)]
    #[derive(Default)]
    struct WinSize {
        ws_row: u16,
        ws_col: u16,
        ws_xpixel: u16,
        ws_ypixel: u16,
    }

    #[cfg(target_os = "linux")]
    const TIOCGWINSZ: u64 = 0x5413;
    #[cfg(not(target_os = "linux"))]
    const TIOCGWINSZ: u64 = 0x4008_7468;

    extern "C" {
        fn ioctl(fd: i32, request: u64, ...) -> i32;
    }

    pub fn winsize() -> Option<(usize, usize)> {
        let mut ws = WinSize::default();
        let rc = unsafe { ioctl(1, TIOCGWINSZ, &mut ws as *mut WinSize) };
        if rc == 0 && ws.ws_row > 0 && ws.ws_col > 0 {
            Some((ws.ws_row as usize, ws.ws_col as usize))
        } else {
            None
        }
    }
}

// --------------------------------------------------------------- Windows ---

/// Раскладка структур консольного API.
///
/// Объявлены без `cfg(windows)`, чтобы тест на размеры и смещения полей
/// работал на любой платформе: ошибка в раскладке ломает разбор клавиш,
/// а проверить её на Linux иначе нечем.
#[allow(dead_code)]
pub mod win_types {
    /// KEY_EVENT_RECORD из INPUT_RECORD: поля идут подряд, каждое выровнено
    /// по своему размеру. `bKeyDown` — это BOOL (4 байта), а не WORD, поэтому
    /// его нельзя раскладывать на два слова.
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct KeyEventRecord {
        pub down: i32,
        pub repeat: u16,
        pub vk: u16,
        pub scan: u16,
        pub ch: u16,
        pub state: u32,
    }

    /// MOUSE_EVENT_RECORD: позиция в знакоместах, состояние кнопок
    /// и тип события (нажатие, колесо, движение).
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct MouseEventRecord {
        pub x: i16,
        pub y: i16,
        pub buttons: u32,
        pub control: u32,
        pub flags: u32,
    }

    /// INPUT_RECORD — это EventType плюс выровненный union на 16 байт.
    /// Клавиша и мышь занимают его целиком, поэтому поля совпадают.
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct InputRecord {
        pub event_type: u16,
        pub _pad: u16,
        pub key: KeyEventRecord,
    }

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct InputRecordMouse {
        pub event_type: u16,
        pub _pad: u16,
        pub mouse: MouseEventRecord,
    }

    pub const ENABLE_QUICK_EDIT_MODE: u32 = 0x0040;
    pub const ENABLE_EXTENDED_FLAGS: u32 = 0x0080;

    pub const KEY_EVENT: u16 = 0x0001;
    pub const MOUSE_EVENT: u16 = 0x0002;
    pub const MOUSE_WHEELED: u32 = 0x0004;
    pub const MOUSE_MOVED: u32 = 0x0001;
}

#[cfg(windows)]
mod win {
    pub use super::win_types::{
        InputRecord, InputRecordMouse, ENABLE_EXTENDED_FLAGS, ENABLE_QUICK_EDIT_MODE, KEY_EVENT,
        MOUSE_EVENT, MOUSE_MOVED, MOUSE_WHEELED,
    };

    /// Снимок консольного режима, который нужно вернуть на выходе.
    pub struct ConsoleMode {
        pub input: u32,
        pub output: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    pub struct Coord {
        pub x: i16,
        pub y: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    pub struct SmallRect {
        pub left: i16,
        pub top: i16,
        pub right: i16,
        pub bottom: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    pub struct ConsoleScreenBufferInfo {
        pub size: Coord,
        pub cursor: Coord,
        pub attributes: u16,
        pub window: SmallRect,
        pub max_window: Coord,
    }

    pub const STD_INPUT_HANDLE: u32 = -10i32 as u32;
    pub const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    pub const ENABLE_PROCESSED_INPUT: u32 = 0x0001;
    pub const ENABLE_LINE_INPUT: u32 = 0x0002;
    pub const ENABLE_ECHO_INPUT: u32 = 0x0004;
    pub const ENABLE_VIRTUAL_TERMINAL_INPUT: u32 = 0x0200;
    pub const ENABLE_PROCESSED_OUTPUT: u32 = 0x0001;
    pub const ENABLE_WRAP_AT_EOL_OUTPUT: u32 = 0x0002;
    pub const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    pub const ENABLE_MOUSE_INPUT: u32 = 0x0010;
    pub const ENABLE_WINDOW_INPUT: u32 = 0x0008;

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetStdHandle(which: u32) -> *mut core::ffi::c_void;
        pub fn GetConsoleMode(handle: *mut core::ffi::c_void, mode: *mut u32) -> i32;
        pub fn SetConsoleMode(handle: *mut core::ffi::c_void, mode: u32) -> i32;
        pub fn GetConsoleScreenBufferInfo(
            handle: *mut core::ffi::c_void,
            info: *mut ConsoleScreenBufferInfo,
        ) -> i32;
    }

    pub fn input_handle() -> *mut core::ffi::c_void {
        unsafe { GetStdHandle(STD_INPUT_HANDLE) }
    }

    pub fn output_handle() -> *mut core::ffi::c_void {
        unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }
    }

    pub fn get_in() -> Option<u32> {
        let mut m = 0u32;
        if unsafe { GetConsoleMode(input_handle(), &mut m) } != 0 {
            Some(m)
        } else {
            None
        }
    }

    pub fn get_out() -> Option<u32> {
        let mut m = 0u32;
        if unsafe { GetConsoleMode(output_handle(), &mut m) } != 0 {
            Some(m)
        } else {
            None
        }
    }

    pub fn set_in(m: u32) -> bool {
        unsafe { SetConsoleMode(input_handle(), m) != 0 }
    }

    pub fn set_out(m: u32) -> bool {
        unsafe { SetConsoleMode(output_handle(), m) != 0 }
    }

    pub fn size() -> Option<(usize, usize)> {
        let mut info = ConsoleScreenBufferInfo::default();
        if unsafe { GetConsoleScreenBufferInfo(output_handle(), &mut info) } == 0 {
            return None;
        }
        let cols = (info.window.right - info.window.left + 1).max(1) as usize;
        let rows = (info.window.bottom - info.window.top + 1).max(1) as usize;
        Some((rows, cols))
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn ReadConsoleInputW(
            handle: *mut core::ffi::c_void,
            record: *mut InputRecord,
            len: u32,
            read: *mut u32,
        ) -> i32;
    }

    /// Левый верхний угол видимого окна в координатах буфера. Мышь
    /// сообщает координаты буфера, а рисуем мы относительно окна, поэтому
    /// клик надо сдвигать на эту величину — иначе попадания «съезжают».
    pub fn window_origin() -> (i16, i16) {
        let mut info = ConsoleScreenBufferInfo::default();
        if unsafe { GetConsoleScreenBufferInfo(output_handle(), &mut info) } != 0 {
            (info.window.left, info.window.top)
        } else {
            (0, 0)
        }
    }

    /// Одно событие консоли: клавиша, клик или колесо.
    pub enum WinInput {
        Key(u16, u16, u16),
        Click(i16, i16),
        Scroll(i32),
    }

    /// Прочитать одно событие. Мышь приходит отдельной записью консоли,
    /// а не escape-последовательностью, поэтому разбираем её напрямую.
    pub fn read_input() -> Option<WinInput> {
        for _ in 0..64 {
            let mut rec = InputRecord::default();
            let mut read = 0u32;
            if unsafe { ReadConsoleInputW(input_handle(), &mut rec, 1, &mut read) } == 0 {
                return None;
            }
            if read == 0 {
                continue;
            }
            match rec.event_type {
                KEY_EVENT => {
                    if rec.key.down == 0 {
                        continue;
                    }
                    return Some(WinInput::Key(rec.key.vk, rec.key.ch, rec.key.repeat.max(1)));
                }
                MOUSE_EVENT => {
                    let mouse =
                        unsafe { (*(&rec as *const InputRecord as *const InputRecordMouse)).mouse };
                    if mouse.flags == MOUSE_WHEELED {
                        // в старшем слове buttons лежит прокрутка со знаком
                        let delta = ((mouse.buttons >> 16) as i16) as i32;
                        return Some(WinInput::Scroll(if delta > 0 { -1 } else { 1 }));
                    }
                    if mouse.flags == MOUSE_MOVED {
                        continue;
                    }
                    // нажатие левой кнопки; отпускание приходит с нулевым битом
                    if mouse.buttons & 0x0001 != 0 {
                        return Some(WinInput::Click(mouse.x, mouse.y));
                    }
                    continue;
                }
                _ => continue,
            }
        }
        None
    }

    pub fn enable_vt() -> bool {
        let Some(out) = get_out() else {
            return false;
        };
        set_out(out | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING)
    }

    /// Аварийно вернуть обычный режим консоли (после паники).
    pub fn restore_modes() {
        let in_mode = (ENABLE_PROCESSED_INPUT | ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT)
            & !ENABLE_VIRTUAL_TERMINAL_INPUT;
        set_in(in_mode);
        if let Some(out) = get_out() {
            set_out(out | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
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
    #[cfg(windows)]
    saved: Option<win::ConsoleMode>,
}

impl Terminal {
    pub fn enter(mouse: bool) -> Option<Terminal> {
        if !supported() {
            return None;
        }
        #[cfg(windows)]
        {
            let saved = win::ConsoleMode {
                input: win::get_in()?,
                output: win::get_out()?,
            };
            win::enable_vt();
            // raw-режим: без построчного ввода и эха, но с VT-последовательностями
            // ENABLE_QUICK_EDIT_MODE заставляет клик мышью включать выделение
            // и замораживать вывод — из-за него игра «залипала». Гасим его
            // и включаем расширенные флаги, иначе система игнорирует этот бит.
            //
            // ENABLE_VIRTUAL_TERMINAL_INPUT намеренно НЕ включаем: клавиши
            // разбираем из событий консоли сами, а с этим флагом те же нажатия
            // приходят ещё и escape-последовательностями — выходят двойные
            // нажатия и «случайные» действия.
            let in_mode = (saved.input
                & !(win::ENABLE_LINE_INPUT
                    | win::ENABLE_ECHO_INPUT
                    | win::ENABLE_PROCESSED_INPUT
                    | win::ENABLE_QUICK_EDIT_MODE
                    | win::ENABLE_VIRTUAL_TERMINAL_INPUT))
                | win::ENABLE_WINDOW_INPUT
                | win::ENABLE_EXTENDED_FLAGS
                | if mouse { win::ENABLE_MOUSE_INPUT } else { 0 };
            let out_mode = saved.output | win::ENABLE_PROCESSED_OUTPUT
                | win::ENABLE_VIRTUAL_TERMINAL_PROCESSING;
            if !win::set_in(in_mode) || !win::set_out(out_mode) {
                return None;
            }
            RAW_ACTIVE.store(true, Ordering::SeqCst);
            install_panic_hook();
            write_raw("\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H");
            if mouse {
                write_raw("\x1b[?1000h\x1b[?1006h");
            }
            return Some(Terminal {
                active: true,
                mouse,
                saved: Some(saved),
            });
        }
        #[cfg(not(windows))]
        {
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
            #[cfg(windows)]
            saved: None,
        })
        }
    }

    pub fn leave(&mut self) {
        if !self.active {
            return;
        }
        if self.mouse {
            write_raw("\x1b[?1006l\x1b[?1000l");
        }
        write_raw("\x1b[?25h\x1b[?1049l");
        #[cfg(windows)]
        {
            if let Some(saved) = self.saved.take() {
                win::set_in(saved.input);
                win::set_out(saved.output);
            }
        }
        #[cfg(not(windows))]
        let _ = stty(&["sane"]);
        RAW_ACTIVE.store(false, Ordering::SeqCst);
        self.active = false;
    }

    /// Размер терминала (строки, столбцы).
    ///
    /// Сначала спрашиваем консоль по-настоящему: переменные окружения мы
    /// выставляем сами при входе в TUI, поэтому после изменения окна они
    /// устаревают, и кадр рисуется под старый размер. Окружение — только
    /// запасной путь для тестов и вывода в файл.
    pub fn size() -> (usize, usize) {
        if let Some((rows, cols)) = Self::size_live() {
            return (rows.max(10), cols.max(20));
        }
        if let Some(rows) = std::env::var("LINES")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
        {
            let cols = std::env::var("COLUMNS")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(80);
            return (rows.max(10), cols.max(20));
        }
        (24, 80)
    }

    /// Живой размер окна: переспрашивает консоль, без кэша и окружения.
    pub fn size_live() -> Option<(usize, usize)> {
        #[cfg(windows)]
        {
            if let Some(size) = win::size() {
                return Some(size);
            }
        }
        #[cfg(not(windows))]
        {
            if let Some(size) = term_size_from_stty() {
                return Some(size);
            }
        }
        None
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
        #[cfg(unix)]
        let _ = stty(&["sane"]);
        #[cfg(windows)]
        win::restore_modes();
    }
}

/// Фоновое чтение stdin в канал. Поток живёт до конца процесса.
pub fn spawn_reader() -> Receiver<Vec<u8>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        #[cfg(windows)]
        {
            // В Windows консоль отдаёт не поток байт, а события клавиш:
            // переводим их в обычные байты escape-последовательностей,
            // чтобы разборщик выше остался тем же.
            loop {
                let Some(input) = win::read_input() else {
                    continue;
                };
                let bytes = match input {
                    win::WinInput::Key(vk, ch, repeat) => windows_key_bytes(vk, ch, repeat),
                    // тот же SGR-формат, что приходит из терминала на Unix,
                    // поэтому общий разборщик менять не пришлось
                    win::WinInput::Click(x, y) => {
                        let (ox, oy) = win::window_origin();
                        format!("\x1b[<0;{};{}M", x - ox + 1, y - oy + 1)
                    }
                    win::WinInput::Scroll(dir) => {
                        if dir < 0 {
                            "\x1b[<64;1;1M".to_string()
                        } else {
                            "\x1b[<65;1;1M".to_string()
                        }
                    }
                };
                if tx.send(bytes.into_bytes()).is_err() {
                    break;
                }
            }
            return;
        }
        #[cfg(not(windows))]
        {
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
        }
    });
    rx
}

/// Перевод события клавиатуры Windows в байты для общего разборщика.
#[cfg(windows)]
fn windows_key_bytes(vk: u16, ch: u16, repeat: u16) -> String {
    let mut out = String::new();
    // Esc, Tab, Enter и Backspace приходят и с ненулевым символом, поэтому
    // проверяем VK первым: иначе Esc терялся как управляющий символ
    // и выйти назад по Esc на Windows было невозможно.
    match vk {
        0x1B => return "\x1b".to_string(),
        0x09 => return "\t".to_string(),
        0x0D => return "\r".to_string(),
        0x08 => return "\x7f".to_string(),
        _ => {}
    }
    // специальные клавиши приходят с нулевым символом — шлём escape-коды
    if ch == 0 {
        match vk {
            0x26 => out.push_str("\x1b[A"),          // вверх
            0x28 => out.push_str("\x1b[B"),          // вниз
            0x27 => out.push_str("\x1b[C"),          // вправо
            0x25 => out.push_str("\x1b[D"),          // влево
            0x21 => out.push_str("\x1b[5~"),         // PageUp
            0x22 => out.push_str("\x1b[6~"),         // PageDown
            0x24 => out.push_str("\x1b[H"),          // Home
            0x23 => out.push_str("\x1b[F"),          // End
            0x2E => out.push_str("\x1b[3~"),         // Delete
            0x09 => out.push('\t'),                  // Tab
            0x0D => out.push('\r'),                  // Enter
            0x1B => out.push('\x1b'),                // Esc
            0x08 => out.push('\x7f'),                // Backspace
            _ => {}
        }
        return out;
    }
    if vk == 0x0D || ch == 0x0D {
        return "\r".to_string();
    }
    if let Some(c) = char::from_u32(ch as u32) {
        // Backspace в консоли приходит как 0x08
        let c = if c == '\u{8}' { '\u{7f}' } else { c };
        for _ in 0..repeat.max(1).min(8) {
            out.push(c);
        }
    }
    out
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

    #[test]
    fn input_record_matches_windows_layout() {
        // INPUT_RECORD на 64-битной Windows — 20 байт: 2 байта типа + 2 выравнивания
        // + KEY_EVENT_RECORD (4 + 2 + 2 + 2 + 2 + 4 = 16).
        use super::win_types::{InputRecord, KeyEventRecord};
        assert_eq!(std::mem::size_of::<InputRecord>(), 20);
        assert_eq!(std::mem::size_of::<KeyEventRecord>(), 16);
        assert_eq!(std::mem::offset_of!(InputRecord, key), 4);
        assert_eq!(std::mem::offset_of!(KeyEventRecord, down), 0);
        assert_eq!(std::mem::offset_of!(KeyEventRecord, repeat), 4);
        assert_eq!(std::mem::offset_of!(KeyEventRecord, vk), 6);
        assert_eq!(std::mem::offset_of!(KeyEventRecord, ch), 10);
    }
}

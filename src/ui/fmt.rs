//! Оформление терминала: цвета, полоски, рамки, выравнивание.

use std::sync::atomic::{AtomicBool, Ordering};

pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[2m";
pub const ITALIC: &str = "\x1b[3m";
pub const RED: &str = "\x1b[38;5;203m";
pub const GREEN: &str = "\x1b[38;5;114m";
pub const YELLOW: &str = "\x1b[38;5;221m";
pub const CYAN: &str = "\x1b[38;5;80m";
pub const MAGENTA: &str = "\x1b[38;5;176m";
pub const GOLD: &str = "\x1b[38;5;220m";
pub const WHITE: &str = "\x1b[38;5;255m";
pub const GRAY: &str = "\x1b[38;5;245m";
pub const DARKGRAY: &str = "\x1b[38;5;240m";
pub const ORANGE: &str = "\x1b[38;5;216m";
pub const BLUE: &str = "\x1b[38;5;111m";
pub const PINK: &str = "\x1b[38;5;218m";
pub const LAVENDER: &str = "\x1b[38;5;183m";

static COLOR: AtomicBool = AtomicBool::new(true);

pub fn set_color(enabled: bool) {
    COLOR.store(enabled, Ordering::Relaxed);
}

pub fn color_enabled() -> bool {
    COLOR.load(Ordering::Relaxed)
}

/// Покрасить текст, если цвета включены.
pub fn c(text: impl AsRef<str>, code: &str) -> String {
    if color_enabled() {
        format!("{}{}{}", code, text.as_ref(), RESET)
    } else {
        text.as_ref().to_string()
    }
}

pub fn bold(text: impl AsRef<str>) -> String {
    c(text, BOLD)
}

pub fn dim(text: impl AsRef<str>) -> String {
    c(text, DIM)
}

/// Ширина «холста»: подстраивается под терминал, но не ломает вёрстку.
///
/// Главное правило — кадр никогда не бывает шире экрана: иначе терминал
/// переносит строки сам, левый край уезжает и рамки рвутся. Поэтому сверху
/// режем по фактическим колонкам, а снизу держим мягкий минимум только
/// тогда, когда места действительно хватает.
pub fn width() -> usize {
    let cols = std::env::var("COLUMNS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(84);
    width_for(cols)
}

/// Ширина кадра под конкретное число колонок терминала.
///
/// Вынесена отдельно, чтобы её можно было проверить тестом без переменных
/// окружения: кадр обязан помещаться в экран на любой разумной ширине.
pub fn width_for(cols: usize) -> usize {
    // на узком окне терять колонку под перенос бессмысленно, но и занять
    // последнюю нельзя — правый край рамки ляжет на грань переноса
    if cols <= 40 {
        return cols.saturating_sub(1).max(20);
    }
    // 150 — предел читаемости; дальше строки растягиваются в нечитаемую ленту
    cols.min(150) - 2
}

/// Длина строки без ANSI-последовательностей.
pub fn visible_len(s: &str) -> usize {
    let mut len = 0;
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for n in chars.by_ref() {
                    if n.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            len += 1;
        }
    }
    len
}

/// Убрать ANSI-последовательности, получив чистый текст.
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for n in chars.by_ref() {
                    if n.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn truncate_visible(s: &str, max: usize) -> String {
    if visible_len(s) <= max {
        return s.to_string();
    }
    let mut out = String::new();
    let mut len = 0;
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            out.push(ch);
            if chars.peek() == Some(&'[') {
                out.push(chars.next().unwrap());
                for n in chars.by_ref() {
                    out.push(n);
                    if n.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if len + 1 >= max {
            out.push('…');
            break;
        }
        out.push(ch);
        len += 1;
    }
    if color_enabled() {
        out.push_str(RESET);
    }
    out
}

pub fn pad_right(s: &str, width: usize) -> String {
    let len = visible_len(s);
    if len >= width {
        return s.to_string();
    }
    format!("{}{}", s, " ".repeat(width - len))
}

pub fn pad_left(s: &str, width: usize) -> String {
    let len = visible_len(s);
    if len >= width {
        return s.to_string();
    }
    format!("{}{}", " ".repeat(width - len), s)
}

pub fn center(s: &str, width: usize) -> String {
    let len = visible_len(s);
    if len >= width {
        return s.to_string();
    }
    let left = (width - len) / 2;
    let right = width - len - left;
    format!("{}{}{}", " ".repeat(left), s, " ".repeat(right))
}

/// Полоска прогресса из блоков.
pub fn bar(value: f32, max: f32, width: usize, color: &str) -> String {
    if width == 0 {
        return String::new();
    }
    let ratio = if max <= 0.0 {
        0.0
    } else {
        (value / max).clamp(0.0, 1.0)
    };
    let filled = (ratio * width as f32).round() as usize;
    let filled = filled.min(width);
    let mut out = String::new();
    if filled > 0 {
        let chunk = "█".repeat(filled);
        out.push_str(&if color_enabled() {
            format!("{}{}{}", color, chunk, RESET)
        } else {
            chunk
        });
    }
    if filled < width {
        let chunk = "░".repeat(width - filled);
        out.push_str(&if color_enabled() {
            format!("{}{}{}", DARKGRAY, chunk, RESET)
        } else {
            chunk
        });
    }
    out
}

/// Полоска со своим значением и подписью: `Сытость [████░░] 62`
pub fn stat_row(label: &str, value: f32, width: usize, color: &str) -> String {
    let bw = width.saturating_sub(12).max(6);
    format!(
        "{} {} {}",
        pad_right(label, 10),
        bar(value, 100.0, bw, color),
        pad_left(&format!("{:.0}", value), 4)
    )
}

/// Рамка вокруг готовых строк (уже без рамки).
pub fn frame(title: &str, lines: &[String], width: usize, border_color: &str) -> Vec<String> {
    let mut out = Vec::new();
    let inner = width.saturating_sub(2);
    let t = truncate_visible(title, inner.saturating_sub(3));
    let title_part = if t.is_empty() {
        String::new()
    } else {
        format!(" {} ", t)
    };
    let k = inner.saturating_sub(1 + visible_len(&title_part));
    let mut top = String::new();
    top.push_str(&c("╭─", border_color));
    top.push_str(&title_part);
    top.push_str(&c(format!("{}╮", "─".repeat(k)), border_color));
    out.push(top);
    for line in lines {
        let body = pad_right(
            &truncate_visible(line, inner.saturating_sub(2)),
            inner.saturating_sub(2),
        );
        out.push(format!(
            "{} {} {}",
            c("│", border_color),
            body,
            c("│", border_color)
        ));
    }
    out.push(format!(
        "{}{}{}",
        c("╰", border_color),
        c("─".repeat(inner), border_color),
        c("╯", border_color)
    ));
    out
}

/// Простая горизонтальная линия.
pub fn rule(width: usize) -> String {
    c("─".repeat(width), DARKGRAY)
}

/// Заголовок-строка с левым и правым содержимым.
pub fn split_line(left: &str, right: &str, width: usize) -> String {
    let l = visible_len(left);
    let r = visible_len(right);
    if l + r + 1 >= width {
        return truncate_visible(&format!("{} {}", left, right), width);
    }
    format!("{}{}{}", left, " ".repeat(width - l - r), right)
}

/// Разбить текст по словам на строки шириной не больше width.
pub fn wrap(text: &str, width: usize, prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if line.is_empty() {
            line.push_str(word);
        } else if visible_len(&line) + 1 + visible_len(word) <= width {
            line.push(' ');
            line.push_str(word);
        } else {
            out.push(format!("{}{}", prefix, line));
            line = word.to_string();
        }
    }
    if !line.is_empty() {
        out.push(format!("{}{}", prefix, line));
    }
    out
}

/// Склонение существительных: 1 питомец, 2 питомца, 5 питомцев.
pub fn plural(n: u64, one: &str, few: &str, many: &str) -> String {
    let n10 = n % 10;
    let n100 = n % 100;
    let form = if n10 == 1 && n100 != 11 {
        one
    } else if (2..=4).contains(&n10) && !(12..=14).contains(&n100) {
        few
    } else {
        many
    };
    format!("{} {}", n, form)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_len_ignores_ansi() {
        let s = format!("{}{}{}", RED, "привет", RESET);
        assert_eq!(visible_len(&s), 6);
    }

    #[test]
    fn frame_never_wider_than_terminal() {
        // Кадр, который шире экрана, терминал переносит сам — рамки рвутся,
        // а левый край уезжает. Это ровно тот баг, что был на скриншоте.
        for cols in [20, 30, 40, 41, 50, 60, 66, 70, 80, 100, 120, 150, 200] {
            let w = width_for(cols);
            assert!(
                w <= cols,
                "frame width {w} does not fit into {cols} columns"
            );
        }
    }

    #[test]
    fn frame_uses_almost_all_width() {
        // Слишком узкий кадр — тоже дефект: половина экрана пустует.
        for cols in [41, 60, 66, 80, 100, 150] {
            let w = width_for(cols);
            assert!(
                cols - w <= 2,
                "frame {w} wastes {} columns of {cols}",
                cols - w
            );
        }
    }

    #[test]
    fn frame_at_tiny_width_stays_sane() {
        // Совсем узкое окно: отдаём чуть меньше экрана, но не схлопываемся в ноль.
        assert_eq!(width_for(20), 20);
        assert_eq!(width_for(0), 20);
        assert_eq!(width_for(40), 39);
    }

    #[test]
    fn padding_is_aligned() {
        let s = c("ok", GREEN);
        assert_eq!(visible_len(&pad_right(&s, 5)), 5);
        assert_eq!(visible_len(&pad_left(&s, 5)), 5);
        assert_eq!(visible_len(&center(&s, 6)), 6);
    }

    #[test]
    fn truncation_keeps_length() {
        let s = "абвгдеёжзийклмнопрстуфхцчшщ";
        let t = truncate_visible(s, 10);
        assert!(visible_len(&t) <= 10);
    }

    #[test]
    fn bar_has_fixed_width() {
        for v in [0.0, 50.0, 100.0, 200.0, -5.0] {
            assert_eq!(visible_len(&bar(v, 100.0, 20, GREEN)), 20);
        }
    }

    #[test]
    fn frame_lines_have_equal_width() {
        let lines = vec!["первая".to_string(), "вторая строка".to_string()];
        let f = frame("тест", &lines, 40, CYAN);
        assert_eq!(f.len(), 4);
        let w = visible_len(&f[1]);
        for line in &f {
            assert_eq!(visible_len(line), w, "неровная рамка: {:?}", line);
        }
    }

    #[test]
    fn wrap_respects_width() {
        let text = "Это довольно длинный текст, который нужно перенести по словам аккуратно";
        let lines = wrap(text, 20, "");
        for l in &lines {
            assert!(visible_len(l) <= 20, "длинная строка: {}", l);
        }
    }

    #[test]
    fn plural_forms() {
        assert_eq!(plural(1, "питомец", "питомца", "питомцев"), "1 питомец");
        assert_eq!(plural(2, "питомец", "питомца", "питомцев"), "2 питомца");
        assert_eq!(plural(5, "питомец", "питомца", "питомцев"), "5 питомцев");
        assert_eq!(plural(11, "питомец", "питомца", "питомцев"), "11 питомцев");
        assert_eq!(plural(21, "питомец", "питомца", "питомцев"), "21 питомец");
        assert_eq!(
            plural(112, "питомец", "питомца", "питомцев"),
            "112 питомцев"
        );
    }

    #[test]
    fn no_color_mode_is_plain() {
        set_color(false);
        assert_eq!(c("x", RED), "x");
        assert_eq!(bar(50.0, 100.0, 4, GREEN), "██░░");
        set_color(true);
    }
}

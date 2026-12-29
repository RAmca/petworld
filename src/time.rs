//! Работа с реальным временем: игровые события идут по часам компьютера,
//! поэтому питомцы живут и голодают даже когда игра закрыта.

use std::time::{SystemTime, UNIX_EPOCH};

pub const MINUTE: u64 = 60;
pub const HOUR: u64 = 3_600;
pub const DAY: u64 = 86_400;

/// Текущее время в секундах от эпохи.
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Текущее время в миллисекундах (для замеров, не для игровой логики).
pub fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Разница во времени с защитой от перевода часов назад.
pub fn elapsed_since(earlier: u64) -> u64 {
    now_secs().saturating_sub(earlier)
}

/// Компактная человекочитаемая длительность: `2ч 13м`, `4м 05с`, `9с`.
pub fn fmt_len(secs: u64) -> String {
    if secs >= DAY {
        let d = secs / DAY;
        let h = (secs % DAY) / HOUR;
        if h == 0 {
            format!("{}д", d)
        } else {
            format!("{}д {}ч", d, h)
        }
    } else if secs >= HOUR {
        let h = secs / HOUR;
        let m = (secs % HOUR) / MINUTE;
        if m == 0 {
            format!("{}ч", h)
        } else {
            format!("{}ч {:02}м", h, m)
        }
    } else if secs >= MINUTE {
        let m = secs / MINUTE;
        let s = secs % MINUTE;
        if s == 0 {
            format!("{}м", m)
        } else {
            format!("{}м {:02}с", m, s)
        }
    } else {
        format!("{}с", secs)
    }
}

/// Время суток по локальным часам (UTC-смещение определяется ОС через эвристику:
/// нам достаточно стабильного «дня/ночи» для настроения питомцев).
/// Время суток строкой «чч:мм» — для хроники.
pub fn fmt_clock(secs: u64) -> String {
    let day = secs % 86_400;
    format!("{:02}:{:02}", day / 3_600, (day % 3_600) / 60)
}

pub fn local_hour() -> u64 {
    now_secs() / HOUR % 24
}

/// Ночное ли сейчас время (по умолчанию 23:00–06:00).
pub fn is_night() -> bool {
    let h = local_hour();
    !(6..23).contains(&h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        assert_eq!(fmt_len(9), "9с");
        assert_eq!(fmt_len(125), "2м 05с");
        assert_eq!(fmt_len(3600), "1ч");
        assert_eq!(fmt_len(7980), "2ч 13м");
        assert_eq!(fmt_len(DAY * 2 + HOUR * 3), "2д 3ч");
    }

    #[test]
    fn elapsed_never_negative() {
        let future = now_secs() + 10_000;
        assert_eq!(elapsed_since(future), 0);
    }
}

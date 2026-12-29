//! Хроника — живая лента того, что происходит с отрядом.
//!
//! Пишется только про питомцев, которые сейчас в отряде: за остальными
//! интересно наблюдать, но рассказывать о каждом — значит утопить ленту.
//! Одна запись не чаще раза в тридцать секунд, чтобы хроника оставалась
//! читаемой, а не превращалась в бегущую строку. События похода — исключение:
//! это сюжет, он пишется всегда.
//!
//! Погода и настроение подмешиваются к записям: в дождь питомец ворчит,
//! в солнце жмурится, а злой питомец язвит даже когда его гладят.

use crate::pet::Mood;
use crate::time::MINUTE;

/// Сколько строк видно в окошке хроники.
pub const MAX_LINES: usize = 20;
/// Минимальный зазор между бытовыми записями.
pub const MIN_GAP: u64 = 30;
/// Сколько дней помним записи, прежде чем простить старые.
pub const HISTORY_DAYS: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Быт: покормили, погладили, уложили спать.
    Care,
    /// Дорога: шаги далёкого похода.
    Road,
    /// Бой: начало, победа, поражение.
    Battle,
    /// Мир: погода, события, находки.
    World,
    /// Почтовая сумка и рынок.
    News,
}

impl Kind {
    pub fn color(self) -> &'static str {
        match self {
            Kind::Care => "\x1b[38;5;150m",
            Kind::Road => "\x1b[38;5;179m",
            Kind::Battle => "\x1b[38;5;203m",
            Kind::World => "\x1b[38;5;111m",
            Kind::News => "\x1b[38;5;183m",
        }
    }

    pub fn mark(self) -> &'static str {
        match self {
            Kind::Care => "♥",
            Kind::Road => "↟",
            Kind::Battle => "⚔",
            Kind::World => "☀",
            Kind::News => "✉",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub at: u64,
    pub pet: Option<String>,
    pub text: String,
    pub kind: Kind,
    pub mood: Mood,
    /// Погодная или настроенческая приписка — уже готовая строка.
    pub tail: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub struct Chronicle {
    entries: Vec<Entry>,
    last_at: u64,
}

impl Default for Chronicle {
    fn default() -> Self {
        Chronicle::new()
    }
}

impl Chronicle {
    pub fn new() -> Chronicle {
        Chronicle {
            entries: Vec::new(),
            last_at: 0,
        }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Текст последней записи — нужен, чтобы не повторять одно и то же.
    pub fn last_text(&self) -> Option<&str> {
        self.entries.last().map(|e| e.text.as_str())
    }

    /// Эта фраза уже мелькала в последних `window` записях?
    ///
    /// Проверять только последнюю строку мало: на скриншоте одна и та же
    /// реплика шла через одну, и лента выглядела заевшей пластинкой.
    pub fn said_recently(&self, text: &str, window: usize) -> bool {
        let n = window.max(1);
        let start = self.entries.len().saturating_sub(n);
        self.entries[start..].iter().any(|e| e.text == text)
    }

    /// Последние `n` записей, свежие снизу.
    pub fn recent(&self, n: usize) -> &[Entry] {
        let start = self.entries.len().saturating_sub(n);
        &self.entries[start..]
    }

    /// Пройден ли зазор: с прошлой записи прошло достаточно времени.
    pub fn ready(&self, now: u64) -> bool {
        now.saturating_sub(self.last_at) >= MIN_GAP
    }

    /// Бытовое событие: пишется, только если прошло достаточно времени.
    pub fn say(
        &mut self,
        now: u64,
        pet: Option<&str>,
        text: impl Into<String>,
        kind: Kind,
        mood: Mood,
        tail: Option<&'static str>,
    ) -> bool {
        if !self.ready(now) {
            return false;
        }
        self.write(now, pet, text, kind, mood, tail);
        true
    }

    /// Сюжетное событие: пишется всегда (поход, бой, находка).
    pub fn say_now(
        &mut self,
        now: u64,
        pet: Option<&str>,
        text: impl Into<String>,
        kind: Kind,
        mood: Mood,
        tail: Option<&'static str>,
    ) {
        self.write(now, pet, text, kind, mood, tail);
    }

    fn write(
        &mut self,
        now: u64,
        pet: Option<&str>,
        text: impl Into<String>,
        kind: Kind,
        mood: Mood,
        tail: Option<&'static str>,
    ) {
        self.last_at = now.max(self.last_at);
        self.entries.push(Entry {
            at: now,
            pet: pet.map(|s| s.to_string()),
            text: text.into(),
            kind,
            mood,
            tail,
        });
        // Держим только разумный хвост истории и подрезаем совсем старое.
        let horizon = HISTORY_DAYS * 24 * 60 * MINUTE;
        if now > horizon {
            let cut = now - horizon;
            self.entries.retain(|e| e.at >= cut);
        }
        if self.entries.len() > MAX_LINES * 8 {
            let drop = self.entries.len() - MAX_LINES * 8;
            self.entries.drain(..drop);
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Строки для сейва: `chronicle|at|pet|kind|mood|text`.
    pub fn save_lines(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|e| {
                format!(
                    "chronicle|{}|{}|{}|{}|{}",
                    e.at,
                    e.pet.clone().unwrap_or_default(),
                    e.kind as u8,
                    e.mood as u8,
                    e.text.replace('|', "/")
                )
            })
            .collect()
    }

    /// Одна строка из сейва.
    pub fn load_line(&mut self, rest: &str) {
        let parts: Vec<&str> = rest.splitn(5, '|').collect();
        if parts.len() < 5 {
            return;
        }
        let at = parts[0].parse::<u64>().unwrap_or(0);
        let pet = if parts[1].is_empty() {
            None
        } else {
            Some(parts[1].to_string())
        };
        let kind = match parts[2].parse::<u8>().unwrap_or(0) {
            1 => Kind::Road,
            2 => Kind::Battle,
            3 => Kind::World,
            4 => Kind::News,
            _ => Kind::Care,
        };
        let mood = match parts[3].parse::<u8>().unwrap_or(0) {
            1 => Mood::Content,
            2 => Mood::Sad,
            3 => Mood::Sick,
            4 => Mood::Asleep,
            5 => Mood::Hateful,
            _ => Mood::Happy,
        };
        self.entries.push(Entry {
            at,
            pet,
            text: parts[4].to_string(),
            kind,
            mood,
            tail: None,
        });
        self.last_at = self.last_at.max(at);
    }
}

/// Хвост к записи в зависимости от погоды: дождь, жара, гроза и так далее.
pub fn weather_tail(event: Option<&crate::events::WorldEvent>, now: u64) -> Option<&'static str> {
    let e = event?;
    if !e.is_active(now) {
        return None;
    }
    Some(match e.def().id {
        "rain" => "капли стучат по спине",
        "heat" => "воздух дрожит от жара",
        "storm" => "вдалеке громыхает гроза",
        "sun" => "солнце припекает макушку",
        "moon" => "луна светит так, что видно тени",
        "bloom" => "в воздухе кружит пыльца",
        "love_tide" => "настроение само ползёт вверх",
        "psi_storm" => "в голове шумит чужими мыслями",
        "metal_hum" => "откуда-то гудит металл",
        "fumes" => "пахнет сладковатой химией",
        "sandstorm" => "песок скрипит на зубах",
        "echo" => "звуки возвращаются эхом",
        "blood_moon" => "луна красная, и на душе тревожно",
        "frost" => "иней хрустит под лапами",
        "eclipse" => "свет померк, и стало тише",
        "chaos_surge" => "мир идёт трещинами",
        "starfall" => "по небу чертят звёзды",
        "time_distortion" => "минуты тянутся неправильно",
        "dream_mist" => "в голове плавают сны",
        "gale" => "ветер забирается под шерсть",
        _ => "погода странная",
    })
}

/// Хвост к записи по настроению питомца.
pub fn mood_tail(mood: Mood) -> Option<&'static str> {
    match mood {
        Mood::Happy => Some("доволен"),
        Mood::Content => None,
        Mood::Sad => Some("смотрит в сторону"),
        Mood::Sick => Some("дрожит мелкой дрожью"),
        Mood::Asleep => Some("сквозь сон"),
        Mood::Hateful => Some("рычит вполголоса"),
    }
}

/// Реакции на бытовые действия. Возвращает (что пишем, как это выглядит).
pub fn care_line(mood: Mood, action: &str) -> &'static str {
    match (mood, action) {
        (Mood::Hateful, "feed") => "жадно съедает всё и даже не смотрит в ответ",
        (Mood::Hateful, "pat") => "отдёргивается — гладить себя не даёт",
        (Mood::Hateful, "play") => "играет зло, переворачивая всё вверх дном",
        (Mood::Sad, "feed") => "ест вяло, оставляя половину",
        (Mood::Sad, "pat") => "прижимается и надолго не отпускает",
        (Mood::Sad, "play") => "сначала отказывается, потом втягивается",
        (Mood::Happy, "feed") => "чавкает так, что слышно на весь дом",
        (Mood::Happy, "pat") => "растекается от удовольствия и виляет хвостом",
        (Mood::Happy, "play") => "носится по кругу, поднимая пыль",
        (Mood::Sick, "water") => "делает глоток и ложится обратно",
        (_, "feed") => "неторопливо съедает всё",
        (_, "water") => "лакает неспешно",
        (_, "pat") => "закрывает глаза и мурчит",
        (_, "play") => "возится со всем азартом",
        (_, "wash") => "терпит, косясь на воду",
        (_, "sleep") => "сворачивается клубком и засыпает",
        (_, "wake") => "потягивается и нехотя встаёт",
        (_, "train") => "разминается, отрабатывая приём",
        (_, "scold") => "опускает голову, но не выглядит раскаявшимся",
        (_, "toy") => "хватает игрушку и таскает её повсюду",
        _ => "возится рядом",
    }
}

/// Мелкие события для хроники — «просто так», когда ничего не происходит.
/// Требование библиотеки: каждый релиз пополняем пару таких.
pub fn idle_lines() -> &'static [&'static str] {
    &[
        "тащит в угол сухую ветку и долго её обнюхивает",
        "садится перед лужей и смотрит на своё отражение",
        "приносит камешек и ждёт, что его похвалят",
        "поймал солнечный зайчик и потерял его у порога",
        "пересчитывает свои находки, перекладывая их по цвету",
        "проверяет, не осталось ли чего в миске",
        "разглядывает мотылька, пока тот не улетел",
        "устраивается на самом тёплом месте и жмурится",
        "притаскивает из сарая верёвку и затевает с ней игру",
        "долго сидит у двери, прислушиваясь к улице",
        "пробует лапой воду в ведре — и делает вид, что не испугался",
        "выбирает место для сна и переносит его трижды",
    ]
}

/// Что снится спящему питомцу.
pub fn sleep_lines() -> &'static [&'static str] {
    &[
        "видит во сне широкое поле и бежит по нему без оглядки",
        "перебирает лапами — будто куда-то идёт",
        "вздыхает во сне и прячет нос в хвост",
        "причмокивает, как будто нашёл что-то вкусное",
        "ворочается и подгребает под себя подстилку",
        "чуть слышно поскуливает, потом успокаивается",
        "дёргает ухом — снится охота",
        "сворачивается клубком и вздыхает так, что дрожит шерсть",
        "во сне важно кивает — видимо, ему что-то поручили",
        "просыпается на секунду, проверяет, что все дома, и снова спит",
        "тянет лапу к кому-то невидимому и улыбается",
        "бормочет что-то себе под нос и поджимает задние лапы",
        "прячет морду в подушку, когда за окном хлопает ставня",
        "спит так крепко, что не слышит, как его зовут по имени",
    ]
}

/// Что питомец говорит, заметив погоду.
pub fn weather_lines() -> &'static [&'static str] {
    &[
        "высовывает нос на улицу и принюхивается",
        "жуётся у входа, не решаясь выйти",
        "поглядывает на небо и что-то бурчит",
        "устраивается у окна и наблюдает за погодой",
        "прячется под перевёрнутой корзиной",
        "возвращается мокрым и с достоинством отряхивается",
        "щурится и не хочет выходить из тени",
    ]
}

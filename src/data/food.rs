//! Продукты: пять категорий по десять видов.
//!
//! У питомца есть любимая категория и любимый продукт внутри неё.
//! Продукты находятся в походах, покупаются в магазине и готовятся на кухне.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FoodCategory {
    Meat,
    Vegetables,
    Fruits,
    Grains,
    Sweets,
}

impl FoodCategory {
    pub const ALL: [FoodCategory; 5] = [
        FoodCategory::Meat,
        FoodCategory::Vegetables,
        FoodCategory::Fruits,
        FoodCategory::Grains,
        FoodCategory::Sweets,
    ];

    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn key(self) -> &'static str {
        match self {
            FoodCategory::Meat => "meat",
            FoodCategory::Vegetables => "veg",
            FoodCategory::Fruits => "fruit",
            FoodCategory::Grains => "grain",
            FoodCategory::Sweets => "sweet",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            FoodCategory::Meat => "Мясо",
            FoodCategory::Vegetables => "Овощи",
            FoodCategory::Fruits => "Фрукты",
            FoodCategory::Grains => "Крупы",
            FoodCategory::Sweets => "Сладости",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            FoodCategory::Meat => "\x1b[38;5;174m",
            FoodCategory::Vegetables => "\x1b[38;5;112m",
            FoodCategory::Fruits => "\x1b[38;5;214m",
            FoodCategory::Grains => "\x1b[38;5;180m",
            FoodCategory::Sweets => "\x1b[38;5;218m",
        }
    }

    pub fn parse(s: &str) -> Option<FoodCategory> {
        FoodCategory::ALL.into_iter().find(|c| c.key() == s)
    }
}

pub struct FoodDef {
    pub id: &'static str,
    pub name: &'static str,
    pub category: FoodCategory,
    /// Насыщение (единиц сытости).
    pub satiety: f32,
    /// Настроение от обычной еды.
    pub joy: f32,
    /// Насколько еда «ненавистна», если питомцу она не нравится (0..1).
    pub aversion: f32,
}

macro_rules! food {
    ($id:literal, $name:literal, $cat:ident, $sat:literal, $joy:literal, $av:literal) => {
        FoodDef {
            id: $id,
            name: $name,
            category: FoodCategory::$cat,
            satiety: $sat,
            joy: $joy,
            aversion: $av,
        }
    };
}

pub static FOODS: &[FoodDef] = &[
    // мясо — много сытости, мало радости
    food!("chicken", "Курица", Meat, 26.0, 6.0, 0.30),
    food!("beef", "Говядина", Meat, 32.0, 7.0, 0.20),
    food!("pork", "Свинина", Meat, 34.0, 7.0, 0.25),
    food!("mutton", "Баранина", Meat, 31.0, 6.0, 0.45),
    food!("fish", "Рыба", Meat, 22.0, 9.0, 0.50),
    food!("turkey", "Индейка", Meat, 28.0, 8.0, 0.20),
    food!("duck", "Утка", Meat, 30.0, 8.0, 0.30),
    food!("rabbit", "Кролик", Meat, 27.0, 7.0, 0.25),
    food!("venison", "Оленина", Meat, 33.0, 6.0, 0.35),
    food!("sausage", "Колбаса", Meat, 24.0, 13.0, 0.35),
    // овощи — сытость и здоровье
    food!("carrot", "Морковь", Vegetables, 16.0, 8.0, 0.20),
    food!("potato", "Картофель", Vegetables, 24.0, 7.0, 0.15),
    food!("beet", "Свёкла", Vegetables, 18.0, 7.0, 0.45),
    food!("cabbage", "Капуста", Vegetables, 17.0, 6.0, 0.35),
    food!("cucumber", "Огурец", Vegetables, 13.0, 9.0, 0.20),
    food!("tomato", "Помидор", Vegetables, 15.0, 10.0, 0.20),
    food!("pumpkin", "Тыква", Vegetables, 22.0, 8.0, 0.25),
    food!("onion", "Лук", Vegetables, 14.0, 4.0, 0.70),
    food!("pepper", "Перец", Vegetables, 15.0, 9.0, 0.40),
    food!("broccoli", "Брокколи", Vegetables, 16.0, 7.0, 0.55),
    // фрукты — радость
    food!("apple", "Яблоко", Fruits, 14.0, 16.0, 0.10),
    food!("banana", "Банан", Fruits, 16.0, 17.0, 0.15),
    food!("pear", "Груша", Fruits, 14.0, 15.0, 0.15),
    food!("orange", "Апельсин", Fruits, 13.0, 18.0, 0.20),
    food!("grapes", "Виноград", Fruits, 12.0, 19.0, 0.15),
    food!("peach", "Персик", Fruits, 13.0, 18.0, 0.15),
    food!("plum", "Слива", Fruits, 12.0, 15.0, 0.25),
    food!("watermelon", "Арбуз", Fruits, 18.0, 20.0, 0.10),
    food!("melon", "Дыня", Fruits, 17.0, 19.0, 0.15),
    food!("kiwi", "Киви", Fruits, 12.0, 16.0, 0.35),
    // крупы — бодрость и сытость
    food!("rice", "Рис", Grains, 25.0, 8.0, 0.10),
    food!("millet", "Пшено", Grains, 23.0, 7.0, 0.35),
    food!("oats", "Овёс", Grains, 24.0, 7.0, 0.25),
    food!("wheat", "Пшеница", Grains, 22.0, 6.0, 0.25),
    food!("buckwheat", "Гречка", Grains, 25.0, 8.0, 0.30),
    food!("corn", "Кукуруза", Grains, 21.0, 11.0, 0.15),
    food!("barley", "Ячмень", Grains, 22.0, 6.0, 0.40),
    food!("rye", "Рожь", Grains, 23.0, 6.0, 0.40),
    food!("quinoa", "Киноа", Grains, 20.0, 9.0, 0.30),
    food!("bulgur", "Булгур", Grains, 24.0, 8.0, 0.25),
    // сладости — максимум радости, мало сытости
    food!("honey", "Мёд", Sweets, 15.0, 24.0, 0.10),
    food!("chocolate", "Шоколад", Sweets, 13.0, 26.0, 0.10),
    food!("cookie", "Печенье", Sweets, 14.0, 22.0, 0.10),
    food!("candy", "Конфета", Sweets, 10.0, 25.0, 0.10),
    food!("cake", "Пирожное", Sweets, 16.0, 28.0, 0.08),
    food!("jam", "Варенье", Sweets, 12.0, 23.0, 0.10),
    food!("marshmallow", "Зефир", Sweets, 11.0, 24.0, 0.12),
    food!("marmalade", "Мармелад", Sweets, 11.0, 23.0, 0.12),
    food!("caramel", "Карамель", Sweets, 10.0, 22.0, 0.12),
    food!("syrup", "Сироп", Sweets, 9.0, 21.0, 0.20),
    // пополнение 0.8.0: травы с холмов и болот, горная ягода и смола
    food!("aronia", "Арония", Fruits, 14.0, 18.0, 0.12),
    food!("quince", "Айва", Fruits, 18.0, 15.0, 0.14),
    food!("cattail", "Рогоз", Vegetables, 12.0, 8.0, 0.22),
    food!("sorrel", "Щавель", Vegetables, 10.0, 12.0, 0.16),
    food!("gjetost", "Бурый сыр", Meat, 24.0, 16.0, 0.15),
];

pub fn food(id: &str) -> Option<&'static FoodDef> {
    FOODS.iter().find(|f| f.id == id)
}

pub fn food_index(id: &str) -> Option<usize> {
    FOODS.iter().position(|f| f.id == id)
}

/// Название продукта по индексу (для хроники и отчётов).
pub fn food_name(idx: usize) -> &'static str {
    FOODS.get(idx).map(|f| f.name).unwrap_or("продукт")
}

/// Название блюда по индексу.
pub fn dish_name(idx: usize) -> &'static str {
    DISHES.get(idx).map(|d| d.name).unwrap_or("блюдо")
}

/// Индекс первого продукта категории (для удобных диапазонов).
pub fn category_start(cat: FoodCategory) -> usize {
    FOODS.iter().position(|f| f.category == cat).unwrap_or(0)
}

pub fn by_category(cat: FoodCategory) -> Vec<&'static FoodDef> {
    FOODS.iter().filter(|f| f.category == cat).collect()
}

// ------------------------------------------------------------------ блюда ---

pub struct DishDef {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    /// Конкретные продукты из `FOODS` (по одному пункту на порцию).
    pub needs: &'static [&'static str],
    pub satiety: f32,
    pub joy: f32,
    pub health: f32,
    pub bond: f32,
}

macro_rules! dish {
    ($id:literal, $name:literal, $desc:literal, [$($item:literal),+], $sat:literal, $joy:literal, $hp:literal, $bond:literal) => {
        DishDef {
            id: $id,
            name: $name,
            desc: $desc,
            needs: &[$($item),+],
            satiety: $sat,
            joy: $joy,
            health: $hp,
            bond: $bond,
        }
    };
}

pub static DISHES: &[DishDef] = &[
    // ------------------------------------------------------------ сытное ---
    dish!(
        "stew",
        "Сытное рагу",
        "Говядина и коренья, томлённые до мягкости.",
        ["beef", "potato", "carrot"],
        62.0,
        18.0,
        6.0,
        2.0
    ),
    dish!(
        "feast",
        "Пир на весь отряд",
        "Мясо, рис и морковь — праздник для всех.",
        ["beef", "rice", "carrot"],
        72.0,
        52.0,
        14.0,
        5.0
    ),
    dish!(
        "broth",
        "Костный бульон",
        "Долго варится, но поднимает на ноги даже больного.",
        ["beef", "beef"],
        58.0,
        12.0,
        14.0,
        2.0
    ),
    dish!(
        "kebab",
        "Походный шашлык",
        "Свинина с перцем на углях. Сбегается весь лагерь.",
        ["pork", "pepper"],
        54.0,
        34.0,
        4.0,
        3.0
    ),
    dish!(
        "hunt_cut",
        "Охотничий нарез",
        "Оленина, просто и по-походному. Делится поровну.",
        ["venison", "venison", "venison"],
        76.0,
        20.0,
        8.0,
        2.0
    ),
    dish!(
        "meat_grain",
        "Мясо с крупой",
        "Курица и гречка. Классика, что не надоест.",
        ["chicken", "buckwheat"],
        64.0,
        26.0,
        10.0,
        3.0
    ),
    dish!(
        "buckwheat_meat",
        "Индейка с гречкой",
        "Нежирное мясо и рассыпчатая крупа.",
        ["turkey", "buckwheat"],
        58.0,
        24.0,
        12.0,
        3.0
    ),
    dish!(
        "venison_steak",
        "Оленина на камнях",
        "Запечена прямо на разогретом камне у костра.",
        ["venison", "pepper"],
        66.0,
        30.0,
        10.0,
        4.0
    ),
    dish!(
        "fish_soup",
        "Уха по-походному",
        "Рыба, картошка и лук — варится в одном котле.",
        ["fish", "potato", "onion"],
        48.0,
        26.0,
        12.0,
        3.0
    ),
    dish!(
        "shepherd_soup",
        "Похлёбка пастуха",
        "Баранина с ячменём и луком. Согревает до костей.",
        ["mutton", "barley", "onion"],
        52.0,
        20.0,
        10.0,
        3.0
    ),
    dish!(
        "hearty_pie",
        "Сытный мясной пирог",
        "Корочка из пшеницы, внутри говядина.",
        ["wheat", "beef", "beef"],
        74.0,
        32.0,
        14.0,
        4.0
    ),
    dish!(
        "full_pot",
        "Полный котёл",
        "Свинина, картофель, рис и груша — всего понемногу.",
        ["pork", "potato", "rice", "pear"],
        80.0,
        50.0,
        16.0,
        5.0
    ),
    dish!(
        "forest_feast",
        "Лесное угощение",
        "Кролик с капустой, дважды тушёной.",
        ["rabbit", "cabbage", "cabbage"],
        68.0,
        36.0,
        12.0,
        4.0
    ),
    dish!(
        "royal_table",
        "Королевский стол",
        "Говядина, виноград и шоколад — пир достойный прайма.",
        ["beef", "grapes", "chocolate"],
        70.0,
        62.0,
        14.0,
        6.0
    ),
    // -------------------------------------------------------- растительное ---
    dish!(
        "salad",
        "Фруктовый салат",
        "Яблоко и банан, нарезанные ровно и красиво.",
        ["apple", "banana"],
        30.0,
        40.0,
        2.0,
        3.0
    ),
    dish!(
        "garden_salad",
        "Летний салат",
        "Огурец, помидор и перец — прямо с грядки.",
        ["cucumber", "tomato", "pepper"],
        32.0,
        30.0,
        6.0,
        2.0
    ),
    dish!(
        "veg_casserole",
        "Овощная запеканка",
        "Картофель с тыквой печётся, пока отряд отдыхает.",
        ["potato", "pumpkin"],
        42.0,
        22.0,
        8.0,
        2.0
    ),
    dish!(
        "root_stew",
        "Корневой суп",
        "Морковь, картофель и рис — всё в один котёл.",
        ["carrot", "potato", "rice"],
        50.0,
        18.0,
        10.0,
        2.0
    ),
    dish!(
        "beet_soup",
        "Свекольник",
        "Свёкла и капуста дают густой бордовый цвет.",
        ["beet", "cabbage", "potato"],
        44.0,
        22.0,
        10.0,
        2.0
    ),
    dish!(
        "pumpkin_soup",
        "Тыквенный крем-суп",
        "Тёплый, сладковатый, уютный.",
        ["pumpkin", "honey"],
        44.0,
        32.0,
        6.0,
        3.0
    ),
    // ------------------------------------------------------------- крупы ---
    dish!(
        "porridge",
        "Каша с мёдом",
        "Овсянка и мёд. Согревает и возвращает силы.",
        ["oats", "honey"],
        45.0,
        30.0,
        5.0,
        3.0
    ),
    dish!(
        "honey_bread",
        "Медовый хлеб",
        "Тяжёлый, тёплый, пахнет детством.",
        ["wheat", "wheat", "honey"],
        66.0,
        44.0,
        10.0,
        4.0
    ),
    dish!(
        "jam_toast",
        "Тост с вареньем",
        "Быстро, сладко и всегда в радость.",
        ["wheat", "jam"],
        38.0,
        42.0,
        3.0,
        3.0
    ),
    dish!(
        "energy_bar",
        "Походный батончик",
        "Овёс и карамель, спрессованные в дорогу.",
        ["oats", "caramel"],
        34.0,
        38.0,
        8.0,
        2.0
    ),
    dish!(
        "garden_porridge",
        "Садовая каша",
        "Пшено, морковь и яблоко для аромата.",
        ["millet", "carrot", "apple"],
        56.0,
        34.0,
        12.0,
        4.0
    ),
    dish!(
        "roast_corn",
        "Кукуруза в углях",
        "Два початка, запечённых до золотистой корочки.",
        ["corn", "corn"],
        38.0,
        34.0,
        4.0,
        3.0
    ),
    // --------------------------------------------------------- сладкое ---
    dish!(
        "fruit_pie",
        "Фруктовый пирог",
        "Яблоко в пшеничной корке. Корка хрустит.",
        ["apple", "wheat"],
        48.0,
        46.0,
        4.0,
        4.0
    ),
    dish!(
        "plum_pie",
        "Пирог со сливой",
        "Слива даёт кислинку, рожь — плотную корку.",
        ["plum", "rye"],
        46.0,
        42.0,
        4.0,
        4.0
    ),
    dish!(
        "fruit_smoothie",
        "Фруктовый смузи",
        "Банан, персик и мёд. Бодрит лучше сна.",
        ["banana", "peach", "honey"],
        36.0,
        54.0,
        6.0,
        4.0
    ),
    dish!(
        "watermelon_fresh",
        "Арбузный фреш",
        "Арбуз с киви — прохлада в жаркий день.",
        ["watermelon", "kiwi"],
        26.0,
        48.0,
        6.0,
        4.0
    ),
    dish!(
        "melon_dessert",
        "Дынный десерт",
        "Дыня под сиропом, подаётся холодной.",
        ["melon", "syrup"],
        28.0,
        44.0,
        3.0,
        4.0
    ),
    dish!(
        "candy_apple",
        "Яблоко в карамели",
        "Праздник на палочке.",
        ["apple", "caramel"],
        26.0,
        48.0,
        2.0,
        4.0
    ),
    dish!(
        "cream_dessert",
        "Сливочный десерт",
        "Пирожное под сиропом. Нежный и опасный для диеты.",
        ["cake", "syrup"],
        30.0,
        56.0,
        3.0,
        4.0
    ),
    dish!(
        "sweet_dream",
        "Сладкий сон",
        "Персик, рис и мёд перед отдыхом.",
        ["peach", "rice", "honey"],
        52.0,
        58.0,
        10.0,
        5.0
    ),
    // --------------------------------------------------- пополнение 0.8.0 ---
    dish!(
        "quince_pie",
        "Пирог с айвой",
        "Айва и мёд под тонким тестом.",
        ["quince", "wheat", "honey"],
        44.0,
        40.0,
        5.0,
        3.0
    ),
    dish!(
        "brown_cheese_toast",
        "Тост с бурым сыром",
        "Сыр карамелизуется на огне до корочки.",
        ["gjetost", "wheat", "honey"],
        50.0,
        36.0,
        8.0,
        3.0
    ),
    dish!(
        "aronia_jam",
        "Ароновое варенье",
        "Тёмное, терпкое, с лёгкой горчинкой.",
        ["aronia", "honey"],
        22.0,
        38.0,
        4.0,
        3.0
    ),
    dish!(
        "sorrel_soup",
        "Щи из щавеля",
        "Кислые щи с яйцом и кореньями.",
        ["sorrel", "cabbage", "potato", "onion"],
        56.0,
        22.0,
        10.0,
        2.0
    ),
    dish!(
        "cattail_porridge",
        "Каша с рогозом",
        "Скромно, но сытно: рогоз и молоко.",
        ["cattail", "oats", "honey"],
        54.0,
        16.0,
        9.0,
        2.0
    ),
    dish!(
        "hunter_stew",
        "Охотничья похлёбка",
        "Что было в сумке, то и в котле.",
        ["rabbit", "sorrel", "onion", "pepper"],
        64.0,
        30.0,
        12.0,
        3.0
    ),
    dish!(
        "cheese_plate",
        "Сырная тарелка",
        "Три сыра, хлеб и горсть ягод.",
        ["gjetost", "wheat", "aronia", "apple"],
        48.0,
        44.0,
        7.0,
        4.0
    ),
    dish!(
        "berry_compote",
        "Ягодный компот",
        "Арония с яблоком — питьё на весь день.",
        ["aronia", "apple", "honey"],
        24.0,
        42.0,
        6.0,
        3.0
    ),
    dish!(
        "quince_meat",
        "Мясо с айвой",
        "Тушёное мясо, айва и тмин.",
        ["mutton", "quince", "onion"],
        60.0,
        34.0,
        9.0,
        3.0
    ),
    dish!(
        "herb_tea_cake",
        "Травяной пирог",
        "Щавель и морковь в тесте — вкус странный, но бодрит.",
        ["sorrel", "wheat", "honey", "carrot"],
        38.0,
        46.0,
        8.0,
        5.0
    ),
];

/// Индексы продуктов в `FOODS`, которых требует блюдо.
pub fn dish_needs(def: &DishDef) -> Vec<usize> {
    def.needs
        .iter()
        .filter_map(|id| food_index(id))
        .collect()
}

/// Сколько каждого продукта нужно: `(индекс продукта, количество)`.
pub fn dish_requirements(def: &DishDef) -> Vec<(usize, u32)> {
    let mut out: Vec<(usize, u32)> = Vec::new();
    for idx in dish_needs(def) {
        match out.iter_mut().find(|(i, _)| *i == idx) {
            Some(entry) => entry.1 += 1,
            None => out.push((idx, 1)),
        }
    }
    out
}

/// Насколько блюдо готово к варке.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DishReady {
    /// Все продукты есть — можно готовить.
    Ready,
    /// Часть продуктов есть, часть не хватает.
    Partial,
    /// Ни одного нужного продукта нет.
    Missing,
}

impl DishReady {
    pub fn color(self) -> &'static str {
        match self {
            DishReady::Ready => "\x1b[38;5;114m",
            DishReady::Partial => "\x1b[38;5;221m",
            DishReady::Missing => "\x1b[38;5;203m",
        }
    }

    pub fn mark(self) -> &'static str {
        match self {
            DishReady::Ready => "●",
            DishReady::Partial => "◐",
            DishReady::Missing => "○",
        }
    }
}

pub fn dish(id: &str) -> Option<&'static DishDef> {
    DISHES.iter().find(|d| d.id == id)
}

pub fn dish_index(id: &str) -> Option<usize> {
    DISHES.iter().position(|d| d.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn five_categories_ten_items_each() {
        // 0.8.0 добавила пять продуктов сверх базовых десяти в категории
        assert_eq!(FOODS.len(), 55);
        for cat in FoodCategory::ALL {
            assert!(
                by_category(cat).len() >= 10,
                "у категории {} меньше десяти продуктов",
                cat.name()
            );
        }
        let mut ids = HashSet::new();
        for f in FOODS {
            assert!(ids.insert(f.id), "дубль продукта {}", f.id);
            assert!(f.satiety > 0.0 && f.joy > 0.0);
            assert!(f.aversion >= 0.0 && f.aversion <= 1.0);
        }
    }

    #[test]
    fn dishes_count_and_recipes() {
        assert_eq!(DISHES.len(), 44, "блюд должно быть сорок четыре");
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for d in DISHES {
            assert!(ids.insert(d.id), "дубль блюда {}", d.id);
            assert!(names.insert(d.name), "дубль названия {}", d.name);
            assert!(!d.needs.is_empty(), "у блюда {} нет рецепта", d.id);
            assert!(d.needs.len() <= 4);
            assert!(d.satiety > 0.0);
            assert!(dish_index(d.id).is_some());
        }
    }

    #[test]
    fn every_dish_needs_known_products() {
        for d in DISHES {
            for id in d.needs {
                assert!(
                    food(id).is_some(),
                    "блюдо {} требует неизвестный продукт {}",
                    d.id,
                    id
                );
            }
            let req = dish_requirements(d);
            assert_eq!(
                req.iter().map(|(_, n)| *n).sum::<u32>(),
                d.needs.len() as u32,
                "рецепт {} потерял ингредиенты",
                d.id
            );
        }
    }

    #[test]
    fn dishes_have_distinct_recipes() {
        let mut seen = HashSet::new();
        for d in DISHES {
            let mut key: Vec<&str> = d.needs.to_vec();
            key.sort_unstable();
            assert!(seen.insert(key.join("+")), "дубль рецепта у блюда {}", d.id);
        }
    }

    #[test]
    fn categories_parse_and_unique() {
        for c in FoodCategory::ALL {
            assert_eq!(FoodCategory::parse(c.key()), Some(c));
        }
        let mut names = HashSet::new();
        for c in FoodCategory::ALL {
            assert!(names.insert(c.name()));
        }
    }

    #[test]
    fn dishes_are_defined() {
        assert_eq!(DISHES.len(), 44);
        for d in DISHES {
            assert!(!d.needs.is_empty());
            assert!(d.satiety > 0.0 && d.joy > 0.0);
        }
    }

    #[test]
    fn food_names_are_unique() {
        let mut names = HashSet::new();
        for f in FOODS {
            assert!(names.insert(f.name), "дубль имени {}", f.name);
        }
    }
}

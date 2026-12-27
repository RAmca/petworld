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
];

pub fn food(id: &str) -> Option<&'static FoodDef> {
    FOODS.iter().find(|f| f.id == id)
}

pub fn food_index(id: &str) -> Option<usize> {
    FOODS.iter().position(|f| f.id == id)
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
    /// Категории, которые нужны для готовки.
    pub requires: &'static [FoodCategory],
    pub satiety: f32,
    pub joy: f32,
    pub health: f32,
    pub bond: f32,
}

macro_rules! dish {
    ($id:literal, $name:literal, $desc:literal, [$($cat:ident),+], $sat:literal, $joy:literal, $hp:literal, $bond:literal) => {
        DishDef {
            id: $id,
            name: $name,
            desc: $desc,
            requires: &[$(FoodCategory::$cat),+],
            satiety: $sat,
            joy: $joy,
            health: $hp,
            bond: $bond,
        }
    };
}

pub static DISHES: &[DishDef] = &[
    DishDef {
        id: "stew",
        name: "Сытное рагу",
        desc: "Мясо и овощи, томлёные до мягкости.",
        requires: &[FoodCategory::Meat, FoodCategory::Vegetables],
        satiety: 62.0,
        joy: 18.0,
        health: 6.0,
        bond: 2.0,
    },
    DishDef {
        id: "salad",
        name: "Фруктовый салат",
        desc: "Два фрукта, нарезанные ровно и красиво.",
        requires: &[FoodCategory::Fruits, FoodCategory::Fruits],
        satiety: 30.0,
        joy: 40.0,
        health: 2.0,
        bond: 3.0,
    },
    DishDef {
        id: "porridge",
        name: "Каша с мёдом",
        desc: "Согревает и возвращает силы.",
        requires: &[FoodCategory::Grains, FoodCategory::Sweets],
        satiety: 45.0,
        joy: 30.0,
        health: 5.0,
        bond: 3.0,
    },
    DishDef {
        id: "feast",
        name: "Пир на весь отряд",
        desc: "Мясо, крупа и овощи — праздник для всех.",
        requires: &[
            FoodCategory::Meat,
            FoodCategory::Grains,
            FoodCategory::Vegetables,
        ],
        satiety: 72.0,
        joy: 52.0,
        health: 14.0,
        bond: 5.0,
    },
    // --------------------------------------------------------- ещё двадцать
    dish!(
        "broth",
        "Костный бульон",
        "Долго варится, но поднимает на ноги даже больного.",
        [Meat, Meat],
        58.0,
        12.0,
        14.0,
        2.0
    ),
    dish!(
        "kebab",
        "Походный шашлык",
        "Мясо на углях. Пахнет так, что сбегается весь лагерь.",
        [Meat, Vegetables],
        54.0,
        34.0,
        4.0,
        3.0
    ),
    dish!(
        "hunt_cut",
        "Охотничий нарез",
        "Сытно, просто, по-походному. Охотники делят поровну.",
        [Meat, Meat, Meat],
        76.0,
        20.0,
        8.0,
        2.0
    ),
    dish!(
        "veg_casserole",
        "Овощная запеканка",
        "Печётся в углях, пока отряд отдыхает.",
        [Vegetables, Vegetables],
        42.0,
        22.0,
        8.0,
        2.0
    ),
    dish!(
        "root_stew",
        "Корневой суп",
        "Всё, что нашлось на грядке, — в один котёл.",
        [Vegetables, Grains],
        50.0,
        18.0,
        10.0,
        2.0
    ),
    dish!(
        "pumpkin_soup",
        "Тыквенный крем-суп",
        "Тёплый, сладковатый, уютный.",
        [Vegetables, Sweets],
        44.0,
        32.0,
        6.0,
        3.0
    ),
    dish!(
        "fruit_pie",
        "Фруктовый пирог",
        "Корка хрустит, начинка тает.",
        [Fruits, Grains],
        48.0,
        46.0,
        4.0,
        4.0
    ),
    dish!(
        "jam_toast",
        "Тост с вареньем",
        "Быстро, сладко и всегда в радость.",
        [Grains, Sweets],
        38.0,
        42.0,
        3.0,
        3.0
    ),
    dish!(
        "fruit_smoothie",
        "Фруктовый смузи",
        "Взбитые фрукты. Бодрит лучше сна.",
        [Fruits, Fruits, Sweets],
        36.0,
        54.0,
        6.0,
        4.0
    ),
    dish!(
        "energy_bar",
        "Походный батончик",
        "Крупа и сладость, спрессованные в дорогу.",
        [Grains, Sweets],
        34.0,
        38.0,
        8.0,
        2.0
    ),
    dish!(
        "honey_bread",
        "Медовый хлеб",
        "Тяжёлый, тёплый, пахнет детством.",
        [Grains, Grains, Sweets],
        66.0,
        44.0,
        10.0,
        4.0
    ),
    dish!(
        "candy_apple",
        "Яблоко в карамели",
        "Праздник на палочке.",
        [Fruits, Sweets],
        26.0,
        48.0,
        2.0,
        4.0
    ),
    dish!(
        "cream_dessert",
        "Сливочный десерт",
        "Нежный, сладкий, опасный для диеты.",
        [Sweets, Sweets],
        30.0,
        56.0,
        3.0,
        4.0
    ),
    dish!(
        "meat_grain",
        "Мясо с крупой",
        "Классика, которая никогда не надоест.",
        [Meat, Grains],
        64.0,
        26.0,
        10.0,
        3.0
    ),
    dish!(
        "garden_porridge",
        "Садовая каша",
        "Крупа, овощи и фрукт для аромата.",
        [Grains, Vegetables, Fruits],
        56.0,
        34.0,
        12.0,
        4.0
    ),
    dish!(
        "royal_table",
        "Королевский стол",
        "Мясо, фрукт и сладость — пир, достойный прайма.",
        [Meat, Fruits, Sweets],
        70.0,
        62.0,
        14.0,
        6.0
    ),
    dish!(
        "forest_feast",
        "Лесное угощение",
        "Всё из леса: мясо, овощи и травяная крупа.",
        [Meat, Vegetables, Vegetables],
        68.0,
        36.0,
        12.0,
        4.0
    ),
    dish!(
        "full_pot",
        "Полный котёл",
        "Когда всего понемногу — получается идеально.",
        [Meat, Vegetables, Grains, Fruits],
        80.0,
        50.0,
        16.0,
        5.0
    ),
    dish!(
        "sweet_dream",
        "Сладкий сон",
        "Фрукты, крупа и сладость перед отдыхом.",
        [Fruits, Grains, Sweets],
        52.0,
        58.0,
        10.0,
        5.0
    ),
    dish!(
        "hearty_pie",
        "Сытный мясной пирог",
        "Корочка из крупы, внутри мясо и овощи.",
        [Grains, Meat, Meat],
        74.0,
        32.0,
        14.0,
        4.0
    ),
];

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
        assert_eq!(FOODS.len(), 50);
        for cat in FoodCategory::ALL {
            assert_eq!(
                by_category(cat).len(),
                10,
                "у категории {} не 10 блюд",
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
        assert_eq!(DISHES.len(), 24, "блюд должно быть двадцать четыре");
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for d in DISHES {
            assert!(ids.insert(d.id), "дубль блюда {}", d.id);
            assert!(names.insert(d.name), "дубль названия {}", d.name);
            assert!(!d.requires.is_empty(), "у блюда {} нет рецепта", d.id);
            assert!(d.requires.len() <= 4);
            assert!(d.satiety > 0.0);
            assert!(dish_index(d.id).is_some());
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
        assert_eq!(DISHES.len(), 24);
        for d in DISHES {
            assert!(!d.requires.is_empty());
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

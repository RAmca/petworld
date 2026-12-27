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
}

macro_rules! food {
    ($id:literal, $name:literal, $cat:ident, $sat:literal, $joy:literal) => {
        FoodDef {
            id: $id,
            name: $name,
            category: FoodCategory::$cat,
            satiety: $sat,
            joy: $joy,
        }
    };
}

pub static FOODS: &[FoodDef] = &[
    // мясо — много сытости, мало радости
    food!("chicken", "Курица", Meat, 26.0, 6.0),
    food!("beef", "Говядина", Meat, 32.0, 7.0),
    food!("pork", "Свинина", Meat, 34.0, 7.0),
    food!("mutton", "Баранина", Meat, 31.0, 6.0),
    food!("fish", "Рыба", Meat, 22.0, 9.0),
    food!("turkey", "Индейка", Meat, 28.0, 8.0),
    food!("duck", "Утка", Meat, 30.0, 8.0),
    food!("rabbit", "Кролик", Meat, 27.0, 7.0),
    food!("venison", "Оленина", Meat, 33.0, 6.0),
    food!("sausage", "Колбаса", Meat, 24.0, 13.0),
    // овощи — сытость и здоровье
    food!("carrot", "Морковь", Vegetables, 16.0, 8.0),
    food!("potato", "Картофель", Vegetables, 24.0, 7.0),
    food!("beet", "Свёкла", Vegetables, 18.0, 7.0),
    food!("cabbage", "Капуста", Vegetables, 17.0, 6.0),
    food!("cucumber", "Огурец", Vegetables, 13.0, 9.0),
    food!("tomato", "Помидор", Vegetables, 15.0, 10.0),
    food!("pumpkin", "Тыква", Vegetables, 22.0, 8.0),
    food!("onion", "Лук", Vegetables, 14.0, 4.0),
    food!("pepper", "Перец", Vegetables, 15.0, 9.0),
    food!("broccoli", "Брокколи", Vegetables, 16.0, 7.0),
    // фрукты — радость
    food!("apple", "Яблоко", Fruits, 14.0, 16.0),
    food!("banana", "Банан", Fruits, 16.0, 17.0),
    food!("pear", "Груша", Fruits, 14.0, 15.0),
    food!("orange", "Апельсин", Fruits, 13.0, 18.0),
    food!("grapes", "Виноград", Fruits, 12.0, 19.0),
    food!("peach", "Персик", Fruits, 13.0, 18.0),
    food!("plum", "Слива", Fruits, 12.0, 15.0),
    food!("watermelon", "Арбуз", Fruits, 18.0, 20.0),
    food!("melon", "Дыня", Fruits, 17.0, 19.0),
    food!("kiwi", "Киви", Fruits, 12.0, 16.0),
    // крупы — бодрость и сытость
    food!("rice", "Рис", Grains, 25.0, 8.0),
    food!("millet", "Пшено", Grains, 23.0, 7.0),
    food!("oats", "Овёс", Grains, 24.0, 7.0),
    food!("wheat", "Пшеница", Grains, 22.0, 6.0),
    food!("buckwheat", "Гречка", Grains, 25.0, 8.0),
    food!("corn", "Кукуруза", Grains, 21.0, 11.0),
    food!("barley", "Ячмень", Grains, 22.0, 6.0),
    food!("rye", "Рожь", Grains, 23.0, 6.0),
    food!("quinoa", "Киноа", Grains, 20.0, 9.0),
    food!("bulgur", "Булгур", Grains, 24.0, 8.0),
    // сладости — максимум радости, мало сытости
    food!("honey", "Мёд", Sweets, 15.0, 24.0),
    food!("chocolate", "Шоколад", Sweets, 13.0, 26.0),
    food!("cookie", "Печенье", Sweets, 14.0, 22.0),
    food!("candy", "Конфета", Sweets, 10.0, 25.0),
    food!("cake", "Пирожное", Sweets, 16.0, 28.0),
    food!("jam", "Варенье", Sweets, 12.0, 23.0),
    food!("marshmallow", "Зефир", Sweets, 11.0, 24.0),
    food!("marmalade", "Мармелад", Sweets, 11.0, 23.0),
    food!("caramel", "Карамель", Sweets, 10.0, 22.0),
    food!("syrup", "Сироп", Sweets, 9.0, 21.0),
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
];

pub fn dish(id: &str) -> Option<&'static DishDef> {
    DISHES.iter().find(|d| d.id == id)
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
        assert_eq!(DISHES.len(), 4);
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

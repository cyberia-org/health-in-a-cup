//! Pure-Rust menu + order estimator. Menu items/prices are SAMPLE content (the listing has no menu).

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub price_inr: u32,
    pub veg: bool,
}

pub const MENU: &[Item] = &[
    Item {
        id: 1,
        name: "Orange Juice",
        category: "Juices",
        price_inr: 60,
        veg: true,
    },
    Item {
        id: 2,
        name: "Watermelon Juice",
        category: "Juices",
        price_inr: 50,
        veg: true,
    },
    Item {
        id: 3,
        name: "Mixed Fruit Juice",
        category: "Juices",
        price_inr: 80,
        veg: true,
    },
    Item {
        id: 4,
        name: "Sugarcane Juice",
        category: "Juices",
        price_inr: 40,
        veg: true,
    },
    Item {
        id: 5,
        name: "Mango Shake",
        category: "Shakes",
        price_inr: 90,
        veg: true,
    },
    Item {
        id: 6,
        name: "Banana Shake",
        category: "Shakes",
        price_inr: 70,
        veg: true,
    },
    Item {
        id: 7,
        name: "Cold Coffee",
        category: "Shakes",
        price_inr: 80,
        veg: true,
    },
    Item {
        id: 8,
        name: "Berry Smoothie",
        category: "Smoothies",
        price_inr: 110,
        veg: true,
    },
    Item {
        id: 9,
        name: "Fruit Salad",
        category: "Salads",
        price_inr: 90,
        veg: true,
    },
    Item {
        id: 10,
        name: "Sprouts Chaat",
        category: "Salads",
        price_inr: 70,
        veg: true,
    },
];

/// Items in a category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static Item> {
    MENU.iter()
        .filter(|i| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || i.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// Sum of item prices for a comma-separated id list ("1,1,4"). Unknown ids are ignored.
pub fn order_total(ids_csv: &str) -> u32 {
    ids_csv
        .split(',')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .filter_map(|id| MENU.iter().find(|i| i.id == id))
        .map(|i| i.price_inr)
        .sum()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON (no dependencies) for a category.
pub fn menu_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|i| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"price\":{},\"veg\":{}}}",
                i.id,
                esc(i.name),
                esc(i.category),
                i.price_inr,
                i.veg
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

pub const NAME: &str = "Health In A Cup";
pub const CATEGORY: &str = "Juice shop";
pub const PHONE: &str = "093339 51145";
pub const HOURS: &str = "8 AM - 11 PM";
pub const PLUS_CODE: &str = "H89P+V8G";
pub const RATING: &str = "5.0";
pub const ADDRESS: &str = "H89P+V8G, Mohunbagan Ave, B-Zone, Durgapur, West Bengal 713206";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_menu() {
        assert_eq!(by_category("All").len(), MENU.len());
        assert_eq!(by_category("").len(), MENU.len());
    }
    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("shakes").len(), 3);
        assert!(by_category("nope").is_empty());
    }
    #[test]
    fn total_sums_and_ignores_bad_ids() {
        assert_eq!(order_total("1,10,10"), 60 + 140);
        assert_eq!(order_total("99,x,,4"), 40);
        assert_eq!(order_total(""), 0);
    }
    #[test]
    fn ids_are_unique() {
        for i in MENU {
            assert_eq!(MENU.iter().filter(|j| j.id == i.id).count(), 1);
        }
    }
    #[test]
    fn json_shape() {
        let j = menu_json("Smoothies");
        assert_eq!(
            j,
            "[{\"id\":8,\"name\":\"Berry Smoothie\",\"category\":\"Smoothies\",\"price\":110,\"veg\":true}]"
        );
        assert_eq!(menu_json("zzz"), "[]");
    }
    #[test]
    fn listing_details_from_maps() {
        assert_eq!(PHONE, "093339 51145");
        assert_eq!(NAME, "Health In A Cup");
        assert!(ADDRESS.contains("Durgapur") && ADDRESS.contains("713206"));
    }
}

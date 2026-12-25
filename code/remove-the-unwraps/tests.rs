use exercise::{Item, Shop};

fn item(name: &str, price: u32, discount: Option<u32>, note: Option<&str>) -> Item {
    Item { name: name.to_string(), price, discount, note: note.map(|note| note.to_string()) }
}

#[test]
fn final_price_with_a_discount() {
    for (price, discount) in [(400, 50), (400, 1), (400, 0), (400, 400), (1, 1), (0, 0), (100_000, 256)] {
        let result: u32 = item("Lamp", price, Some(discount), None).final_price();
        assert_eq!(result, price - discount, "final_price for a price of {price} and a discount of {discount}");
    }
}

#[test]
fn final_price_without_a_discount() {
    for price in [0, 1, 400, 100_000] {
        assert_eq!(item("Lamp", price, None, None).final_price(), price, "final_price for a price of {price} without a discount");
    }
}

fn shop() -> Shop {
    Shop {
        items: vec![
            item("Lamp", 400, Some(50), None),
            item("Rope", 90, None, Some("last one")),
            item("Flag", 120, Some(20), Some("new")),
            item("Hook", 7, None, None),
            item("Map", 50, Some(50), None),
            item("Zoë's map", 30, Some(0), Some("")),
        ],
    }
}

#[test]
fn label_with_a_note() {
    let label: String = shop().label("Rope");
    assert_eq!(label, "Rope: 90 (last one)", "the label for an item with a note, without a discount");
    assert_eq!(shop().label("Flag"), "Flag: 100 (new)", "the label for an item with a note and a discount of 20");
    assert_eq!(shop().label("Zoë's map"), "Zoë's map: 30 ()", "the label for an item with an empty note");
}

#[test]
fn label_without_a_note() {
    assert_eq!(shop().label("Lamp"), "Lamp: 350", "the label for an item without a note, with a discount of 50");
    assert_eq!(shop().label("Hook"), "Hook: 7", "the label for an item without a note or a discount");
    assert_eq!(shop().label("Map"), "Map: 0", "the label for an item with a price of 50 and a discount of 50");
}

#[test]
fn label_for_a_missing_item() {
    for name in ["Sail", "", "lamp", "Lam", "Zoë"] {
        assert_eq!(shop().label(name), format!("{name}: not in stock"), "the label for {name:?}, which isn't in the shop");
        assert_eq!(Shop { items: vec![] }.label(name), format!("{name}: not in stock"), "the label for {name:?} in an empty shop");
    }
}

#[test]
fn label_only_reads_the_shop() {
    let shop = shop();
    for _ in 0..2 {
        for (name, expected) in [("Rope", "Rope: 90 (last one)"), ("Lamp", "Lamp: 350"), ("Sail", "Sail: not in stock")] {
            assert_eq!(shop.label(name), expected, "the label for {name:?}, asked for twice");
        }
    }
    assert_eq!(shop.items.len(), 6, "the number of items afterwards");
}

#[test]
fn find_still_works() {
    let shop = shop();
    for (i, name) in ["Lamp", "Rope", "Flag", "Hook", "Map", "Zoë's map"].into_iter().enumerate() {
        let found: Option<&Item> = shop.find(name);
        assert_eq!(found.map(|item| (item.name.as_str(), item.price)), Some((name, shop.items[i].price)), "the name and the price of find({name:?})");
    }
    assert!(shop.find("Sail").is_none(), "find(\"Sail\") should return None.");
}

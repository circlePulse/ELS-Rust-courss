use exercise::Basket;

#[test]
fn new_basket_is_empty() {
    let basket = Basket::new();
    assert_eq!(basket.total(), 0, "the total of a new basket");
    for name in ["tea", "", " "] {
        assert!(!basket.contains(name), "A new basket should not contain {name:?}.");
    }
}

#[test]
fn total_adds_up_the_prices() {
    let mut basket = Basket::new();
    let () = basket.add("tea", 350);
    assert_eq!(basket.total(), 350, "the total after add(\"tea\", 350)");
    basket.add("bread", 420);
    let total: u32 = basket.total();
    assert_eq!(total, 770, "the total of 350 and 420");
    assert_eq!(basket.total(), 770, "the total when you ask for it again");
    basket.add("bag", 0);
    assert_eq!(basket.total(), 770, "the total after something that costs 0");
    basket.add("salt", 1);
    assert_eq!(basket.total(), 771, "the total after add(\"salt\", 1)");
}

#[test]
fn total_counts_the_same_item_twice() {
    let mut basket = Basket::new();
    basket.add("tea", 350);
    basket.add("tea", 350);
    basket.add("tea", 300);
    assert_eq!(basket.total(), 1000, "the total after tea for 350, 350 and 300");
    basket.add("bread", 1);
    basket.add("tea", 350);
    assert_eq!(basket.total(), 1351, "the total after bread for 1 and another tea for 350");
}

#[test]
fn total_works_for_many_items() {
    for size in [1u32, 2, 3, 100, 255, 256, 257, 1000] {
        let mut basket = Basket::new();
        for n in 0..size {
            basket.add("thing", 100_000 - n);
        }
        let expected: u32 = (0..size).map(|n| 100_000 - n).sum();
        assert_eq!(basket.total(), expected, "the total of {size} items");
    }
}

#[test]
fn contains_finds_every_item() {
    let names = ["tea", "", " ", "crème brûlée", "{name}", " edges ", "C:\\new", "7,5", "bag", "Tea", "green tea", "two\nlines", "two"];
    let mut basket = Basket::new();
    for i in 0..names.len() {
        assert!(!basket.contains(names[i]), "The basket should not contain {:?} yet.", names[i]);
        basket.add(names[i], i as u32);
        for k in 0..=i {
            assert!(basket.contains(names[k]), "The basket should contain {:?} after {} items.", names[k], i + 1);
        }
    }
}

#[test]
fn contains_compares_the_whole_name() {
    let mut basket = Basket::new();
    basket.add("green tea", 350);
    basket.add("bag", 0);
    for name in ["tea", "green", "Green tea", "green tea ", "", "bags", "ba", "e"] {
        assert!(!basket.contains(name), "A basket with green tea and a bag should not contain {name:?}.");
    }
    let result: bool = basket.contains("bag");
    assert!(result, "The basket should contain a bag, although it costs 0.");
}

#[test]
fn contains_only_reads() {
    let mut basket = Basket::new();
    basket.add("tea", 350);
    basket.add("bread", 420);
    let shared = &basket;
    for _ in 0..2 {
        assert!(shared.contains("tea"), "The basket should contain tea, also when you ask again.");
        assert!(!shared.contains("salt"), "The basket should not contain salt, also when you ask again.");
        assert_eq!(shared.total(), 770, "the total after contains");
    }
}

#[test]
fn each_basket_has_its_own_items() {
    let mut one = Basket::new();
    let mut two = Basket::new();
    one.add("tea", 350);
    two.add("bread", 420);
    assert_eq!((one.total(), two.total()), (350, 420), "the totals of two baskets");
    assert_eq!((one.contains("tea"), one.contains("bread")), (true, false), "contains(\"tea\") and contains(\"bread\") for the first of two baskets");
    assert_eq!((two.contains("tea"), two.contains("bread")), (false, true), "contains(\"tea\") and contains(\"bread\") for the second of two baskets");
}

use exercise::Basket;

#[test]
fn new_basket_is_empty() {
    let basket = Basket::new();
    assert_eq!(basket.total(), 0, "the total of a new basket");
    assert_eq!(basket.receipt(), "total: 0", "the receipt of a new basket");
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
fn receipt_has_a_line_for_each_item() {
    let mut basket = Basket::new();
    basket.add("tea", 350);
    basket.add("bread", 420);
    let receipt: String = basket.receipt();
    assert_eq!(receipt, "tea: 350\nbread: 420\ntotal: 770", "the receipt for tea and bread");
    assert_eq!(basket.receipt(), receipt, "the receipt when you ask for it again");
    basket.add("apple", 5);
    assert_eq!(basket.receipt(), "tea: 350\nbread: 420\napple: 5\ntotal: 775", "the receipt after another item");
}

#[test]
fn receipt_lists_the_same_item_twice() {
    let mut basket = Basket::new();
    basket.add("tea", 350);
    basket.add("tea", 350);
    basket.add("tea", 300);
    assert_eq!(basket.receipt(), "tea: 350\ntea: 350\ntea: 300\ntotal: 1000", "the receipt for tea three times");
}

#[test]
fn receipt_keeps_every_name() {
    let mut basket = Basket::new();
    let mut expected = String::new();
    for name in ["", " ", "crème brûlée", "{name}", "total", " edges ", "C:\\new", "7,5"] {
        basket.add(name, 2);
        expected.push_str(&format!("{name}: 2\n"));
    }
    assert_eq!(basket.receipt(), format!("{expected}total: 16"), "the receipt for unusual names");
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
        assert_eq!(basket.receipt().lines().count(), size as usize + 1, "the lines of the receipt for {size} items");
    }
}

#[test]
fn each_basket_has_its_own_items() {
    let mut one = Basket::new();
    let mut two = Basket::new();
    one.add("tea", 350);
    two.add("bread", 420);
    assert_eq!(one.receipt(), "tea: 350\ntotal: 350", "the receipt of the first of two baskets");
    assert_eq!(two.receipt(), "bread: 420\ntotal: 420", "the receipt of the second of two baskets");
}

#![allow(unused_mut)]
use exercise::Visitors;

const NAMES: [&str; 12] = ["Cy", "Ada", "bo", "Bo", "", "Zoë", "Ada ", " ", "名前", "{name}", "Bo, Cy", "Bo\nCy"];

fn sorted(names: &[&str]) -> Vec<String> {
    let mut list: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    list.sort();
    list
}

#[test]
fn new_starts_without_visitors() {
    let mut visitors = Visitors::new();
    let count: usize = visitors.count();
    assert_eq!(count, 0, "count of a new Visitors");
    assert!(visitors.in_order().is_empty(), "in_order of a new Visitors should be empty");
}

#[test]
fn arrive_returns_true_for_a_new_name() {
    let mut visitors = Visitors::new();
    for i in 0..NAMES.len() {
        let new: bool = visitors.arrive(NAMES[i]);
        assert!(new, "arrive of {:?} should return true, because it is new", NAMES[i]);
        assert_eq!(visitors.count(), i + 1, "count after {} different names arrived", i + 1);
    }
}

#[test]
fn arrive_returns_false_for_a_known_name() {
    let mut visitors = Visitors::new();
    for name in NAMES {
        visitors.arrive(name);
    }
    for _ in 0..2 {
        for name in NAMES {
            assert!(!visitors.arrive(name), "arrive of {name:?} should return false, because it is already there");
            assert_eq!(visitors.count(), NAMES.len(), "count after {name:?} arrived again");
        }
    }
    assert!(visitors.arrive("Dora"), "arrive of \"Dora\" should return true, because it is new");
    assert_eq!(visitors.count(), NAMES.len() + 1, "count after \"Dora\" arrived too");
}

#[test]
fn in_order_returns_sorted_names() {
    let mut visitors = Visitors::new();
    for i in 0..NAMES.len() {
        visitors.arrive(NAMES[i]);
        visitors.arrive(NAMES[0]);
        for _ in 0..2 {
            let list: Vec<String> = visitors.in_order();
            assert_eq!(list, sorted(&NAMES[..=i]), "in_order after {:?} arrived", &NAMES[..=i]);
        }
    }
    assert!(!visitors.arrive("Cy"), "arrive of \"Cy\" after in_order should return false, because it is already there");
    assert_eq!(visitors.count(), NAMES.len(), "count after in_order");
}

#[test]
fn visitors_can_be_many() {
    let mut visitors = Visitors::new();
    for n in 0..1000 {
        assert!(visitors.arrive(&format!("Guest {:03}", n * 7 % 1000)), "arrive of guest number {n} should return true, because the name is new");
    }
    assert!(!visitors.arrive("Guest 000") && !visitors.arrive("Guest 999"), "arrive of the first and the last of 1000 guests a second time should return false");
    assert_eq!(visitors.count(), 1000, "count after 1000 different names arrived");
    let expected: Vec<String> = (0..1000).map(|n| format!("Guest {n:03}")).collect();
    assert!(visitors.in_order() == expected, "in_order should return all 1000 names in alphabetical order.");
}

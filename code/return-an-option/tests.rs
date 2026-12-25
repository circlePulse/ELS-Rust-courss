use exercise::{change, index_of, report};

fn list(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn index_of_finds_every_name() {
    let boats = ["Alma", "Bo", "Cleo", "", " ", "Zoë", "alma", "Alma 2", "名前"];
    let names = list(&boats);
    for i in 0..boats.len() {
        let found: Option<usize> = index_of(&names, boats[i]);
        assert_eq!(found, Some(i), "index_of {:?} in {boats:?}", boats[i]);
    }
}

#[test]
fn index_of_a_missing_name() {
    let boats = ["Alma", "Bo", "Cleo"];
    let names = list(&boats);
    for name in ["Dora", "", "alma", "Alm", "Alma ", "Boo", "B"] {
        assert_eq!(index_of(&names, name), None, "index_of {name:?} in {boats:?}");
    }
    assert_eq!(index_of(&[], "Alma"), None, "index_of \"Alma\" in an empty list");
}

#[test]
fn index_of_returns_the_first_index() {
    let boats = ["Bo", "Alma", "Alma", "Bo", "Cleo", "Alma"];
    let names = list(&boats);
    for (name, first) in [("Alma", 1), ("Bo", 0), ("Cleo", 4)] {
        assert_eq!(index_of(&names, name), Some(first), "index_of {name:?} in {boats:?}");
    }
}

#[test]
fn index_of_works_in_long_lists() {
    for size in [100usize, 255, 256, 257, 500, 1000] {
        let names: Vec<String> = (0..size).map(|n| format!("Boat {n}")).collect();
        for i in [0, size / 2, size - 1] {
            assert_eq!(index_of(&names, &format!("Boat {i}")), Some(i), "index_of \"Boat {i}\" in a list of {size} names");
        }
        assert_eq!(index_of(&names, "Boat"), None, "index_of \"Boat\" in a list of {size} names");
    }
}

const CASES: [(&[i32], i32); 13] = [
    (&[4, 9, 6], 2), (&[4, 6], 2), (&[6, 4], -2), (&[5, 5], 0), (&[0, 0, 0], 0), (&[-3, 4], 7), (&[4, -3], -7),
    (&[-5, -2], 3), (&[1, 100, -100, 2], 1), (&[0, 7], 7), (&[7, 0], -7), (&[-1000, 0, 1000], 2000), (&[1000, -1000], -2000),
];

#[test]
fn change_is_the_last_level_minus_the_first() {
    for (levels, expected) in CASES {
        let result: Option<i32> = change(levels);
        assert_eq!(result, Some(expected), "change of {levels:?}");
    }
}

#[test]
fn change_needs_two_levels() {
    assert_eq!(change(&[]), None, "change of an empty list");
    for level in [-1000, -1, 0, 1, 7, 1000] {
        assert_eq!(change(&[level]), None, "change of [{level}]");
    }
}

#[test]
fn change_works_for_every_length() {
    for size in [2usize, 3, 100, 255, 256, 257, 1000] {
        let mut levels = vec![3; size];
        levels[size - 1] = 10;
        assert_eq!(change(&levels), Some(7), "change of {size} levels, from 3 to 10");
    }
}

#[test]
fn report_names_the_change() {
    for (levels, expected) in CASES {
        let text: String = report(levels);
        assert_eq!(text, format!("changed by {expected}"), "report of {levels:?}");
    }
}

#[test]
fn report_of_too_few_levels() {
    assert_eq!(report(&[]), "too few levels", "report of an empty list");
    for level in [-1, 0, 5] {
        assert_eq!(report(&[level]), "too few levels", "report of [{level}]");
    }
}

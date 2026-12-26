use exercise::{seating, LineError, Problem};
use std::collections::BTreeMap;

fn tables(entries: &[(u32, &[&str])]) -> BTreeMap<u32, Vec<String>> {
    entries.iter().map(|(table, guests)| (*table, guests.iter().map(|guest| guest.to_string()).collect())).collect()
}

fn no_comma(line: usize) -> LineError {
    LineError { line, problem: Problem::NoComma }
}

fn no_table(line: usize, text: &str) -> LineError {
    LineError { line, problem: Problem::NoTable(text.to_string()) }
}

fn same_guest(line: usize, first: usize) -> LineError {
    LineError { line, problem: Problem::SameGuest { first } }
}

#[test]
fn seating_groups_the_guests() {
    for (text, expected) in [
        ("Ada, 4\nBo, 2\nCleo, 4\n", tables(&[(2, &["Bo"]), (4, &["Ada", "Cleo"])])),
        ("Zoë, 1\nBo, 1\nAda, 1", tables(&[(1, &["Zoë", "Bo", "Ada"])])),
        ("Ada, 300", tables(&[(300, &["Ada"])])),
        ("ada, 1\nAda, 1\nAda B, 0\n", tables(&[(0, &["Ada B"]), (1, &["ada", "Ada"])])),
        (", 4\nAda, 4\n", tables(&[(4, &["", "Ada"])])),
        ("", tables(&[])),
    ] {
        let result: Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> = seating(text);
        assert_eq!(result, Ok(expected), "seating({text:?})");
    }
}

#[test]
fn seating_reports_every_wrong_line() {
    for (text, expected) in [
        ("Ada 4\n", vec![no_comma(1)]),
        ("Ada, x\nBo\nCleo, 4\nDora, y\n", vec![no_table(1, "x"), no_comma(2), no_table(4, "y")]),
        ("Ada, 4\n\nBo, 2\n\n", vec![no_comma(2), no_comma(4)]),
        ("Ada\nAda\nAda\n", vec![no_comma(1), no_comma(2), no_comma(3)]),
        ("Ada, 4\nBo, -1", vec![no_table(2, "-1")]),
        ("Ada, 1\nAda, 2\nBo\nCleo, x\nAda, 1\nDora\n", vec![same_guest(2, 1), no_comma(3), no_table(4, "x"), same_guest(5, 1), no_comma(6)]),
    ] {
        assert_eq!(seating(text), Err(expected), "seating({text:?})");
    }
}

#[test]
fn seating_reports_a_guest_who_is_there_twice() {
    for (text, expected) in [
        ("Ada, 4\nAda, 4\n", vec![same_guest(2, 1)]),
        ("Ada, 4\nBo, 2\nAda, 7\n", vec![same_guest(3, 1)]),
        (", 4\nAda, 4\n , 5\n", vec![same_guest(3, 1)]),
        ("Cleo, 1\nAda, 4\nBo, 2\nBo, 2\n Ada , 9\n", vec![same_guest(4, 3), same_guest(5, 2)]),
    ] {
        assert_eq!(seating(text), Err(expected), "seating({text:?})");
    }
}

#[test]
fn seating_always_names_the_first_line_of_the_guest() {
    let text = "Bo, 1\nAda, 4\nAda, 5\nAda, 6\nBo, 1\nAda, 4\n";
    assert_eq!(seating(text), Err(vec![same_guest(3, 2), same_guest(4, 2), same_guest(5, 1), same_guest(6, 2)]), "seating({text:?})");
}

#[test]
fn seating_ignores_wrong_lines_when_it_compares() {
    for (text, expected) in [
        ("Ada, x\nAda, 4\n", vec![no_table(1, "x")]),
        ("Ada, x\nAda, 4\nAda, 4\n", vec![no_table(1, "x"), same_guest(3, 2)]),
        ("Ada, 4\nAda, x\nAda\nAda, 4\n", vec![no_table(2, "x"), no_comma(3), same_guest(4, 1)]),
    ] {
        assert_eq!(seating(text), Err(expected), "seating({text:?})");
    }
}

#[test]
fn seating_works_with_long_lists() {
    let mut text = String::new();
    for i in 0..300 {
        text.push_str(&format!("guest {i}, {}\n", i % 20));
    }
    let result = seating(&text);
    let sizes: Vec<usize> = result.unwrap_or(BTreeMap::new()).values().map(|guests| guests.len()).collect();
    assert_eq!(sizes, [15; 20], "the number of guests at each of 20 tables, for 300 guests");
    text.push_str("guest 299, 5\nguest 0, 5\n");
    assert_eq!(seating(&text), Err(vec![same_guest(301, 300), same_guest(302, 1)]), "seating of 300 guests, where the last and the first one come again");
}

#![allow(unused_mut)]
use exercise::{captain, extension, set_price};
use std::collections::HashMap;
use std::num::ParseIntError;

fn price_list(entries: &[(&str, u32)]) -> HashMap<String, u32> {
    entries.iter().map(|(name, price)| (name.to_string(), *price)).collect()
}

fn crew_list(entries: &[(&str, &[&str])]) -> HashMap<String, Vec<String>> {
    entries.iter().map(|(boat, crew)| (boat.to_string(), crew.iter().map(|name| name.to_string()).collect())).collect()
}

#[test]
fn extension_is_the_part_after_the_first_dot() {
    for (file, expected) in [("tides.csv", "csv"), ("a.tar.gz", "tar.gz"), (".hidden", "hidden"), ("tides.", ""), (".", ""), ("..", "."), ("Zoë.txt", "txt"), ("map.é", "é"), ("a b.c d", "c d")] {
        let result: Option<String> = extension(file).map(|part| part.to_string());
        assert_eq!(result, Some(expected.to_string()), "extension({file:?})");
    }
}

#[test]
fn extension_without_a_dot() {
    for file in ["tides", "", "tides csv", "é"] {
        assert_eq!(extension(file).map(|part| part.to_string()), None, "extension({file:?})");
    }
}

#[test]
fn set_price_stores_the_price() {
    let mut prices = price_list(&[("rope", 90)]);
    for (name, text, price) in [("sail", "350", 350), ("rope", "80", 80), ("free", "0", 0), ("ship", "4294967295", u32::MAX), ("", "7", 7)] {
        let result: Result<(), ParseIntError> = set_price(&mut prices, name, text);
        assert_eq!(result, Ok(()), "set_price with {name:?} and {text:?}");
        assert_eq!(prices.get(name), Some(&price), "the price of {name:?} after set_price with {text:?}");
    }
    assert_eq!(prices, price_list(&[("rope", 80), ("sail", 350), ("free", 0), ("ship", u32::MAX), ("", 7)]), "all prices at the end");
}

#[test]
fn set_price_returns_the_error_and_changes_nothing() {
    for name in ["rope", "sail"] {
        for text in ["cheap", "", "-5", "9.5", " 9", "4294967296"] {
            let mut prices = price_list(&[("rope", 90)]);
            let expected = text.parse::<u32>().unwrap_err();
            assert_eq!(set_price(&mut prices, name, text), Err(expected), "set_price with {name:?} and {text:?}");
            assert_eq!(prices, price_list(&[("rope", 90)]), "the prices after set_price with {name:?} and {text:?}");
        }
    }
}

#[test]
fn captain_is_the_first_of_the_crew() {
    let mut crews = crew_list(&[("Alma", &["Ada", "Ben"]), ("Bo", &["Cy"]), ("Cleo", &[]), ("Dora", &["", "Eve"])]);
    for (boat, expected) in [("Alma", "Ada"), ("Bo", "Cy"), ("Dora", "")] {
        let result: Option<String> = captain(&crews, boat);
        assert_eq!(result, Some(expected.to_string()), "captain of {boat:?}");
    }
}

#[test]
fn captain_of_an_unknown_or_empty_boat() {
    let mut crews = crew_list(&[("Alma", &["Ada", "Ben"]), ("Cleo", &[])]);
    for boat in ["Cleo", "Zora", "alma", "Ada", ""] {
        assert_eq!(captain(&crews, boat), None, "captain of {boat:?}");
    }
    assert_eq!(captain(&HashMap::new(), "Alma"), None, "captain of a boat, without any boats");
}

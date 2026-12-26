use exercise::{frequent, rarest_first};
use std::collections::HashMap;

fn counts(entries: &[(&str, u32)]) -> HashMap<String, u32> {
    entries.iter().map(|(word, count)| (word.to_string(), *count)).collect()
}

const WORDS: [(&str, u32); 9] = [("tide", 5), ("high", 2), ("low", 2), ("Alma", 1), ("ebb", 9), ("Zoë", 2), ("wind", 1), ("a", 12), ("at", 5)];

#[test]
fn frequent_returns_sorted_words() {
    let map = counts(&WORDS);
    let cases: [(u32, &[&str]); 8] = [
        (0, &["Alma", "Zoë", "a", "at", "ebb", "high", "low", "tide", "wind"]), (1, &["Alma", "Zoë", "a", "at", "ebb", "high", "low", "tide", "wind"]),
        (2, &["Zoë", "a", "at", "ebb", "high", "low", "tide"]), (3, &["a", "at", "ebb", "tide"]), (5, &["a", "at", "ebb", "tide"]),
        (6, &["a", "ebb"]), (12, &["a"]), (13, &[]),
    ];
    for (least, expected) in cases {
        let words: Vec<String> = frequent(&map, least);
        assert_eq!(words, expected, "frequent with least = {least}, for {WORDS:?}");
    }
}

#[test]
fn frequent_with_an_empty_map() {
    assert!(frequent(&HashMap::new(), 0).is_empty(), "frequent of an empty map should be empty");
}

#[test]
fn rarest_first_sorts_by_count_and_word() {
    let expected = [(1, "Alma"), (1, "wind"), (2, "Zoë"), (2, "high"), (2, "low"), (5, "at"), (5, "tide"), (9, "ebb"), (12, "a")];
    let list: Vec<(u32, String)> = rarest_first(&counts(&WORDS));
    assert_eq!(list, expected.map(|(count, word)| (count, word.to_string())), "rarest_first of {WORDS:?}");
}

#[test]
fn rarest_first_with_small_maps() {
    assert!(rarest_first(&HashMap::new()).is_empty(), "rarest_first of an empty map should be empty");
    assert_eq!(rarest_first(&counts(&[("tide", 3)])), [(3, String::from("tide"))], "rarest_first of a map with one word");
    assert_eq!(rarest_first(&counts(&[("b", 10), ("a", 9)])), [(9, String::from("a")), (10, String::from("b"))], "rarest_first of a: 9 and b: 10");
}

#[test]
fn frequent_and_rarest_first_work_with_many_words() {
    let map: HashMap<String, u32> = (0..1000).map(|n| (format!("word {n:03}"), n)).collect();
    let list = rarest_first(&map);
    assert_eq!(list.len(), 1000, "the length of rarest_first for a map with 1000 words");
    for n in 0..1000 {
        assert_eq!(list[n], (n as u32, format!("word {n:03}")), "the element at index {n} of rarest_first, for a map with 1000 words");
    }
    let words = frequent(&map, 500);
    assert_eq!(words.len(), 500, "the length of frequent, for a map with 1000 words, of which 500 are frequent enough");
    for n in 0..500 {
        assert_eq!(words[n], format!("word {:03}", n + 500), "the element at index {n} of frequent, for a map with 1000 words");
    }
    assert_eq!(map.len(), 1000, "the length of the map afterwards");
}

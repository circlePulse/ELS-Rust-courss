use exercise::{build_index, words_on};
use std::collections::BTreeMap;

fn map(entries: &[(&str, &[usize])]) -> BTreeMap<String, Vec<usize>> {
    entries.iter().map(|(word, lines)| (word.to_string(), lines.to_vec())).collect()
}

fn check(text: &str, expected: &[(&str, &[usize])]) {
    let result: BTreeMap<String, Vec<usize>> = build_index(text);
    assert_eq!(result, map(expected), "index of {text:?}");
}

#[test]
fn build_index_lists_the_lines_of_each_word() {
    check("high tide\nlow tide", &[("high", &[1]), ("low", &[2]), ("tide", &[1, 2])]);
    check("a\nb\na\nc\na", &[("a", &[1, 3, 5]), ("b", &[2]), ("c", &[4])]);
    check("tide", &[("tide", &[1])]);
    check("tide tides ti", &[("ti", &[1]), ("tide", &[1]), ("tides", &[1])]);
}

#[test]
fn build_index_lists_each_line_once() {
    check("tide by tide\nthe tide\ntide tide tide", &[("by", &[1]), ("the", &[2]), ("tide", &[1, 2, 3])]);
    check("a b a b a", &[("a", &[1]), ("b", &[1])]);
}

#[test]
fn build_index_ignores_upper_and_lower_case() {
    check("The Tide\nthe TIDE turns\nTurns", &[("the", &[1, 2]), ("tide", &[1, 2]), ("turns", &[2, 3])]);
    check("Tide tide\nZOË Zoë", &[("tide", &[1]), ("zoë", &[2])]);
}

#[test]
fn build_index_counts_empty_lines() {
    check("high\n\nlow\n", &[("high", &[1]), ("low", &[3])]);
    check("\n\n  tide  \n   \n tide", &[("tide", &[3, 5])]);
    check("", &[]);
    check("\n \n", &[]);
}

#[test]
fn build_index_works_for_long_texts() {
    let result = build_index(&"high tide\nlow\n".repeat(500));
    let odd: Vec<usize> = (0..500).map(|n| 2 * n + 1).collect();
    let even: Vec<usize> = (1..=500).map(|n| 2 * n).collect();
    assert_eq!(result.len(), 3, "the number of words in the index of a text with 1000 lines and three different words");
    assert!(result["tide"] == odd && result["high"] == odd, "In a text with 1000 lines, a word on every odd line should have all the odd numbers from 1 to 999.");
    assert!(result["low"] == even, "In a text with 1000 lines, a word on every even line should have all the even numbers from 2 to 1000.");
}

#[test]
fn words_on_returns_the_words_of_a_line() {
    let entries: [(&str, &[usize]); 6] = [("alma", &[2]), ("high", &[1, 3]), ("low", &[2, 12]), ("the", &[1, 2, 3]), ("tide", &[1, 2, 3, 12]), ("zoë", &[3])];
    let book_index = map(&entries);
    let cases: [(usize, &[&str]); 6] = [(1, &["high", "the", "tide"]), (2, &["alma", "low", "the", "tide"]), (3, &["high", "the", "tide", "zoë"]), (12, &["low", "tide"]), (4, &[]), (0, &[])];
    for (line, expected) in cases {
        let words: Vec<String> = words_on(&book_index, line);
        assert_eq!(words, expected, "words_on line {line}, for the index {entries:?}");
    }
}

#[test]
fn words_on_with_an_empty_index() {
    assert!(words_on(&BTreeMap::new(), 1).is_empty(), "words_on line 1 of an empty index should be empty");
}

#[test]
fn words_on_works_together_with_index() {
    let result = build_index("Ebb and flood\n\nflood AND ebb and wind");
    for (line, expected) in [(1, &["and", "ebb", "flood"][..]), (2, &[]), (3, &["and", "ebb", "flood", "wind"])] {
        assert_eq!(words_on(&result, line), expected, "words_on line {line} of the index of a text with three lines");
    }
}

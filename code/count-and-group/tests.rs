use exercise::{by_length, count_words};
use std::collections::HashMap;

fn check_count(text: &str, expected: &[(&str, u32)]) {
    let counts: HashMap<String, u32> = count_words(text);
    let expected: HashMap<String, u32> = expected.iter().map(|(word, count)| (word.to_string(), *count)).collect();
    assert_eq!(counts, expected, "count_words of {text:?}");
}

#[test]
fn count_words_counts_every_word() {
    check_count("high tide low tide", &[("high", 1), ("tide", 2), ("low", 1)]);
    check_count("tide tide tide", &[("tide", 3)]);
    check_count("a b a c b a", &[("a", 3), ("b", 2), ("c", 1)]);
    check_count("tide", &[("tide", 1)]);
    check_count("tide tides ti", &[("tide", 1), ("tides", 1), ("ti", 1)]);
}

#[test]
fn count_words_leaves_words_as_they_are() {
    check_count("Tide tide TIDE tide", &[("Tide", 1), ("tide", 2), ("TIDE", 1)]);
    check_count("tide, tide. 7,5 harbour-map tide,", &[("tide,", 2), ("tide.", 1), ("7,5", 1), ("harbour-map", 1)]);
    check_count("Zoë 名前 Zoë {name}", &[("Zoë", 2), ("名前", 1), ("{name}", 1)]);
}

#[test]
fn count_words_with_spaces_and_newlines() {
    check_count("", &[]);
    check_count("   \n ", &[]);
    check_count("  high   tide\nlow\ttide\n\n", &[("high", 1), ("tide", 2), ("low", 1)]);
}

#[test]
fn count_words_works_for_long_texts() {
    check_count(&"high tide ".repeat(500), &[("high", 500), ("tide", 500)]);
    let words: Vec<String> = (0..1000).map(|n| format!("word{}", n % 300)).collect();
    let counts = count_words(&words.join(" "));
    assert_eq!(counts.len(), 300, "the number of different words that count_words finds in a text with 1000 words, 300 of them different");
    assert_eq!((counts.get("word0"), counts.get("word99"), counts.get("word100"), counts.get("word299")), (Some(&4), Some(&4), Some(&3), Some(&3)), "the counts of word0, word99, word100 and word299 in that text");
}

fn check_group(names: &[&str], expected: &[(usize, &[&str])]) {
    let list: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    let groups: HashMap<usize, Vec<String>> = by_length(&list);
    let expected: HashMap<usize, Vec<String>> = expected.iter().map(|(length, group)| (*length, group.iter().map(|name| name.to_string()).collect())).collect();
    assert_eq!(groups, expected, "by_length of {names:?}");
}

#[test]
fn by_length_groups_the_names() {
    check_group(&["Alma", "Bo", "Cleo", "Dora", "Cy"], &[(4, &["Alma", "Cleo", "Dora"]), (2, &["Bo", "Cy"])]);
    check_group(&["Bo", "Alma", "Eva"], &[(2, &["Bo"]), (4, &["Alma"]), (3, &["Eva"])]);
    check_group(&["Alma"], &[(4, &["Alma"])]);
    check_group(&[], &[]);
}

#[test]
fn by_length_keeps_the_order_and_repeats() {
    check_group(&["Dora", "Alma", "Dora", "Cleo", "Alma", "Alma"], &[(4, &["Dora", "Alma", "Dora", "Cleo", "Alma", "Alma"])]);
}

#[test]
fn by_length_counts_bytes() {
    check_group(&["Zoë", "Alma", "", "Eva", " ", ""], &[(4, &["Zoë", "Alma"]), (0, &["", ""]), (3, &["Eva"]), (1, &[" "])]);
}

#[test]
fn by_length_works_for_long_lists() {
    let names: Vec<String> = (0..1000).map(|n| "x".repeat(n % 300)).collect();
    let groups = by_length(&names);
    assert_eq!(groups.len(), 300, "the number of groups for 1000 names with 300 different lengths");
    for length in 0..300 {
        let expected = if length < 100 { 4 } else { 3 };
        assert_eq!(groups[&length].len(), expected, "the number of names with length {length}, in a list of 1000 names");
    }
}

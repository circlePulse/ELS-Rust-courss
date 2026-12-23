use exercise::{first_word, longest_word};

#[test]
fn first_word_finds_the_first_word() {
    let word: &str = first_word("high tide at noon");
    assert_eq!(word, "high", "first_word(\"high tide at noon\")");
    assert_eq!(first_word("tide"), "tide", "first_word(\"tide\")");
    assert_eq!(first_word("a b"), "a", "first_word(\"a b\")");
    assert_eq!(first_word("Zoë's boat"), "Zoë's", "first_word(\"Zoë's boat\")");
    assert_eq!(first_word("7,5 metres"), "7,5", "first_word(\"7,5 metres\")");
}

#[test]
fn first_word_ignores_spaces_around_it() {
    assert_eq!(first_word("   high   tide"), "high", "first_word(\"   high   tide\")");
    assert_eq!(first_word("tide "), "tide", "first_word(\"tide \")");
    assert_eq!(first_word(" tide"), "tide", "first_word(\" tide\")");
}

#[test]
fn first_word_can_be_empty() {
    assert_eq!(first_word(""), "", "first_word(\"\")");
    assert_eq!(first_word("   "), "", "first_word of three spaces");
}

#[test]
fn first_word_works_for_every_length() {
    for length in (1..=320).chain([500, 1000]) {
        let word = "tide!".repeat(length)[..length].to_string();
        let text = format!("{}{word} and so on", " ".repeat(length % 7));
        assert_eq!(first_word(&text), word, "first_word of a string whose first word has {length} letters");
        assert_eq!(first_word(&word), word, "first_word of a single word with {length} letters");
    }
}

#[test]
fn longest_word_finds_the_longest() {
    let word: &str = longest_word("the harbour is calm");
    assert_eq!(word, "harbour", "longest_word(\"the harbour is calm\")");
    assert_eq!(longest_word("harbour is calm"), "harbour", "longest_word(\"harbour is calm\")");
    assert_eq!(longest_word("calm is the harbour"), "harbour", "longest_word(\"calm is the harbour\")");
    assert_eq!(longest_word("  the   harbour  "), "harbour", "longest_word(\"  the   harbour  \")");
}

#[test]
fn longest_word_returns_the_first_of_several() {
    assert_eq!(longest_word("at boat sail tide"), "boat", "longest_word(\"at boat sail tide\")");
    assert_eq!(longest_word("b a"), "b", "longest_word(\"b a\")");
}

#[test]
fn longest_word_can_be_empty() {
    assert_eq!(longest_word(""), "", "longest_word(\"\")");
    assert_eq!(longest_word("  "), "", "longest_word of two spaces");
}

#[test]
fn longest_word_counts_bytes() {
    assert_eq!(longest_word("abc éé"), "éé", "longest_word(\"abc éé\"), because éé takes four bytes");
}

#[test]
fn longest_word_keeps_every_sign() {
    assert_eq!(longest_word("boat, sails"), "boat,", "longest_word(\"boat, sails\"), because the comma is part of the word");
    assert_eq!(longest_word("a harbour-map of tides"), "harbour-map", "longest_word(\"a harbour-map of tides\")");
    assert_eq!(longest_word("about 7,5 (metres) today"), "(metres)", "longest_word(\"about 7,5 (metres) today\")");
}

#[test]
fn longest_word_works_everywhere() {
    for size in (1..=130).chain([255, 256, 300, 500, 1000]) {
        for place in [0, size / 2, size - 1] {
            let words: Vec<&str> = (0..size).map(|i| if i == place { "harbour" } else { "tide" }).collect();
            assert_eq!(longest_word(&words.join(" ")), "harbour", "longest_word of {size} words, with the longest at place {place}");
        }
        let long = "ab".repeat(size);
        assert_eq!(longest_word(&format!("at {long} is x{long}")), format!("x{long}"), "longest_word with a word of {} letters", 2 * size + 1);
    }
}

use exercise::{first_long_word, longest_word};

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

#[test]
fn first_long_word_finds_the_first_match() {
    let word: &str = first_long_word("the tide is high", 4);
    assert_eq!(word, "tide", "first_long_word(\"the tide is high\", 4)");
    assert_eq!(first_long_word("the tide is high", 3), "the", "first_long_word(\"the tide is high\", 3)");
    assert_eq!(first_long_word("the tide is highest", 5), "highest", "first_long_word(\"the tide is highest\", 5)");
    assert_eq!(first_long_word("tide", 4), "tide", "first_long_word(\"tide\", 4)");
    assert_eq!(first_long_word("at 7,5 metres", 3), "7,5", "first_long_word(\"at 7,5 metres\", 3)");
}

#[test]
fn first_long_word_can_find_nothing() {
    assert_eq!(first_long_word("the tide is high", 5), "", "first_long_word(\"the tide is high\", 5)");
    assert_eq!(first_long_word("", 1), "", "first_long_word(\"\", 1)");
    assert_eq!(first_long_word("   ", 0), "", "first_long_word of three spaces, 0");
    assert_eq!(first_long_word("", 0), "", "first_long_word(\"\", 0)");
}

#[test]
fn first_long_word_ignores_extra_spaces() {
    assert_eq!(first_long_word("  high   tide ", 0), "high", "first_long_word(\"  high   tide \", 0)");
    assert_eq!(first_long_word("  at   high  tide ", 3), "high", "first_long_word(\"  at   high  tide \", 3)");
}

#[test]
fn first_long_word_counts_bytes() {
    assert_eq!(first_long_word("Bob Zoë", 4), "Zoë", "first_long_word(\"Bob Zoë\", 4)");
    assert_eq!(first_long_word("море high tides", 5), "море", "first_long_word(\"море high tides\", 5)");
}

#[test]
fn first_long_word_works_for_every_length() {
    for least in (0..=320).chain([500, 999, 1000]) {
        let long = "x".repeat(least.max(1));
        let short = "y".repeat(least.saturating_sub(1));
        // the match comes last, and then first
        assert_eq!(first_long_word(&format!("{short} {short} {long}"), least), long, "first_long_word with the match at the end, {least}");
        assert_eq!(first_long_word(&format!("{long} {long}z {short}"), least), long, "first_long_word with the match at the start, {least}");
        if least > 0 {
            assert_eq!(first_long_word(&short, least), "", "first_long_word without a match, {least}");
        }
    }
}

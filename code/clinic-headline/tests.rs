use exercise::longest_headline;

fn texts(articles: &[&str]) -> Vec<String> {
    articles.iter().map(|article| article.to_string()).collect()
}

fn check(articles: &[&str], expected: &str) {
    let list = texts(articles);
    let found: String = longest_headline(&list);
    assert_eq!(found, expected, "longest_headline for {articles:?}");
}

#[test]
fn finds_the_longest_headline() {
    check(&["Tide_table\nHigh at_noon", "Storm_at_sea\nAll ships_are safe"], "Storm at sea");
    check(&["Storm_at_sea\nAll ships_are safe", "Tide_table\nHigh at_noon"], "Storm at sea");
    check(&["High_tide", "a", "At_sea"], "High tide");
    check(&["a", "At_sea", "High_tide"], "High tide");
    check(&["At_sea", "High_tide", "a", "Storm_at_sea", "Ebb"], "Storm at sea");
}

#[test]
fn tidies_every_headline() {
    check(&["a_b"], "a b");
    check(&["_a__b_"], " a  b ");
    check(&["___\nx"], "   ");
    check(&["no line to tidy"], "no line to tidy");
}

#[test]
fn takes_the_first_of_several() {
    check(&["one", "two", "six"], "one");
    check(&["a", "one\nlonger line", "two", "of"], "one");
    check(&["a_b", "a b", "a-b"], "a b");
    check(&["a-b", "a_b"], "a-b");
}

#[test]
fn gives_an_empty_text_when_there_is_nothing() {
    check(&[], "");
    check(&[""], "");
    check(&["", "", ""], "");
    check(&["\nonly the second line"], "");
    check(&["\n", "", "x", "\n\n"], "x");
}

#[test]
fn only_the_first_line_counts() {
    check(&["sea\na very long second line", "boat\nx"], "boat");
    check(&["sea\n\n\n", "at"], "sea");
}

#[test]
fn length_is_counted_in_bytes() {
    check(&["été", "tide", "boat"], "été");
    check(&["tide", "été"], "été");
    check(&["名前", "tides", "harbour"], "harbour");
}

#[test]
fn keeps_everything_else_as_it_is() {
    for line in [" edges ", "a\ttab", "{line}", r"C:\new", "a\0b", "UPPER lower", "two  spaces", "- # * !", "St. Ives, 7:30; (late)", "ends with a dash -", "ß"] {
        check(&["", line, ""], line);
        check(&[line], line);
    }
}

#[test]
fn finds_it_at_every_place() {
    for size in [1, 2, 3, 10, 100, 255, 256, 257, 500, 1000] {
        for place in [0, 1, size / 2, size - 1] {
            let place = place.min(size - 1);
            let mut articles = vec![String::from("short_one\ntext_text_text_text"); size];
            articles[place] = String::from("the_longest_one\nx");
            assert_eq!(longest_headline(&articles), "the longest one", "longest_headline for {size} articles, with the longest at position {place}");
        }
    }
}

#[test]
fn works_for_headlines_of_every_length() {
    for length in (1..=130).chain([199, 200, 254, 255, 256, 257, 500, 1000, 5000]) {
        let line = "ab_".repeat(2000)[..length].to_string();
        let articles = vec![line[1..].to_string(), format!("{line}\nmore_text"), line.replace("a", "x")];
        assert!(longest_headline(&articles) == line.replace("_", " "), "The result is wrong for a longest headline of {length} bytes.");
    }
}

#[test]
fn every_call_stands_alone() {
    for _ in 0..3 {
        check(&["a_long_headline"], "a long headline");
        check(&["short"], "short");
        check(&[], "");
    }
}

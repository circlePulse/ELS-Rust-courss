use exercise::prices::price;
use exercise::seats::Hall;
use exercise::snacks::popcorn;
use exercise::tickets::group_price;

#[test]
fn price_depends_on_the_age() {
    for age in 0..=120 {
        let expected: u32 = if age < 14 { 6 } else { 11 };
        assert_eq!(price(age), expected, "price({age})");
    }
}

#[test]
fn group_price_adds_the_tickets() {
    let hall = Hall::new(10, 12);
    for (ages, expected) in [(vec![], 0), (vec![40], 11), (vec![13], 6), (vec![14], 11), (vec![5, 40, 41], 28), (vec![40, 5, 41, 6], 34), (vec![3, 3], 12)] {
        assert_eq!(group_price(&hall, &ages), Some(expected), "group_price for a hall with 120 seats and the ages {ages:?}");
    }
}

#[test]
fn group_price_needs_enough_seats() {
    let hall = Hall::new(2, 3);
    for people in 0..=20 {
        let ages = vec![30; people];
        let expected = if people <= 6 { Some(11 * people as u32) } else { None };
        assert_eq!(group_price(&hall, &ages), expected, "group_price for a hall with 6 seats and {people} people");
    }
    assert_eq!(group_price(&Hall::new(0, 5), &[30]), None, "group_price for a hall without any rows");
    assert_eq!(group_price(&Hall::new(1, 1), &[30]), Some(11), "group_price for a hall with one seat and one person");
}

#[test]
fn hall_size_is_unchanged() {
    assert_eq!(Hall::new(10, 12).size(), 120, "Hall::new(10, 12).size()");
}

#[test]
fn popcorn_is_one_bag_for_two() {
    for people in 0..=1000 {
        let bags: u32 = popcorn(people);
        assert!(bags * 2 >= people, "popcorn({people}) is {bags}, and that isn't enough");
        assert!(bags * 2 <= people + 1, "popcorn({people}) is {bags}, and that is too much");
    }
}

#[test]
fn snacks_has_a_file_of_its_own() {
    let found = ["src/snacks.rs", "src/snacks/mod.rs"].iter().any(|path| std::path::Path::new(path).exists());
    assert!(found, "there is no file src/snacks.rs");
}

/// Reads your code, because a test can't use what is private.
#[test]
fn hall_keeps_its_fields_private() {
    let words = words("src/seats.rs");
    let start = words.windows(2).position(|w| w[0] == "struct" && w[1] == "Hall").expect("a struct called Hall") + 2;
    let fields: Vec<&String> = words[start..].iter().take_while(|w| *w != "}").collect();
    assert!(!fields.iter().any(|w| *w == "pub"), "a field of `Hall` is public");
}

/// The words and signs of a source file, without its comments and strings.
fn words(path: &str) -> Vec<String> {
    let source = std::fs::read_to_string(path).unwrap_or_else(|_| panic!("there is no file {path}"));
    let (mut words, mut word, mut rest) = (Vec::new(), String::new(), source.as_str());
    while let Some(c) = rest.chars().next() {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        if !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        let skip = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            rest.find("*/").map_or(rest.len(), |end| end + 2)
        } else if c == '"' {
            let mut escaped = false;
            let end = rest[1..].find(|c| { let ends = c == '"' && !escaped; escaped = c == '\\' && !escaped; ends });
            end.map_or(rest.len(), |end| end + 2)
        } else if rest.starts_with("'\\") {
            rest[2..].char_indices().skip(1).find(|(_, c)| *c == '\'').map_or(rest.len(), |(end, _)| end + 3)
        } else if c == '\'' && rest.chars().nth(2) == Some('\'') {
            rest.chars().take(3).map(|c| c.len_utf8()).sum()
        } else {
            if !c.is_whitespace() {
                words.push(c.to_string());
            }
            c.len_utf8()
        };
        rest = &rest[skip..];
    }
    words
}

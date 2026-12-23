use exercise::{initials, is_ascii_only};

#[test]
fn initials_takes_one_character_per_word() {
    let letters: String = initials("Ada Lovelace");
    assert_eq!(letters, "AL", "initials(\"Ada Lovelace\")");
    assert_eq!(initials("Zoë de Boer"), "ZdB", "initials(\"Zoë de Boer\")");
    assert_eq!(initials("Bo"), "B", "initials(\"Bo\")");
    assert_eq!(initials("x"), "x", "initials(\"x\")");
    assert_eq!(initials("Anna Adams"), "AA", "initials(\"Anna Adams\")");
    assert_eq!(initials("Anne-Marie J.R. Smit"), "AJS", "initials(\"Anne-Marie J.R. Smit\")");
}

#[test]
fn initials_works_in_other_scripts() {
    assert_eq!(initials("Örjan Ångström"), "ÖÅ", "initials(\"Örjan Ångström\")");
    assert_eq!(initials("Анна Каренина"), "АК", "initials(\"Анна Каренина\")");
    assert_eq!(initials("🌊 surf"), "🌊s", "initials(\"🌊 surf\")");
    assert_eq!(initials("e\u{301}va Smit"), "eS", "initials(\"e\\u{{301}}va Smit\"), where the accent is a character of its own");
}

#[test]
fn initials_ignores_extra_spaces() {
    assert_eq!(initials("  Ada   Lovelace "), "AL", "initials(\"  Ada   Lovelace \")");
    assert_eq!(initials(""), "", "initials(\"\")");
    assert_eq!(initials("   "), "", "initials of three spaces");
}

#[test]
fn initials_works_for_every_size() {
    for size in (1..=300).chain([500, 1000]) {
        let first: Vec<char> = "aë海🌊Z".chars().cycle().take(size).collect();
        let words: Vec<String> = first.iter().map(|letter| format!("{letter}öx")).collect();
        assert_eq!(initials(&words.join(" ")), first.iter().collect::<String>(), "initials of {size} words");
    }
}

#[test]
fn is_ascii_only_looks_at_every_character() {
    assert!(is_ascii_only("tide"), "is_ascii_only(\"tide\") should be true");
    assert!(is_ascii_only("High tide, 7.5 m!"), "is_ascii_only(\"High tide, 7.5 m!\") should be true");
    assert!(is_ascii_only(""), "is_ascii_only(\"\") should be true");
    assert!(!is_ascii_only("Zoë"), "is_ascii_only(\"Zoë\") should be false");
    assert!(!is_ascii_only("ëa"), "is_ascii_only(\"ëa\") should be false");
    assert!(!is_ascii_only("🌊"), "is_ascii_only(\"🌊\") should be false");
}

#[test]
fn is_ascii_only_works_for_every_character() {
    for number in (0..0x3000).chain([0xFFFD, 0x1F30A, 0x10FFFF]) {
        let letter = char::from_u32(number).unwrap();
        assert_eq!(is_ascii_only(&letter.to_string()), number < 128, "is_ascii_only of the single character {letter:?}");
    }
    for length in (1..=300).chain([500, 1000]) {
        for place in [0, length / 2, length - 1] {
            let text: String = (0..length).map(|i| if i == place { 'é' } else { 'e' }).collect();
            assert!(!is_ascii_only(&text), "is_ascii_only should be false for {length} characters with an é at place {place}");
        }
        assert!(is_ascii_only(&"e".repeat(length)), "is_ascii_only should be true for {length} times e");
    }
}

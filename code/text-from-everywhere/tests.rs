use exercise::{initials, is_plain, shorten, underlined};

const TEXTS: [&str; 12] = ["", "a", "tide", "Zoë", "ëë", "море", "海の家", "🌊 surf 🌊", "cafe\u{301}", "Jörg Ångström", "مرحبا", "a\u{0}b\tc\nd"];

// the byte at which the character with this number begins, or the end of the text
fn place(text: &str, number: usize) -> usize {
    text.char_indices().map(|(at, _)| at).nth(number).unwrap_or(text.len())
}

#[test]
fn shorten_works_in_english() {
    let short: &str = shorten("high tide", 4);
    assert_eq!(short, "high", "shorten(\"high tide\", 4)");
    assert_eq!(shorten("high tide", 0), "", "shorten(\"high tide\", 0)");
}

#[test]
fn shorten_counts_characters() {
    assert_eq!(shorten("Zoë Smit", 3), "Zoë", "shorten(\"Zoë Smit\", 3)");
    assert_eq!(shorten("Zoë Smit", 5), "Zoë S", "shorten(\"Zoë Smit\", 5)");
    assert_eq!(shorten("море", 2), "мо", "shorten(\"море\", 2)");
    assert_eq!(shorten("🌊🌊🌊", 1), "🌊", "shorten(\"🌊🌊🌊\", 1)");
}

#[test]
fn shorten_leaves_short_texts_alone() {
    assert_eq!(shorten("tide", 4), "tide", "shorten(\"tide\", 4)");
    assert_eq!(shorten("tide", 5), "tide", "shorten(\"tide\", 5)");
    assert_eq!(shorten("Zoë", 1000), "Zoë", "shorten(\"Zoë\", 1000)");
    assert_eq!(shorten("", 0), "", "shorten(\"\", 0)");
    assert_eq!(shorten("", 7), "", "shorten(\"\", 7)");
}

#[test]
fn shorten_works_for_every_text() {
    for text in TEXTS {
        for most in 0..=20 {
            assert_eq!(shorten(text, most), &text[..place(text, most)], "shorten({text:?}, {most})");
        }
    }
    for length in (0..=130).chain([255, 256, 257, 500, 1000]) {
        let text = "aë海🌊".chars().cycle().take(length).collect::<String>();
        for most in [0, 1, length / 2, length.saturating_sub(1), length, length + 1, 1000] {
            assert_eq!(shorten(&text, most), &text[..place(&text, most)], "shorten of a text with {length} characters, to {most}");
        }
    }
}

#[test]
fn underlined_works_in_english() {
    let lines: String = underlined("tide");
    assert_eq!(lines, "tide\n====", "underlined(\"tide\")");
    assert_eq!(underlined("high tide"), "high tide\n=========", "underlined(\"high tide\")");
}

#[test]
fn underlined_counts_characters() {
    assert_eq!(underlined("Zoë"), "Zoë\n===", "underlined(\"Zoë\")");
    assert_eq!(underlined("море"), "море\n====", "underlined(\"море\")");
    assert_eq!(underlined("🌊"), "🌊\n=", "underlined(\"🌊\")");
    assert_eq!(underlined(""), "\n", "underlined(\"\")");
}

#[test]
fn underlined_works_for_every_text() {
    for text in TEXTS.into_iter().chain([" a ", "=", "{title}", "C:\\new"]) {
        assert_eq!(underlined(text), format!("{text}\n{}", "=".repeat(text.chars().count())), "underlined({text:?})");
    }
    for length in (0..=300).chain([500, 1000]) {
        let text = "ëa".chars().cycle().take(length).collect::<String>();
        assert_eq!(underlined(&text), format!("{text}\n{}", "=".repeat(length)), "underlined of a title with {length} characters");
    }
}

#[test]
fn initials_takes_one_character_per_word() {
    let letters: String = initials("Ada Lovelace");
    assert_eq!(letters, "AL", "initials(\"Ada Lovelace\")");
    assert_eq!(initials("Zoë de Boer"), "ZdB", "initials(\"Zoë de Boer\")");
    assert_eq!(initials("Bo"), "B", "initials(\"Bo\")");
    assert_eq!(initials("x"), "x", "initials(\"x\")");
}

#[test]
fn initials_works_in_other_scripts() {
    assert_eq!(initials("Örjan Ångström"), "ÖÅ", "initials(\"Örjan Ångström\")");
    assert_eq!(initials("Анна Каренина"), "АК", "initials(\"Анна Каренина\")");
    assert_eq!(initials("🌊 surf"), "🌊s", "initials(\"🌊 surf\")");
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
fn is_plain_looks_at_every_character() {
    assert!(is_plain("tide"), "is_plain(\"tide\") should be true");
    assert!(is_plain("High tide, 7.5 m!"), "is_plain(\"High tide, 7.5 m!\") should be true");
    assert!(is_plain(""), "is_plain(\"\") should be true");
    assert!(!is_plain("Zoë"), "is_plain(\"Zoë\") should be false");
    assert!(!is_plain("ëa"), "is_plain(\"ëa\") should be false");
    assert!(!is_plain("🌊"), "is_plain(\"🌊\") should be false");
}

#[test]
fn is_plain_works_for_every_character() {
    for number in (0..0x3000).chain([0xFFFD, 0x1F30A, 0x10FFFF]) {
        let letter = char::from_u32(number).unwrap();
        assert_eq!(is_plain(&letter.to_string()), number < 128, "is_plain of the single character {letter:?}");
    }
    for length in (1..=300).chain([500, 1000]) {
        for place in [0, length / 2, length - 1] {
            let text: String = (0..length).map(|i| if i == place { 'é' } else { 'e' }).collect();
            assert!(!is_plain(&text), "is_plain should be false for {length} characters with an é at place {place}");
        }
        assert!(is_plain(&"e".repeat(length)), "is_plain should be true for {length} times e");
    }
}

use exercise::{shorten, underlined};

const TEXTS: [&str; 12] = ["", "a", "tide", "Zoë", "ëë", "море", "海の家", "🌊 surf 🌊", "cafe\u{301}", "Jörg Ångström", "مرحبا", "a\u{0}b\tc\nd"];

// the byte at which the character with this number begins, or the end of the string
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
fn shorten_leaves_short_strings_alone() {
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
            assert_eq!(shorten(&text, most), &text[..place(&text, most)], "shorten of a string with {length} characters, to {most}");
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

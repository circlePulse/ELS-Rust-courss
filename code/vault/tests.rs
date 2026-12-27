#![allow(unused_mut)]
use exercise::vault::Vault;

#[test]
fn new_starts_with_three_tries() {
    for code in [0, 1, 4711, u32::MAX] {
        let mut vault = Vault::new(code);
        let tries: u32 = vault.tries_left();
        assert_eq!(tries, 3, "tries_left() of a new vault with the code {code}");
    }
}

#[test]
fn open_accepts_only_the_right_code() {
    for code in [0, 1, 255, 256, 4711, 65_536, u32::MAX] {
        for wrong in [0, 1, 255, 256, 4710, 4711, 4712, 65_535, 65_536, u32::MAX - 1, u32::MAX] {
            let mut vault = Vault::new(code);
            let opened: bool = vault.open(wrong);
            assert_eq!(opened, wrong == code, "open({wrong}) for a vault with the code {code}");
        }
    }
}

#[test]
fn open_works_again_and_again() {
    let mut vault = Vault::new(4711);
    for n in 1..=300 {
        assert!(vault.open(4711), "open(4711) with the right code, call number {n}");
        assert_eq!(vault.tries_left(), 3, "tries_left() after the right code, call number {n}");
    }
}

#[test]
fn tries_left_counts_the_wrong_codes() {
    let mut vault = Vault::new(4711);
    for left in [2, 1, 0] {
        assert!(!vault.open(1), "open(1) for a vault with the code 4711");
        assert_eq!(vault.tries_left(), left, "tries_left() after {} wrong codes", 3 - left);
        assert_eq!(vault.tries_left(), left, "tries_left() a second time");
    }
}

#[test]
fn open_gives_the_tries_back() {
    let mut vault = Vault::new(4711);
    for round in 1..=5 {
        for wrong in [1, 2] {
            assert!(!vault.open(wrong), "open({wrong}) for a vault with the code 4711");
        }
        assert_eq!(vault.tries_left(), 1, "tries_left() after two wrong codes, round {round}");
        assert!(vault.open(4711), "open(4711) after two wrong codes, round {round}");
        assert_eq!(vault.tries_left(), 3, "tries_left() after the right code, round {round}");
    }
}

#[test]
fn open_is_blocked_after_three_wrong_codes() {
    let mut vault = Vault::new(4711);
    for wrong in [1, 1, 2] {
        vault.open(wrong);
    }
    for code in [4711, 1, 4711, 0, 4711] {
        assert!(!vault.open(code), "open({code}) after three wrong codes in a row");
        assert_eq!(vault.tries_left(), 0, "tries_left() of a blocked vault, after open({code})");
    }
    for _ in 0..300 {
        assert!(!vault.open(4711), "open(4711) for a blocked vault, many times");
    }
    assert_eq!(vault.tries_left(), 0, "tries_left() of a blocked vault at the end");
}

#[test]
fn new_vaults_do_not_share_anything() {
    let mut first = Vault::new(1);
    let mut second = Vault::new(2);
    for _ in 0..3 {
        first.open(2);
    }
    assert_eq!((first.tries_left(), second.tries_left()), (0, 3), "tries_left() of both vaults after three wrong codes for the first");
    assert!(second.open(2), "open(2) for the second vault, after the first one was blocked");
    assert!(Vault::new(1).open(1), "open(1) for a third vault");
}

/// Reads your code, because a test can't call what is private.
#[test]
fn nothing_else_is_public() {
    let words = words("src/lib.rs");
    let start = words.windows(2).position(|w| w[0] == "struct" && w[1] == "Vault").expect("a struct called Vault") + 2;
    let mut depth = 0;
    for (i, word) in words.iter().enumerate().skip(start) {
        assert!(!is_public(&words[i..]), "a field of `Vault` is public, so code outside can read or change it");
        match word.as_str() {
            "{" | "(" => depth += 1,
            "}" | ")" => depth -= 1,
            _ => {}
        }
        if depth == 0 && matches!(word.as_str(), "}" | ")" | ";") {
            break;
        }
    }
    for (i, word) in words.iter().enumerate() {
        if is_public(&words[i..]) {
            let after = if words[i + 1] == "(" { words[i..].iter().position(|w| w == ")").unwrap() + 1 } else { 1 };
            let rest: Vec<&str> = words[i + after..].iter().map(|w| w.as_str()).filter(|w| *w != "const").take(2).collect();
            if rest.first() == Some(&"fn") {
                let name = rest.get(1).unwrap_or(&"");
                assert!(["new", "open", "tries_left"].contains(name), "the function `{name}` is public, but the task doesn't ask for it");
            }
        }
    }
}

/// `pub`, `pub(crate)` and so on. Only `pub(self)` means private.
fn is_public(words: &[String]) -> bool {
    words[0] == "pub" && !(words.len() > 2 && words[1] == "(" && words[2] == "self")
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

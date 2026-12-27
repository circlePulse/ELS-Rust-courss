use exercise::report::table;
use exercise::votes::count_votes;
use std::collections::BTreeMap;
use std::process::Command;

fn votes(list: &[(&str, u32)]) -> BTreeMap<String, u32> {
    list.iter().map(|(drink, count)| (drink.to_string(), *count)).collect()
}

#[test]
fn count_votes_counts_the_lines() {
    for (text, expected) in [
        ("", vec![]), ("tea", vec![("tea", 1)]), ("tea\ntea\n", vec![("tea", 2)]), (" tea \ntea", vec![("tea", 2)]),
        ("tea\n\n  \ncoffee\n", vec![("coffee", 1), ("tea", 1)]), ("Tea\ntea\ngreen tea", vec![("Tea", 1), ("green tea", 1), ("tea", 1)]),
    ] {
        assert_eq!(count_votes(text), votes(&expected), "count_votes({text:?})");
    }
}

#[test]
fn table_draws_a_bar_for_each_drink() {
    for (list, expected) in [
        (vec![], ""), (vec![("tea", 3)], "tea: ### 3\n"), (vec![("water", 1), ("coffee", 2)], "coffee: ## 2\nwater: # 1\n"), (vec![("milk", 0)], "milk:  0\n"),
        (vec![("tea", 12)], "tea: ############ 12\n"),
    ] {
        assert_eq!(table(&votes(&list)), expected, "table for {list:?}");
    }
}

#[test]
fn the_program_prints_the_same_as_before() {
    let output = Command::new(env!("CARGO_BIN_EXE_exercise")).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout), "coffee: ## 2\ntea: ### 3\nwater: # 1\n", "the output of the program");
    assert!(output.status.success(), "the program should end with the exit code 0");
}

/// Reads your code, because a test can't see where a function is or whether it is private.
#[test]
fn main_contains_only_main() {
    let words = words("src/main.rs");
    let functions: Vec<&str> = words.windows(2).filter(|w| w[0] == "fn").map(|w| w[1].as_str()).collect();
    assert_eq!(functions, ["main"], "the functions in src/main.rs");
    assert!(!words.iter().any(|w| w == "mod"), "src/main.rs has a `mod` line, but the modules belong to the library");
}

#[test]
fn bar_is_private() {
    let words = words("src/report.rs");
    let bar = words.windows(2).position(|w| w[0] == "fn" && w[1] == "bar").expect("a function `bar` in src/report.rs");
    assert!(bar == 0 || (words[bar - 1] != "pub" && words[bar - 1] != ")"), "`bar` is public, but only `table` needs it");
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

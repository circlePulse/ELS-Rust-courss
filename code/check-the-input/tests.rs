use exercise::{add_up, check_name, read_people};

fn error(message: &str) -> Result<u32, String> {
    Err(message.to_string())
}

#[test]
fn read_people_accepts_1_to_12() {
    for people in 1..=12u32 {
        for text in [format!("{people}"), format!(" {people}"), format!("{people}  "), format!("  {people} ")] {
            let result: Result<u32, String> = read_people(&text);
            assert_eq!(result, Ok(people), "read_people({text:?})");
        }
    }
}

#[test]
fn read_people_checks_the_range() {
    for people in [0, 13, 14, 40, 100, 255, 256, 257, 1000, 65537, u32::MAX] {
        assert_eq!(read_people(&people.to_string()), error(&format!("must be from 1 to 12, not {people}")), "read_people(\"{people}\")");
        assert_eq!(read_people(&format!(" {people} ")), error(&format!("must be from 1 to 12, not {people}")), "read_people(\" {people} \")");
    }
}

#[test]
fn read_people_refuses_what_is_not_a_number() {
    for text in ["six", "4x", "x4", "-3", "-0", "1 2", "3.0", "2,5", "4294967296", "99999999999999999999", "é", "{people}", "1\n2"] {
        assert_eq!(read_people(text), error(&format!("not a valid number: {text}")), "read_people({text:?})");
        assert_eq!(read_people(&format!("  {text} ")), error(&format!("not a valid number: {text}")), "read_people({:?})", format!("  {text} "));
    }
}

#[test]
fn read_people_without_any_text() {
    for text in ["", " ", "   "] {
        assert_eq!(read_people(text), error("not a valid number: "), "read_people({text:?})");
    }
}

#[test]
fn check_name_accepts_up_to_20_characters() {
    for name in ["Ada", "B", "Ada Lovelace", " Ada", "7", "Zoë", "abcdefghijklmnopqrst", "ßßßßßßßßßßßßßßßßßßßß", "日本日本日本日本日本日本日本日本日本日本"] {
        let result: Result<(), String> = check_name(name);
        assert_eq!(result, Ok(()), "check_name({name:?})");
    }
}

#[test]
fn check_name_needs_a_name() {
    for name in ["", " ", "   ", "          "] {
        assert_eq!(check_name(name), Err("the name is missing".to_string()), "check_name({name:?})");
    }
}

#[test]
fn check_name_counts_the_characters() {
    for length in [21, 22, 40, 100, 255, 256, 257, 1000] {
        for letter in ["a", "é", "日"] {
            let name = letter.repeat(length);
            assert_eq!(check_name(&name), Err(format!("{length} characters are too many")), "check_name of a name with {length} times {letter:?}");
        }
    }
    for (name, length) in [("Ada Lovelace of London", 22), (" Ada Lovelace of Hull", 21), ("Ada Lovelace of Hull ", 21), ("  Ada Lovelace of Hull  ", 24), ("Ada                    ", 23)] {
        assert_eq!(check_name(name), Err(format!("{length} characters are too many")), "check_name({name:?})");
    }
    for name in [" Ada Lovelace of Rom", "Ada                 "] {
        assert_eq!(check_name(name), Ok(()), "check_name({name:?}), which has 20 characters");
    }
}

#[test]
fn add_up_skips_what_is_not_a_number() {
    for (texts, expected) in [
        (vec!["4", "x", "7"], 11), (vec!["4", "7"], 11), (vec!["x", "4"], 4), (vec!["4", "x"], 4), (vec!["x", "y"], 0), (vec![], 0),
        (vec!["", "5", ""], 5), (vec!["-5", "5"], 5), (vec!["2.5", "3"], 3), (vec![" 4", "1"], 1), (vec!["0", "9", "9"], 18), (vec!["1000000", "2"], 1000002),
        (vec!["99999999999", "1"], 1), (vec!["x", "x", "1", "x", "2"], 3),
    ] {
        let owned: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
        let sum: u32 = add_up(&owned);
        assert_eq!(sum, expected, "add_up of {texts:?}");
    }
}

#[test]
fn add_up_works_with_long_lists() {
    let texts: Vec<String> = (1..=1000).map(|n| if n % 2 == 0 { n.to_string() } else { format!("n{n}") }).collect();
    assert_eq!(add_up(&texts), 250500, "add_up of 1000 texts, where every second one is a number");
    assert_eq!(add_up(&texts[..4]), 6, "add_up of {:?}", &texts[..4]);
}

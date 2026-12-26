use exercise::{sign_up, volume};
use std::num::ParseIntError;

fn parse_error(text: &str) -> ParseIntError {
    text.parse::<u32>().unwrap_err()
}

#[test]
fn volume_multiplies_the_sides() {
    for (text, expected) in [("4x3x2", 24), ("10x10x10", 1000), ("1x1x1", 1), ("5x7x1", 35), ("2x3x4", 24), ("0x5x5", 0), ("5x5x0", 0), ("100x100x100", 1000000), ("4x3", 12), ("7", 7), ("2x2x2x2x2", 32), ("300x2", 600), ("2x1000", 2000), ("256", 256), ("65536x3", 196608), ("4294967295x1", u32::MAX)] {
        let result: Result<u32, ParseIntError> = volume(text);
        assert_eq!(result, Ok(expected), "volume({text:?})");
    }
}

#[test]
fn volume_returns_the_first_error() {
    for (text, wrong) in [("4xax2", "a"), ("ax3x2", "a"), ("4x3xa", "a"), ("", ""), ("4x", ""), ("x4", ""), ("4xx2", ""), ("4 x 3", "4 "), ("4x-3", "-3"), ("4X3", "4X3"), ("4x99999999999", "99999999999"), ("ax99999999999", "a"), ("99999999999xa", "99999999999"), ("4xx99999999999xa", ""), ("0xa", "a")] {
        assert_eq!(volume(text), Err(parse_error(wrong)), "volume({text:?})");
    }
}

#[test]
fn sign_up_says_which_group() {
    for (name, age, group) in [("Ada", "36", 6), ("Bo", "6", 1), ("Bo", "11", 1), ("Bo", "12", 2), ("Zoë", "17", 2), ("Cleo Day", "99", 16), (" ", "6", 1)] {
        let result: Result<String, String> = sign_up(name, age);
        assert_eq!(result, Ok(format!("{name} swims in group {group}")), "sign_up({name:?}, {age:?})");
    }
}

#[test]
fn sign_up_passes_on_a_missing_name() {
    for age in ["36", "6"] {
        assert_eq!(sign_up("", age), Err("the name is missing".to_string()), "sign_up(\"\", {age:?})");
    }
}

#[test]
fn sign_up_passes_on_a_wrong_age() {
    for (age, message) in [("5", "5 is too young"), ("0", "0 is too young"), ("x", "not an age: x"), ("", "not an age: "), ("-7", "not an age: -7"), (" 7", "not an age:  7")] {
        assert_eq!(sign_up("Ada", age), Err(message.to_string()), "sign_up(\"Ada\", {age:?})");
    }
}

#[test]
fn sign_up_checks_the_name_first() {
    for age in ["5", "x", ""] {
        assert_eq!(sign_up("", age), Err("the name is missing".to_string()), "sign_up(\"\", {age:?})");
    }
}

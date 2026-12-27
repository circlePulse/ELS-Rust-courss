#![allow(unused_mut)]
use exercise::Percent;
use std::panic::catch_unwind;

/// The error that `parse` returns. A `Percent` has no `Debug`, so it can't be compared directly.
fn error(text: &str) -> String {
    match Percent::parse(text) {
        Ok(_) => format!("Ok, but {text:?} should be an error"),
        Err(error) => error,
    }
}

#[test]
fn new_accepts_0_to_100() {
    for value in 0..=100 {
        let mut percent = Percent::new(value);
        assert_eq!(percent.of(100), value, "Percent::new({value}).of(100)");
    }
}

#[test]
fn new_panics_above_100() {
    for value in [101, 102, 120, 200, 255, 256, 300, 1000, u32::MAX] {
        let message = match catch_unwind(|| { Percent::new(value); }) {
            Ok(()) => panic!("Percent::new({value}) should panic"),
            Err(message) => message,
        };
        let text = match message.downcast_ref::<String>() {
            Some(text) => text.to_string(),
            None => message.downcast_ref::<&str>().unwrap_or(&"").to_string(),
        };
        assert!(text.contains(&value.to_string()), "Percent::new({value}) panics, but the message {text:?} doesn't contain the number");
    }
}

#[test]
fn parse_reads_a_percentage() {
    for value in 0..=100 {
        for text in [format!("{value}%"), format!("0{value}%")] {
            let result: Result<Percent, String> = Percent::parse(&text);
            match result {
                Ok(mut percent) => assert_eq!(percent.of(100), value, "Percent::parse({text:?}), then of(100)"),
                Err(error) => panic!("Percent::parse({text:?}) returned an error: {error:?}"),
            }
        }
    }
}

#[test]
fn parse_needs_the_sign() {
    for text in ["45", "", "abc", "120", "45 percent", "45% ", "%45", "é", "4%5"] {
        assert_eq!(error(text), format!("the % is missing: {text}"), "the error of Percent::parse({text:?})");
    }
}

#[test]
fn parse_needs_a_number() {
    for number in ["abc", "", " 45", "45 ", "-5", "4.5", "45%", "%", "4294967296", "é"] {
        let text = format!("{number}%");
        assert_eq!(error(&text), format!("not a number: {number}"), "the error of Percent::parse({text:?})");
    }
}

#[test]
fn parse_checks_the_range() {
    for value in [101, 102, 120, 255, 256, 300, 356, 1000, u32::MAX] {
        let text = format!("{value}%");
        assert_eq!(error(&text), format!("more than 100: {value}"), "the error of Percent::parse({text:?})");
    }
}

#[test]
fn of_calculates_a_part() {
    for (value, amount, expected) in [(50, 80, 40), (0, 80, 0), (100, 80, 80), (10, 99, 9), (33, 10, 3), (99, 1, 0), (1, 99, 0), (1, 100, 1), (7, 1000000, 70000), (100, 1000000, 1000000), (45, 0, 0), (19, 250, 47), (29, 100, 29), (57, 100, 57)] {
        let mut percent = Percent::new(value);
        let part: u32 = percent.of(amount);
        assert_eq!(part, expected, "Percent::new({value}).of({amount})");
        assert_eq!(percent.of(amount), expected, "Percent::new({value}).of({amount}), called a second time");
    }
}

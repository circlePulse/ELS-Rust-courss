use exercise::{parse_boats, parse_line, Boat, LineError, Problem};

fn boat(name: &str, seats: u32) -> Boat {
    Boat { name: name.to_string(), seats }
}

fn not_a_number(text: &str) -> Problem {
    Problem::NotANumber(text.to_string())
}

#[test]
fn problem_has_a_message_for_each_variant() {
    for (problem, message) in [
        (Problem::NoComma, "there is no comma"), (Problem::NoName, "the name is missing"),
        (not_a_number("twelve"), "not a number: twelve"), (not_a_number(""), "not a number: "), (not_a_number("{}"), "not a number: {}"),
    ] {
        assert_eq!(problem.to_string(), message, "the message of {problem:?}");
        let error = LineError { line: 3, problem };
        assert_eq!(error.to_string(), format!("line 3: {message}"), "the message of a LineError in line 3");
    }
}

#[test]
fn parse_line_reads_a_boat() {
    for (line, name, seats) in [("Alma, 12", "Alma", 12), ("Bo,4", "Bo", 4), ("  Zoë Day ,  0  ", "Zoë Day", 0), ("7, 7", "7", 7), ("Alma, 4294967295", "Alma", u32::MAX), ("Alma\t,\t256", "Alma", 256)] {
        let result: Result<Boat, Problem> = parse_line(line);
        assert_eq!(result, Ok(boat(name, seats)), "parse_line({line:?})");
    }
}

#[test]
fn parse_line_needs_a_comma() {
    for line in ["Alma 12", "", " ", "12", "Alma; 12", "é"] {
        assert_eq!(parse_line(line), Err(Problem::NoComma), "parse_line({line:?})");
    }
}

#[test]
fn parse_line_needs_a_name() {
    for line in [", 12", " , 12", ",", ", twelve", ",12,"] {
        assert_eq!(parse_line(line), Err(Problem::NoName), "parse_line({line:?})");
    }
}

#[test]
fn parse_line_needs_a_number() {
    for (line, wrong) in [("Alma, twelve", "twelve"), ("Alma,", ""), ("Alma, ", ""), ("Alma, -4", "-4"), ("Alma,  4 5 ", "4 5"), ("Alma, 12, 3", "12, 3"), ("Alma,,4", ",4"), ("Alma, 4.0", "4.0"), ("Alma, 4294967296", "4294967296")] {
        assert_eq!(parse_line(line), Err(not_a_number(wrong)), "parse_line({line:?})");
    }
}

#[test]
fn parse_boats_reads_every_line() {
    for (text, expected) in [("Alma, 12\nBo, 4\n", vec![boat("Alma", 12), boat("Bo", 4)]), ("Bo, 4\nAlma, 12\nBo, 4", vec![boat("Bo", 4), boat("Alma", 12), boat("Bo", 4)]), ("Alma, 1", vec![boat("Alma", 1)]), ("", vec![])] {
        let result: Result<Vec<Boat>, LineError> = parse_boats(text);
        assert_eq!(result, Ok(expected), "parse_boats({text:?})");
    }
}

#[test]
fn parse_boats_returns_the_first_problem() {
    for (text, line, problem) in [
        ("Alma 12\nBo, 4\n", 1, Problem::NoComma), ("Alma, 12\n, 4\n", 2, Problem::NoName), ("Alma, 12\nBo, 4\nCleo, x\n", 3, not_a_number("x")),
        ("Alma, 12\nBo, x\nCleo\n, 4\n", 2, not_a_number("x")), ("Alma, 12\n\nBo, 4\n", 2, Problem::NoComma), ("Alma, 12\nAlma, 12\nAlma, y\nAlma, z", 3, not_a_number("y")), ("\n", 1, Problem::NoComma),
    ] {
        assert_eq!(parse_boats(text), Err(LineError { line, problem }), "parse_boats({text:?})");
    }
}

#[test]
fn parse_boats_works_with_long_texts() {
    let mut text = String::new();
    for i in 1..=300 {
        text.push_str(&format!("boat {i}, {i}\n"));
    }
    assert_eq!(parse_boats(&text).unwrap_or(Vec::new()).len(), 300, "the number of boats in a text with 300 good lines");
    text.push_str("no comma\n, 5\n");
    assert_eq!(parse_boats(&text), Err(LineError { line: 301, problem: Problem::NoComma }), "parse_boats, where line 301 is the first wrong one");
}

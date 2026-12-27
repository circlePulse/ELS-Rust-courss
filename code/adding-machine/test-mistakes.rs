use std::io::Write;
use std::process::{Command, Stdio};

/// Starts your program with these arguments and this input.
/// Returns the standard output, the standard error and the exit code.
fn machine(args: &[&str], input: &str) -> (String, String, Option<i32>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_adding_machine"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A program that ends early doesn't read everything, and that is fine.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&output.stdout).trim_end_matches('\n').to_string(),
        String::from_utf8_lossy(&output.stderr).trim_end_matches('\n').to_string(),
        output.status.code(),
    )
}

fn mistake(input: &str, message: &str) {
    let (out, err, code) = machine(&["EUR"], input);
    assert_eq!(err, message, "the standard error for the input {input:?}");
    assert_eq!(code, Some(1), "the exit code for the input {input:?}");
    assert_eq!(out, "", "the standard output for the input {input:?} should be empty");
}

#[test]
fn names_the_wrong_line() {
    mistake("abc\n", "line 1: not a number: abc");
    mistake("5\nabc\n", "line 2: not a number: abc");
    mistake("5\n12\nten\n7\n", "line 3: not a number: ten");
    mistake("5\n12\n7\ntwo words", "line 4: not a number: two words");
}

#[test]
fn counts_empty_lines_too() {
    mistake("\nabc\n", "line 2: not a number: abc");
    mistake("5\n\n   \n\nabc\n", "line 5: not a number: abc");
}

#[test]
fn shows_the_text_without_the_spaces_around_it() {
    mistake("5\n   abc  \n", "line 2: not a number: abc");
    mistake("  1 000 \n", "line 1: not a number: 1 000");
}

#[test]
fn stops_at_the_first_wrong_line() {
    mistake("5\nabc\ndef\n", "line 2: not a number: abc");
    mistake("5\n5\n{x}\n5\nabc\n5\n", "line 3: not a number: {x}");
}

#[test]
fn accepts_only_numbers_that_fit_into_a_u32() {
    for text in ["-5", "1.5", "4294967296", "12 EUR", "0x10", "1e3", "é"] {
        mistake(&format!("5\n{text}\n"), &format!("line 2: not a number: {text}"));
    }
}

#[test]
fn needs_exactly_one_argument() {
    for args in [&[][..], &["EUR", "USD"], &["New", "Zealand", "dollars"]] {
        for input in ["5\n12\n", "", "abc\n"] {
            let (out, err, code) = machine(args, input);
            assert_eq!(code, Some(2), "the exit code for the arguments {args:?}");
            assert!(!err.trim().is_empty(), "there should be a message on the standard error for the arguments {args:?}");
            assert_eq!(out, "", "the standard output for the arguments {args:?} should be empty");
        }
    }
}

#[test]
fn right_input_still_works() {
    for (input, sum) in [("5\n12\n25\n", 42), ("", 0), ("\n 5 \n\n7", 12)] {
        let (out, err, code) = machine(&["EUR"], input);
        assert_eq!((out, err, code), (format!("total: {sum} EUR"), String::new(), Some(0)), "the output, the messages and the exit code for the input {input:?}");
    }
}

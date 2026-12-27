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

fn total(currency: &str, input: &str, sum: u32) {
    let (out, err, code) = machine(&[currency], input);
    assert_eq!(out, format!("total: {sum} {currency}"), "the standard output for the input {input:?}, with this on the standard error: {err:?}");
    assert_eq!(code, Some(0), "the exit code for the input {input:?}");
}

#[test]
fn adds_all_lines() {
    total("EUR", "5\n12\n25\n", 42);
    total("EUR", "7\n", 7);
    total("EUR", "1\n1\n1\n", 3);
    total("EUR", "0\n0\n", 0);
    total("EUR", "100\n0\n5\n", 105);
}

#[test]
fn prints_the_currency() {
    for currency in ["USD", "kr", "€", "New Zealand dollars", "5", ""] {
        total(currency, "20\n3\n", 23);
    }
}

#[test]
fn no_numbers_give_0() {
    total("EUR", "", 0);
    total("EUR", "\n", 0);
    total("EUR", "\n   \n\n", 0);
}

#[test]
fn ignores_empty_lines_and_spaces() {
    total("EUR", "\n5\n\n\n12\n   \n3", 20);
    total("EUR", "  5\n12   \n  3  \n", 20);
}

#[test]
fn the_last_line_may_end_without_a_newline() {
    total("EUR", "5\n12", 17);
    total("EUR", "9", 9);
}

#[test]
fn adds_many_large_numbers() {
    total("EUR", &"1000000\n".repeat(1000), 1_000_000_000);
    total("EUR", &"999999\n".repeat(1000), 999_999_000);
    total("EUR", "255\n1\n65535\n1\n", 65_792);
}

use exercise::receipt;

fn check(name: &str) {
    assert_eq!(receipt(String::from(name)), format!("*** {name} ***\nPaid by {name}"), "receipt({name:?})");
}

#[test]
fn works_for_the_example() {
    let text: String = receipt(String::from("Ada"));
    assert_eq!(text, "*** Ada ***\nPaid by Ada", "receipt(\"Ada\")");
}

#[test]
fn works_for_another_name() {
    check("Linus");
}

#[test]
fn keeps_every_name_as_it_is() {
    for name in ["Zoë de Boer", "Bo", "X", "ada", "*NSYNC", "Duran Duran", " with spaces around it ", "two  spaces", "a\ttab", "{name}", "Mr {payer} Bo", r"C:\new\table", "A *** B", "*** Ada ***", "two\nlines", ""] {
        check(name);
    }
}

#[test]
fn keeps_every_sign_in_a_name() {
    let mut name = String::from("Ada");
    for sign in ' '..='~' {
        name.push(sign);
        name.push(sign);
    }
    check(&name);
}

// a name of exactly this length
fn check_length(length: usize) {
    let name: String = "Zoë and Bo ".chars().cycle().take(length).collect();
    let expected = format!("*** {name} ***\nPaid by {name}");
    let text = receipt(name);
    assert!(text == expected, "The receipt is wrong for a name of {length} characters. It has {} characters, and it should have {}.", text.chars().count(), expected.chars().count());
}

#[test]
fn works_for_short_names() {
    for length in 0..=20 {
        check_length(length);
    }
}

#[test]
fn works_for_long_names() {
    for length in [30, 40, 50, 60, 80, 99, 100, 101, 127, 128, 129, 199, 200, 254, 255, 256, 257, 300, 1000, 5000] {
        check_length(length);
    }
}

#[test]
fn every_receipt_stands_alone() {
    for _ in 0..5 {
        for name in ["Ada", "Eve", "Bo", "Ada"] {
            check(name);
        }
    }
}

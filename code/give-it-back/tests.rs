mod track; // comes with the app, and can tell a text from a copy of it
use exercise::sign;

fn check(letter: &str, name: &str) {
    assert_eq!(sign(String::from(letter), String::from(name)), format!("{letter}\n{name}"), "sign({letter:?}, {name:?})");
}
fn long_text(length: usize) -> String {
    "Où est Zoë? ".chars().cycle().take(length).collect()
}
const LETTERS: [&str; 9] = ["See you soon.", "Hi Bo,\n\nThanks!", "Bye!\n", "Bye!\n\n", "Où est le café? Là-bas.", "Two lines.\r\nFrom another computer.", "Room for a drawing:   ", "a\ttab and two  spaces", "Signed before.\nAda"];

#[test]
fn adds_the_name_on_a_new_line() {
    let signed: String = sign(String::from("See you soon."), String::from("Ada"));
    assert_eq!(signed, "See you soon.\nAda", "sign(\"See you soon.\", \"Ada\")");
}

#[test]
fn keeps_the_rest_of_the_letter() {
    for letter in LETTERS {
        check(letter, "Zoë");
    }
    check("Signed before.\nAda", "Ada");
}

#[test]
fn always_adds_a_new_line() {
    check("Bye!\n", "Bo");
    check("", "Bo");
    check("Hello.", "");
    check("", "");
}

#[test]
fn keeps_the_name_as_it_is() {
    for name in [" with spaces around it ", "two  spaces", "a\ttab", "two\nlines", "{name}", "ada"] {
        check("Hello.", name);
    }
}

// a letter and a name of exactly these lengths
fn check_lengths(letter: usize, name: usize) {
    let expected = format!("{}\n{}", long_text(letter), long_text(name));
    let signed = sign(long_text(letter), long_text(name));
    assert!(signed == expected, "The result is wrong for a letter of {letter} characters and a name of {name}. It has {} characters, and it should have {}.", signed.chars().count(), expected.chars().count());
}
const LONG: [usize; 16] = [30, 60, 99, 100, 101, 127, 128, 129, 200, 254, 255, 256, 257, 300, 1000, 5000];

#[test]
fn works_for_short_texts() {
    for length in 0..=15 {
        check_lengths(length, 15 - length);
    }
}

#[test]
fn works_for_long_letters() {
    for length in LONG {
        check_lengths(length, 2);
    }
}

#[test]
fn works_for_long_names() {
    for length in LONG {
        check_lengths(6, length);
    }
}

#[test]
fn every_letter_stands_alone() {
    for _ in 0..5 {
        check("Hello", "Ada");
        check("Howdy", "Ada");
        check("Howdy", "Bob");
        check("Hello", "Ada");
    }
}

#[test]
fn hands_back_the_same_letter() {
    let long = long_text(120);
    for text in LETTERS {
        same_letter(String::from(text), "Ada");
        let mut roomy = String::with_capacity(500); // a text may have room to grow
        roomy.push_str(text);
        same_letter(roomy, &long);
    }
}

#[test]
fn hands_back_the_same_letter_for_long_texts() {
    for length in [1, 20, 60, 120, 2000] {
        for name in ["", "Ada", &long_text(length)] {
            same_letter(long_text(length), name);
        }
    }
}

fn same_letter(letter: String, name: &str) {
    let lengths = (letter.chars().count(), name.chars().count());
    let given = track::follow(&letter); // it may move in memory or grow, and still counts as the same letter
    let signed = sign(letter, String::from(name));
    assert!(given.is(&signed), "The `String` you returned is not the one that was passed in, but a new one. Append the name to `letter` itself, and return that. The letter had {} characters and the name {}.", lengths.0, lengths.1);
}

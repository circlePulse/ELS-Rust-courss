mod track; // comes with the app, and can tell a text from a copy of it
use exercise::sign;

#[test]
fn adds_the_name_on_a_new_line() {
    let signed: String = sign(String::from("See you soon."), String::from("Ada"));
    assert_eq!(signed, "See you soon.\nAda", "sign(\"See you soon.\", \"Ada\")");
}

#[test]
fn keeps_the_rest_of_the_letter() {
    for letter in ["Hi Bo,\n\nThanks!", "Où est le café? Là-bas.", "Two lines.\r\nFrom another computer.", "Room for a drawing:   ", "Yours, Zoë"] {
        assert_eq!(sign(String::from(letter), String::from("Zoë")), format!("{letter}\nZoë"), "sign({letter:?}, \"Zoë\")");
    }
}

#[test]
fn always_adds_a_new_line() {
    assert_eq!(sign(String::from("Bye!\n"), String::from("Bo")), "Bye!\n\nBo", "sign(\"Bye!\\n\", \"Bo\")");
    assert_eq!(sign(String::new(), String::from("Bo")), "\nBo", "sign(\"\", \"Bo\")");
}

#[test]
fn keeps_the_name_as_it_is() {
    for name in [" with spaces around it ", "Pablo Diego José Francisco de Paula Juan Nepomuceno Cipriano de la Santísima Trinidad Ruiz Picasso"] {
        assert_eq!(sign(String::from("Hello."), String::from(name)), format!("Hello.\n{name}"), "sign(\"Hello.\", {name:?})");
    }
}

#[test]
fn every_letter_stands_alone() {
    sign(String::from("First."), String::from("Ada"));
    assert_eq!(sign(String::from("Second."), String::from("Bo")), "Second.\nBo", "sign(\"Second.\", \"Bo\"), after another letter");
}

#[test]
fn hands_back_the_same_letter() {
    let mut roomy = String::with_capacity(500); // a text may have room to grow
    roomy.push_str("See you soon.");
    for letter in [String::from("See you soon."), roomy] {
        let given = track::follow(&letter); // it may move in memory or grow, and still counts as the same letter
        let signed = sign(letter, String::from("Ada"));
        assert!(given.is(&signed), "The text you returned is not the letter that was passed in, but a new text. Add the name to `letter` itself, and return that.");
    }
}

use exercise::sign;

#[test]
fn adds_the_name_on_a_new_line() {
    assert_eq!(sign(String::from("See you soon."), String::from("Ada")), "See you soon.\nAda", "sign(\"See you soon.\", \"Ada\")");
}

#[test]
fn keeps_every_line_of_the_letter() {
    assert_eq!(sign(String::from("Hi Bo,\n\nThanks!"), String::from("Zoë")), "Hi Bo,\n\nThanks!\nZoë", "sign(\"Hi Bo,\\n\\nThanks!\", \"Zoë\")");
}

#[test]
fn works_for_an_empty_letter() {
    assert_eq!(sign(String::new(), String::from("Bo")), "\nBo", "sign(\"\", \"Bo\")");
}

#[test]
fn hands_back_the_same_letter() {
    // this letter has plenty of spare room, so adding a name does not have to move it
    let mut letter = String::with_capacity(1000);
    letter.push_str("See you soon.");
    let address = letter.as_ptr();
    let signed = sign(letter, String::from("Ada"));
    assert!(signed.as_ptr() == address, "This is a second copy of the letter. Add the name to the letter you were given, and return that one.");
}

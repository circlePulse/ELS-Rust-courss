use exercise::receipt;

#[test]
fn works_for_the_example() {
    assert_eq!(receipt(String::from("Ada")), "*** Ada ***\nPaid by Ada", "receipt(\"Ada\")");
}

#[test]
fn works_for_another_name() {
    assert_eq!(receipt(String::from("Linus")), "*** Linus ***\nPaid by Linus", "receipt(\"Linus\")");
}

#[test]
fn keeps_spaces_and_accents() {
    assert_eq!(receipt(String::from("Zoë de Boer")), "*** Zoë de Boer ***\nPaid by Zoë de Boer", "receipt(\"Zoë de Boer\")");
}

#[test]
fn works_for_an_empty_name() {
    assert_eq!(receipt(String::new()), "***  ***\nPaid by ", "receipt(\"\")");
}

use exercise::receipt;

#[test]
fn works_for_the_example() {
    let text: String = receipt(String::from("Ada"));
    assert_eq!(text, "*** Ada ***\nPaid by Ada", "receipt(\"Ada\")");
}

#[test]
fn works_for_another_name() {
    assert_eq!(receipt(String::from("Linus")), "*** Linus ***\nPaid by Linus", "receipt(\"Linus\")");
}

#[test]
fn keeps_every_name_as_it_is() {
    for name in ["Zoë de Boer", "Bo", "X", "*NSYNC", "Duran Duran", " with spaces around it ", "Pablo Diego José Francisco de Paula Juan Nepomuceno Cipriano de la Santísima Trinidad Ruiz Picasso"] {
        assert_eq!(receipt(String::from(name)), format!("*** {name} ***\nPaid by {name}"), "receipt({name:?})");
    }
}

#[test]
fn every_receipt_stands_alone() {
    receipt(String::from("Ada"));
    assert_eq!(receipt(String::from("Bo")), "*** Bo ***\nPaid by Bo", "receipt(\"Bo\"), after a receipt for Ada");
}

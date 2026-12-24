use exercise::fields;

#[test]
fn fields_returns_a_list_of_strings() {
    let list: Vec<String> = fields("Alma, 7.5, dark blue");
    assert_eq!(list, ["Alma", "7.5", "dark blue"], "fields(\"Alma, 7.5, dark blue\")");
    assert_eq!(fields("a,b"), ["a", "b"], "fields(\"a,b\")");
    assert_eq!(fields("(Alma), 7; 5!"), ["(Alma)", "7; 5!"], "fields(\"(Alma), 7; 5!\")");
    assert_eq!(fields("  Zoë  ,x  y "), ["Zoë", "x  y"], "fields(\"  Zoë  ,x  y \")");
}

#[test]
fn fields_keeps_empty_ones() {
    assert_eq!(fields("a,,b"), ["a", "", "b"], "fields(\"a,,b\")");
    assert_eq!(fields(", ,"), ["", "", ""], "fields(\", ,\")");
    assert_eq!(fields("a,"), ["a", ""], "fields(\"a,\")");
    assert_eq!(fields(""), [""], "fields(\"\")");
    assert_eq!(fields("Alma"), ["Alma"], "fields(\"Alma\")");
    assert_eq!(fields("   "), [""], "fields of three spaces");
    assert_eq!(fields("a,,,b"), ["a", "", "", "b"], "fields(\"a,,,b\")");
}

#[test]
fn fields_works_for_every_size() {
    for size in (1..=300).chain([500, 1000]) {
        let expected: Vec<String> = (0..size).map(|i| format!("n{}", i * 7)).collect();
        assert_eq!(fields(&expected.join(" , ")), expected, "fields of a line with {size} fields");
        let long = "x".repeat(size);
        assert_eq!(fields(&format!(" {long},{long} ")), [long.clone(), long], "fields of a line with two fields of {size} letters");
    }
}

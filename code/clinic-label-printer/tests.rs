use exercise::print_labels;

fn check(name: &str, copies: usize) {
    let mut expected = String::new();
    for number in 1..=copies {
        expected += &format!("{number}. {name}\n");
    }
    expected += &format!("{copies} times {name}");
    let sheet: String = print_labels(String::from(name), copies);
    if name.len() < 40 && copies < 10 {
        assert_eq!(sheet, expected, "print_labels({name:?}, {copies})");
    } else {
        assert!(sheet == expected, "The sheet is wrong for {copies} copies of a name with {} bytes. It has {} lines, and it should have {}.", name.len(), sheet.lines().count(), expected.lines().count());
    }
}

#[test]
fn makes_the_sheet_from_the_example() {
    assert_eq!(print_labels(String::from("Ada"), 2), "1. Ada\n2. Ada\n2 times Ada", "print_labels(\"Ada\", 2)");
}

#[test]
fn makes_only_the_last_line_for_no_copies() {
    assert_eq!(print_labels(String::from("Ada"), 0), "0 times Ada", "print_labels(\"Ada\", 0)");
}

#[test]
fn keeps_every_name_as_it_is() {
    for name in ["", " ", "Zoë de Boer", " with spaces around it ", "two  spaces", "a\ttab", "two\nlines", "end\n", "{name}", "{number}. {name}", r"C:\new\table", "a\0b", "3 times Bo", "1. Ada", "名前"] {
        for copies in [0, 1, 2, 3, 7] {
            check(name, copies);
        }
    }
}

#[test]
fn works_for_every_number_of_copies() {
    for copies in (0..=130).chain([199, 200, 254, 255, 256, 257, 500, 999, 1000]) {
        check("Bo", copies);
    }
}

#[test]
fn works_for_names_of_every_length() {
    for length in (0..=130).chain([199, 200, 254, 255, 256, 257, 500, 1000, 5000]) {
        check(&"Zoe and Bo ".repeat(500)[..length], 3);
    }
}

#[test]
fn works_for_a_name_with_spare_room() {
    let mut name = String::with_capacity(100);
    name.push_str("Ada");
    assert_eq!(print_labels(name, 1), "1. Ada\n1 times Ada", "print_labels(\"Ada\", 1), with spare room in the name");
}

#[test]
fn every_sheet_stands_alone() {
    for _ in 0..3 {
        for (name, copies) in [("Ada", 3), ("Bo", 1), ("Ada", 0), ("Eve", 2)] {
            check(name, copies);
        }
    }
}

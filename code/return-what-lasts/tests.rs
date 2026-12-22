use exercise::{first, label};

// any type that holds a text will do
fn text(given: impl ToString) -> String {
    given.to_string()
}

#[test]
fn label_puts_the_number_in_front() {
    assert_eq!(text(label(&String::from("Ada"), 3)), "3. Ada", "label(\"Ada\", 3)");
    assert_eq!(text(label(&String::from("Zoë de Boer"), 12)), "12. Zoë de Boer", "label(\"Zoë de Boer\", 12)");
}

#[test]
fn label_works_for_every_number() {
    for number in 1..=1000 {
        assert_eq!(text(label(&String::from("Bo"), number)), format!("{number}. Bo"), "label(\"Bo\", {number})");
    }
}

#[test]
fn label_keeps_every_name_as_it_is() {
    for name in ["", " with spaces around it ", "7. Bo", "Ada\nLovelace", "{number}", "{name}", "{}. {}", "{number}. {name}", "NUMBER. NAME", "number name", "# $1 %s"] {
        assert_eq!(text(label(&String::from(name), 7)), format!("7. {name}"), "label({name:?}, 7)");
    }
    for length in (0..=320).chain([500, 501, 1000, 5000]) {
        let name = "ab c".repeat(length)[..length].to_string();
        assert_eq!(text(label(&name, 7)), format!("7. {name}"), "label of a name with {length} letters, and 7");
    }
}

#[test]
fn first_gives_the_first_name() {
    let names = vec![String::from("Ada"), String::from("Bo"), String::from("Cy")];
    assert_eq!(text(first(&names)), "Ada", "first([\"Ada\", \"Bo\", \"Cy\"])");
    assert_eq!(text(first(&vec![String::from("Zoë")])), "Zoë", "first([\"Zoë\"])");
    assert_eq!(text(first(&vec![String::new(), String::from("Bo")])), "", "first([\"\", \"Bo\"])");
    for name in ["Ada Lovelace", " Ada ", "Ada, Bo", "Ada\nLovelace", "7. Bo", "{name}"] {
        assert_eq!(text(first(&vec![String::from(name), String::from("Bo")])), name, "first([{name:?}, \"Bo\"])");
    }
}

#[test]
fn first_works_for_every_list() {
    for size in (1..=320).chain([1000]) {
        let names: Vec<String> = (0..size).map(|i| format!("{}{i}", "n".repeat(size - i))).collect();
        assert_eq!(text(first(&names)), names[0], "first of {size} names");
    }
}

#[test]
fn results_do_not_disturb_each_other() {
    let (ada, bo) = (vec![String::from("Ada")], vec![String::from("Bo")]);
    let (a, b, again) = (first(&ada), first(&bo), first(&ada));
    assert_eq!([text(a), text(b), text(again)], ["Ada", "Bo", "Ada"], "first([\"Ada\"]), first([\"Bo\"]) and first([\"Ada\"]), kept side by side");
    let (a, b) = (label(&ada[0], 1), label(&bo[0], 2));
    assert_eq!([text(a), text(b)], ["1. Ada", "2. Bo"], "label(\"Ada\", 1) and label(\"Bo\", 2), kept side by side");
}

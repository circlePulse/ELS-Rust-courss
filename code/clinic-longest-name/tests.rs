use exercise::add_name;

fn check(names: &[&str], new: &str, message: &str) {
    let mut list: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    let mut after = list.clone();
    after.push(new.to_string());
    let found: String = add_name(&mut list, new);
    assert_eq!(found, message, "the result of add_name for {names:?} and {new:?}");
    assert_eq!(list, after, "{names:?} after add_name with {new:?}");
}

#[test]
fn a_longer_name() {
    check(&["Ada", "Martha"], "Josephine", "Josephine is longer than Martha.");
    check(&["Martha", "Ada"], "Josephine", "Josephine is longer than Martha.");
    check(&["Ada"], "Cleo", "Cleo is longer than Ada.");
}

#[test]
fn a_shorter_name() {
    check(&["Ada", "Martha"], "Bo", "Bo isn't longer than Martha.");
    check(&["Ada", "Martha", "Cleo"], "Helen", "Helen isn't longer than Martha.");
    check(&["Ada"], "", " isn't longer than Ada.");
}

#[test]
fn a_name_of_the_same_length() {
    check(&["Ada", "Martha"], "Sophie", "Sophie isn't longer than Martha.");
    check(&["Ada", "Martha"], "Martha", "Martha isn't longer than Martha.");
    check(&[""], "", " isn't longer than .");
}

#[test]
fn the_first_of_several_long_names_counts() {
    check(&["Bo", "Martha", "Sophie", "Ada"], "Cy", "Cy isn't longer than Martha.");
    check(&["Bo", "Martha", "Sophie", "Ada"], "Josephine", "Josephine is longer than Martha.");
    check(&["Martha", "Bo", "Cleo"], "Helen", "Helen isn't longer than Martha.");
}

#[test]
fn the_longest_name_can_be_at_every_index() {
    for size in [1, 2, 3, 10, 100, 255, 256, 257, 500, 1000] {
        for index in [0, 1, size / 2, size - 1] {
            let index = index.min(size - 1);
            for (new, middle) in [("Josephine", "is"), ("Al", "isn't"), ("Sophie", "isn't")] {
                let mut names = vec![String::from("Ada"); size];
                names[index] = String::from("Martha");
                let mut after = names.clone();
                after.push(new.to_string());
                assert_eq!(add_name(&mut names, new), format!("{new} {middle} longer than Martha."), "the result of add_name with {new:?} for {size} names, with Martha at index {index} and Ada everywhere else");
                assert!(names == after, "A Vec of {size} names is wrong after add_name. The new name should be at the end, and nothing else should change.");
            }
        }
    }
}

#[test]
fn any_name_stays_as_it_is() {
    let odd = [" ", " edges ", "Zoë", "{old}", r"C:\new", "a\0b", "two\nlines", "名前", "UPPER lower"];
    for old in odd {
        for new in odd {
            let middle = if new.len() > old.len() { "is" } else { "isn't" };
            check(&["", old], new, &format!("{new} {middle} longer than {old}."));
        }
    }
}

#[test]
fn works_for_names_of_every_length() {
    for length in (1..=130).chain([199, 200, 254, 255, 256, 257, 500, 1000]) {
        let old = "abc".repeat(400)[..length].to_string();
        let new = format!("{old}d");
        let mut names = vec![String::from("a"), old.clone()];
        assert!(add_name(&mut names, &new) == format!("{new} is longer than {old}."), "The result is wrong for a new name of {} bytes and a longest name of {length} bytes.", length + 1);
        assert!(add_name(&mut names, &old) == format!("{old} isn't longer than {new}."), "The result is wrong for a new name of {length} bytes and a longest name of {} bytes.", length + 1);
    }
}

#[test]
fn several_names_one_after_the_other() {
    let mut names = Vec::with_capacity(50);
    names.push(String::from("Bo"));
    assert_eq!(add_name(&mut names, "Ada"), "Ada is longer than Bo.", "the result of add_name for [\"Bo\"] and \"Ada\"");
    assert_eq!(add_name(&mut names, "Cleo"), "Cleo is longer than Ada.", "the result of add_name for [\"Bo\", \"Ada\"] and \"Cleo\"");
    assert_eq!(add_name(&mut names, "Cy"), "Cy isn't longer than Cleo.", "the result of add_name for [\"Bo\", \"Ada\", \"Cleo\"] and \"Cy\"");
    assert_eq!(names, ["Bo", "Ada", "Cleo", "Cy"], "the names after three calls of add_name");
}

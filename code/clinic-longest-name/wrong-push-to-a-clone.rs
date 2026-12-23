fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    let mut copy = names.clone();
    copy.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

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
    if new.len() > old.len() {
        let message = format!("{new} is longer than {old}.");
        names.push(new.to_string());
        message
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

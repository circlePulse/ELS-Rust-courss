pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = names[0].clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}

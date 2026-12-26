use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.get(old) {
        crews.remove(old);
        crews.insert(new.to_string(), crew.clone());
        return true;
    }
    false
}

// Write sell here.

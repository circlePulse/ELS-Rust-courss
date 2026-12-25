pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    let mut found = None;
    for i in 0..names.len() {
        if names[i] == name {
            found = Some(i);
        }
    }
    found
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn report(levels: &[i32]) -> String {
    match change(levels) {
        Some(difference) => format!("changed by {difference}"),
        None => String::from("too few levels"),
    }
}

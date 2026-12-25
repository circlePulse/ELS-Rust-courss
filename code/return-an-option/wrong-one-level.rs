pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 1 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}

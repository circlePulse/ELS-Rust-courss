pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

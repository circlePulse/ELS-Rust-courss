pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if !line.starts_with('#') {
            count += line.matches(word).count();
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

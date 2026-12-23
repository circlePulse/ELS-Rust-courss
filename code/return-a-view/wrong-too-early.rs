pub fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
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
    let title = title.trim();
    let mut name = title.to_lowercase().replace(' ', "-");
    if !title.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}

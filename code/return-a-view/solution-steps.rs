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
        if line.starts_with('#') {
            continue;
        }
        if line.contains(word) {
            count += 1;
        }
    }
    count
}

pub fn fields(line: &str) -> Vec<String> {
    let mut fields: Vec<String> = Vec::new();
    for piece in line.split(',') {
        let clean = piece.trim();
        let own = String::from(clean);
        fields.push(own);
    }
    fields
}

pub fn file_name(title: &str) -> String {
    let clean = title.trim();
    let small = clean.to_lowercase();
    let name = small.replace(' ', "-");
    if name.ends_with(".txt") {
        name
    } else {
        format!("{name}.txt")
    }
}

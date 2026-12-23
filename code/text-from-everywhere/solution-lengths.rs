pub fn shorten(text: &str, most: usize) -> &str {
    let mut end = 0;
    let mut count = 0;
    for letter in text.chars() {
        if count < most {
            end += letter.len_utf8();
            count += 1;
        }
    }
    &text[..end]
}

pub fn underlined(title: &str) -> String {
    let mut lines = title.to_string();
    lines.push('\n');
    for _ in 0..title.chars().count() {
        lines.push('=');
    }
    lines
}

pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        for letter in word.chars() {
            letters.push(letter);
            break;
        }
    }
    letters
}

pub fn is_plain(text: &str) -> bool {
    text.len() == text.chars().count()
}

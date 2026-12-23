pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (position, _) in text.char_indices() {
        count += 1;
        if count == most {
            return &text[..position];
        }
    }
    text
}

pub fn underlined(title: &str) -> String {
    let mut lines = format!("{title}\n");
    for _ in title.chars() {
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
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

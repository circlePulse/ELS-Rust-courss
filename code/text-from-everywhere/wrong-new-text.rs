pub fn shorten(text: &str, most: usize) -> String {
    let mut short = String::new();
    let mut count = 0;
    for letter in text.chars() {
        if count < most {
            short.push(letter);
        }
        count += 1;
    }
    short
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

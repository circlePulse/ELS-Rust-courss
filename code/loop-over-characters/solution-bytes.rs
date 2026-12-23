pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    let mut after_space = true;
    for letter in name.chars() {
        if after_space && letter != ' ' {
            letters.push(letter);
        }
        after_space = letter == ' ';
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}

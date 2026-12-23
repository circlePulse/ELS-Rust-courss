pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split(' ') {
        letters.push(word.chars().next().unwrap());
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

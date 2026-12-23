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
        return byte < 128;
    }
    true
}

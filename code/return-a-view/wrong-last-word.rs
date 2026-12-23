pub fn first_word(text: &str) -> &str {
    let mut found = "";
    for word in text.split_whitespace() {
        found = word;
    }
    found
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

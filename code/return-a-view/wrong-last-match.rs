pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    let mut found = "";
    for word in text.split_whitespace() {
        if word.len() >= least {
            found = word;
        }
    }
    found
}

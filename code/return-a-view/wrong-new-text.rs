pub fn longest_word(text: &str) -> String {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest.to_string()
}

pub fn first_long_word(text: &str, least: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= least {
            return word;
        }
    }
    ""
}

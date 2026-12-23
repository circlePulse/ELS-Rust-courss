pub fn shorten(text: &str, most: usize) -> &str {
    let mut count = 0;
    for (index, _) in text.char_indices() {
        count += 1;
        if count == most {
            return &text[..index];
        }
    }
    text
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}

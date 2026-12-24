pub fn shorten(text: &str, max: usize) -> &str {
    let mut count = 0;
    for (index, _) in text.char_indices() {
        if count == max {
            return &text[..index];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}\n")
}

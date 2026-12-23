pub fn shorten(text: &str, max: usize) -> &str {
    if max >= text.len() {
        return text;
    }
    &text[..max]
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}

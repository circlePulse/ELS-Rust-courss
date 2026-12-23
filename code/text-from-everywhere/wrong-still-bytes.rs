pub fn shorten(text: &str, most: usize) -> &str {
    if most >= text.len() {
        return text;
    }
    &text[..most]
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}

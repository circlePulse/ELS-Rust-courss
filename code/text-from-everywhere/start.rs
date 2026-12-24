pub fn shorten(text: &str, max: usize) -> &str {
    &text[..max]
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.len());
    format!("{title}\n{line}")
}
